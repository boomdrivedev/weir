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

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use weir_tree::{chain_of, Document, Event, TreeHash};

use crate::ledger_head::HeadAt;
use crate::store::{Lost, OpenError, OpenStore, ReadError};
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
) -> Result<OpenStore, OpenError> {
    let read = |error: ReadError| match error {
        ReadError::Shut { store } => OpenError::Log {
            store,
            why: "the store shut as it opened".to_string(),
        },
        ReadError::Log { store, why } => OpenError::Log { store, why },
    };
    let judged = match recorded_by(&store, lost).and_then(|recorded| {
        let history = store.history()?;
        Ok(judged(&history, ledger, &recorded))
    }) {
        Ok(judged) => judged,
        Err(error) => {
            let _ = store.shut().await;
            return Err(read(error));
        }
    };
    match judged {
        Judged::Stands => Ok(store),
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
        Judged::Behind { .. } => Ok(store),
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

/// Commits `entry` to `store`, the event `lost` with weir's fields, through
/// the store's own commit, so the store's check, its maker's rule and the
/// commit's bound hold as for any commit.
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
    let input = (lost.input)(&lost.name, entry.args()).map_err(|why| refused(why.to_string()))?;
    store
        .commit(vec![input])
        .await
        .map_err(|why| refused(why.to_string()))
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
