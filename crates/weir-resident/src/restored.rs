//! A store's history judged against the head that the host's copy of the
//! ledger holds for it, before the store syncs or takes a commit
//! (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
//! each-store-writes-its-signed-head-into-the-ledger).
//!
//! A store's head is the size and the root of the tree over its history,
//! which its tool writes into the ledger after each write, and the judge
//! computes the restored head the same way, so the two never differ by how
//! each was made. The tool gives the ledger's head at each opening, read
//! through weir's reader of the ledger copy
//! (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool).
//!
//! The judge is one pure function over the store's history, as the tree's
//! crate reads its events, the ledger's head, and the ledger heads that
//! the store's loss entries name. It lets the store stand where an entry
//! names the ledger's head, or where the history holds the head's size
//! and its events give the head's root at that size; it refuses the store
//! where the history holds the head's size and its events give another
//! root, naming that root; and otherwise it answers that the store is
//! behind, with the history's own head as the restored head. It computes
//! each root with the tree's crate, `weir_tree`, and never with a tree of
//! its own (a-capability-is-built-once-in-the-context-responsible-for-it,
//! a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments).
//!
//! A store with no backend that is behind the ledger's head lost the
//! events after its restored head, since only its host held them. Its
//! opening commits one entry, the event that the tool names for a loss,
//! whose arguments [`Entry`] alone spells: the restored head and the
//! ledger's head. Each later opening finds the entry by the event's name
//! and records none again
//! (weir-alone-spells-a-restored-historys-loss-entry). A refused restore
//! stays on the host as it is, for a person to decide on.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use futures::StreamExt;
use livestore_core::GlobalEvent;
use livestore_sync::{Backoff, PageInfo, PullCursor, PullOptions, Random, StdRandom, SyncBackend};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use tokio_util::task::TaskTracker;
use weir_bounded::Halt;
use weir_tree::{chain_of, Document, Event, TreeHash};

use crate::ledger_head::HeadAt;
use crate::store::{Lost, OpenError, OpenStore, ProofSide, ReadError};
use crate::sync::Backend;

/// How the judge of a store's history against the ledger's head came out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Judged {
    /// A loss entry names the ledger's head, or the history's events give
    /// the head's root at its size: the store opens and syncs as it is.
    Stands,
    /// The history holds the head's size, and its events give `root` at
    /// that size, which is not the head's: the store is refused.
    Refused {
        /// The root that the history's events give at the head's size.
        root: TreeHash,
    },
    /// The history holds fewer events than the head's size: the store is
    /// behind, at `restored`, the history's own head.
    Behind {
        /// The history's own head: its size and the root over it.
        restored: HeadAt,
    },
}

/// The judge of the store's `history`, its events in the log's order,
/// against the ledger's head `ledger`, where the store's loss entries name
/// the heads `recorded`.
pub(crate) fn judged(history: &[Event], ledger: HeadAt, recorded: &[HeadAt]) -> Judged {
    if recorded.contains(&ledger) {
        return Judged::Stands;
    }
    let roots = roots_of(history);
    match roots.get(&ledger.size) {
        Some(root) if *root == ledger.root => Judged::Stands,
        Some(root) => Judged::Refused { root: *root },
        None => Judged::Behind {
            restored: head_of(&roots),
        },
    }
}

/// The judge of the open store `store` against the ledger's head
/// `ledger`, before it syncs or takes a commit, with `lost`, the tool's
/// event of a loss, or none. It reads the store's history and the
/// arguments of each event of its log that `lost` names, each read as
/// weir's entry, an event that does not read so naming no head, and
/// judges them. Where the store stands, it gives the store back. Where the
/// judge refuses it, it shuts the store as its end does, so its lock goes,
/// and fails with [`OpenError::Unextended`]. Where a store with no backend
/// is behind, only its host held the events after its restored head, so
/// it commits one entry of `lost`, with weir's fields, through the store's
/// own commit, and keeps the loss for [`OpenStore::loss`]; with no `lost`,
/// it shuts the store and fails with [`OpenError::Unrecorded`], and where
/// the tool's maker, the store's check or the commit refuses the entry,
/// with [`OpenError::Entry`]. Every read is of the host's own disk, so the
/// opening still waits on no network
/// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
/// weir-alone-spells-a-restored-historys-loss-entry,
/// a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
pub(crate) async fn judge(
    mut store: OpenStore,
    ledger: HeadAt,
    lost: Option<&Lost>,
    tasks: &TaskTracker,
) -> Result<OpenStore, OpenError> {
    let read = |error: ReadError| match error {
        ReadError::Shut { store } => OpenError::Log {
            store,
            why: "the store shut as it opened".to_string(),
        },
        ReadError::Log { store, why } => OpenError::Log { store, why },
    };
    let read = match recorded_by(&store, lost).and_then(|recorded| {
        let history = store.history()?;
        let judged = judged(&history, ledger, &recorded);
        Ok((history, judged))
    }) {
        Ok(read) => read,
        Err(error) => {
            let _ = store.shut().await;
            return Err(read(error));
        }
    };
    let (history, judged) = read;
    match judged {
        Judged::Stands => {
            store.let_go();
            Ok(store)
        }
        Judged::Behind { restored } if *store.backend() == Backend::None => {
            let entry = Entry { restored, ledger };
            match recorded(&store, lost, entry).await {
                Ok(()) => {
                    store.lost(entry);
                    Ok(store)
                }
                Err(error) => {
                    let _ = store.shut().await;
                    Err(error)
                }
            }
        }
        Judged::Behind { restored } => {
            match store.proof_side() {
                Some(side) if restored.size > 0 => {
                    side.memory.proof_waits(restored, ledger);
                    tasks.spawn(prove(side, history, restored, ledger));
                }
                // Every head extends the empty tree, so a copy that holds
                // none of its object's events has nothing to prove.
                _ => store.let_go(),
            }
            Ok(store)
        }
        Judged::Refused { root } => {
            let id = store.id().to_string();
            let _ = store.shut().await;
            Err(OpenError::Unextended {
                store: id,
                ledger,
                root,
            })
        }
    }
}

/// Commits `entry` to `store`, the event `lost` with weir's fields. It
/// holds the arguments, as weir spells them, to the store's check before
/// the tool's maker reads them, since the maker's read leaves out a field
/// that the tool's event lacks
/// (a-reader-ignores-properties-its-pinned-set-lacks). The store's own
/// commit then holds the maker's input to its check, its maker's rule and
/// its bound, as any commit.
async fn recorded(store: &OpenStore, lost: Option<&Lost>, entry: Entry) -> Result<(), OpenError> {
    let id = || store.id().to_string();
    let Some(lost) = lost else {
        return Err(OpenError::Unrecorded {
            store: id(),
            restored: entry.restored,
            ledger: entry.ledger,
        });
    };
    let refused = |why: String| OpenError::Entry {
        store: id(),
        event: lost.name.clone(),
        why,
    };
    let args = entry.args();
    store
        .takes(&lost.name, &args)
        .map_err(|why| refused(why.to_string()))?;
    let input = (lost.input)(&lost.name, args).map_err(|why| refused(why.to_string()))?;
    store
        .commit(vec![input])
        .await
        .map_err(|why| refused(why.to_string()))
}

/// The proof of a synced store's restored history, at `restored`, against
/// the ledger's head `ledger`, on the store's tracker, ended at the store's
/// halt. It takes the backend that LiveStore made through the watch's
/// slot, and calls it past the hold, so its connection carries the store's
/// own sync token from the store's own source, as each upgrade does. It
/// connects, and pulls from the restored head's number with no live pull
/// until it holds the events up to the ledger head's size or an answer
/// says that no more remain, reading each as the tree's crate reads an
/// event and passing none to the leader. It then judges the restored
/// events, `history`, and then the object's: where they give the ledger
/// head's root at its size, it ends the hold, and the leader's own pull
/// takes the object's events after the restored head, rebases the store's
/// waiting events on them and pushes them; otherwise it keeps the sync
/// held while the store is open
/// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
///
/// A try that does not reach the object, a connection, a pull's failure or
/// an answer that ends before it says that no more remain, is the sync's
/// last error, and the proof tries again on LiveStore's backoff with
/// jitter, a second at first and at most 30 seconds, as the watch's kept
/// socket does, until it reaches the object or the store shuts
/// (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff).
async fn prove(side: ProofSide, history: Vec<Event>, restored: HeadAt, ledger: HeadAt) {
    let ProofSide {
        store,
        hold,
        mut made,
        memory,
        halt,
    } = side;
    let made = tokio::select! {
        () = halt.wait() => return,
        made = made.wait_for(Option::is_some) => match made {
            Ok(made) => made.clone(),
            Err(_) => None,
        },
    };
    let Some(made) = made else {
        return;
    };
    let backoff = Backoff::default();
    let mut attempt: u32 = 0;
    let pulled = loop {
        // The backend lives as long as the leader, and the proof holds it
        // only for a try, so the store's end finds its databases free.
        let Some(backend) = made.upgrade() else {
            return;
        };
        match pulled(&backend, restored, ledger, &halt).await {
            Ok(pulled) => break pulled,
            Err(Unreached::Halted) => return,
            Err(Unreached::Failed(why)) => memory.failed(format!(
                "the proof of the restored copy {store} did not reach its object: {why}"
            )),
        }
        drop(backend);
        attempt = attempt.saturating_add(1);
        let pause = backoff
            .delay(attempt)
            .mul_f64(StdRandom.next_between(0.8, 1.2));
        tokio::select! {
            () = halt.wait() => return,
            () = tokio::time::sleep(pause) => {}
        }
    };
    let events: Vec<Event> = history.into_iter().chain(pulled).collect();
    let why = match judged(&events, ledger, &[]) {
        Judged::Stands => {
            memory.proof_held();
            hold.let_go();
            return;
        }
        Judged::Refused { root } => Unproved::Root(root),
        Judged::Behind { restored: object } => Unproved::Short { head: object.size },
    };
    memory.restore_refused(RestoreRefusal {
        store,
        restored,
        ledger,
        why,
        at: OffsetDateTime::UNIX_EPOCH,
    });
    hold.refuse();
}

/// A synced store's restore that its proof refused: the store, its
/// restored head, the ledger's head, why, and when the proof refused it,
/// on the store's clock. Its sync stays held while it is open, and it
/// takes no commit. The heads are public, so it holds no secret
/// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
/// no-record-of-weirs-holds-a-secret).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreRefusal {
    /// The store's id.
    pub store: String,
    /// The store's head at its opening.
    pub restored: HeadAt,
    /// The ledger's head that the tool gave.
    pub ledger: HeadAt,
    /// Why the proof refused it.
    pub why: Unproved,
    /// When the proof refused it, on the store's clock.
    pub at: OffsetDateTime,
}

/// Why a restore's proof refused it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unproved {
    /// The restored events, then the object's, give this root at the
    /// ledger head's size, which is not the head's.
    Root(TreeHash),
    /// The object holds its events up to the event `head` alone, short of
    /// the ledger head's size.
    Short {
        /// The number of the object's last event.
        head: u64,
    },
}

impl fmt::Display for RestoreRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (restored, ledger) = (self.restored, self.ledger);
        write!(
            f,
            "the proof refused the restore of the store {} at size {} with the root {}, ",
            self.store, restored.size, restored.root
        )?;
        match self.why {
            Unproved::Root(root) => write!(
                f,
                "as its events, then its object's, give the root {root} at size {}, and the ledger's head at size {} has the root {}",
                ledger.size, ledger.size, ledger.root
            )?,
            Unproved::Short { head } => write!(
                f,
                "as its object holds its events up to event {head} alone, short of the ledger's head at size {} with the root {}",
                ledger.size, ledger.root
            )?,
        }
        write!(
            f,
            "; its sync stays held while it is open, and it takes no commit"
        )
    }
}

/// Why a try of a proof did not end with the object's events.
enum Unreached {
    /// The store's halt ended it.
    Halted,
    /// It did not reach the object, in these words.
    Failed(String),
}

/// The object's events after `restored`, pulled through `backend` past the
/// hold, with no live pull, until they reach the size of `ledger` or the
/// object says that no more remain, each read as the tree's crate reads an
/// event; or why the try did not reach the object, or the store's halt,
/// which ends each call.
async fn pulled(
    backend: &Arc<dyn SyncBackend>,
    restored: HeadAt,
    ledger: HeadAt,
    halt: &Halt,
) -> Result<Vec<Event>, Unreached> {
    let failed = |error: &dyn fmt::Display| Unreached::Failed(error.to_string());
    tokio::select! {
        () = halt.wait() => return Err(Unreached::Halted),
        connected = backend.connect() => connected.map_err(|error| failed(&error))?,
    }
    let cursor = PullCursor {
        event_sequence_number: i64::try_from(restored.size).unwrap_or(i64::MAX),
        metadata: None,
    };
    let mut pulls = backend.pull(Some(cursor), PullOptions { live: false });
    let needed = ledger.size.saturating_sub(restored.size);
    let mut events = Vec::new();
    loop {
        let item = tokio::select! {
            () = halt.wait() => return Err(Unreached::Halted),
            item = pulls.next() => item,
        };
        let Some(item) = item else {
            return Err(failed(
                &"the object's answer ended before it said that no more of its events remain",
            ));
        };
        let item = item.map_err(|error| failed(&error))?;
        events.extend(
            item.batch
                .into_iter()
                .map(|item| tree_event(item.event_encoded)),
        );
        if events.len() as u64 >= needed || item.page_info == PageInfo::NoMore {
            return Ok(events);
        }
    }
}

/// `event`, an event of the object's log, as the tree's crate reads it.
fn tree_event(event: GlobalEvent) -> Event {
    let number = |at: i64| u64::try_from(at).unwrap_or_default();
    Event {
        number: number(event.seq_num),
        parent: number(event.parent_seq_num),
        name: event.name,
        args: event.args,
        client: event.client_id,
        session: event.session_id,
    }
}

/// The ledger head that each loss entry of `store`'s log names, each event
/// that `lost` names read as weir's entry; an event that does not read so
/// names no head. With no `lost`, none.
fn recorded_by(store: &OpenStore, lost: Option<&Lost>) -> Result<Vec<HeadAt>, ReadError> {
    let Some(lost) = lost else {
        return Ok(Vec::new());
    };
    let logged = store.events(&[lost.name.as_str()])?;
    Ok(logged
        .iter()
        .filter_map(|event| Entry::read(&event.args).ok())
        .map(|entry| entry.ledger)
        .collect())
}

/// The head of `history`: the number of its events that their chain
/// gives, and the root of the tree over them, through the tree's crate.
pub(crate) fn head(history: &[Event]) -> HeadAt {
    head_of(&roots_of(history))
}

/// The head of the events whose roots are `roots`: the largest size that
/// their chain gives, with its root. A log whose chain gives no root,
/// which no store's log is, has the empty tree's head.
fn head_of(roots: &BTreeMap<u64, TreeHash>) -> HeadAt {
    match roots.last_key_value() {
        Some((size, root)) => HeadAt {
            size: *size,
            root: *root,
        },
        None => HeadAt {
            size: 0,
            root: roots_of(&[])[&0],
        },
    }
}

/// The root of the tree over the first n of `events` at each size n that
/// their chain gives, through the tree's crate.
pub(crate) fn roots_of(events: &[Event]) -> BTreeMap<u64, TreeHash> {
    let document = Document {
        store: String::new(),
        class: String::new(),
        events: events.to_vec(),
        heads: Vec::new(),
        before: Vec::new(),
        consistency: Vec::new(),
        included: Vec::new(),
    };
    chain_of(&document).roots
}

/// The arguments of the entry that records the events that a restored
/// history lost, which weir alone spells
/// (weir-alone-spells-a-restored-historys-loss-entry): `restored`, the
/// store's head at its opening, and `ledger`, the ledger's head, each with
/// its `size` and its `root`, the root's 32 bytes in base64 with its
/// padding, as a checkpoint and the ledger write a root, and no other
/// field:
///
/// ```json
/// {
///   "restored": { "size": 3, "root": "<root at size 3, base64>" },
///   "ledger": { "size": 5, "root": "<root at size 5, base64>" }
/// }
/// ```
///
/// The heads are public, so the entry holds no secret
/// (no-record-of-weirs-holds-a-secret).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The store's head at its opening, after which its events were lost.
    pub restored: HeadAt,
    /// The ledger's head that the store's events did not reach.
    pub ledger: HeadAt,
}

/// The loss that an opening recorded: the restored head and the ledger's
/// head, as its entry names them.
pub type Loss = Entry;

/// An entry's arguments as their JSON spells them.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spelt {
    restored: SpeltHead,
    ledger: SpeltHead,
}

/// A head of an entry's arguments as their JSON spells it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpeltHead {
    size: u64,
    root: String,
}

impl SpeltHead {
    fn of(head: HeadAt) -> SpeltHead {
        SpeltHead {
            size: head.size,
            root: STANDARD.encode(head.root.0),
        }
    }

    fn read(self, field: &str) -> Result<HeadAt, String> {
        let bytes = STANDARD.decode(&self.root).map_err(|why| {
            format!("the root of `{field}` is not base64 with its padding: {why}")
        })?;
        let root = <[u8; 32]>::try_from(bytes).map_err(|bytes| {
            format!(
                "the root of `{field}` holds {} bytes, and a root holds 32",
                bytes.len()
            )
        })?;
        Ok(HeadAt {
            size: self.size,
            root: TreeHash(root),
        })
    }
}

impl Entry {
    /// The entry's arguments, as the opening commits them.
    pub fn args(&self) -> Value {
        let spelt = Spelt {
            restored: SpeltHead::of(self.restored),
            ledger: SpeltHead::of(self.ledger),
        };
        serde_json::to_value(spelt).expect("an entry's arguments are JSON")
    }

    /// The entry whose arguments are `args`, or the words why they are
    /// none: a field missing, a field of no form or any other field, or a
    /// root that is not 32 bytes in base64 with its padding.
    pub fn read(args: &Value) -> Result<Entry, String> {
        let spelt = Spelt::deserialize(args).map_err(|why| why.to_string())?;
        Ok(Entry {
            restored: spelt.restored.read("restored")?,
            ledger: spelt.ledger.read("ledger")?,
        })
    }
}
