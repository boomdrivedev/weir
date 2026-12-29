//! A host's take of its account ledger's signed head
//! (a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
//! a-hosts-snapshot-ask-cuts-its-account-ledger,
//! weir-reads-the-hosts-copy-of-the-ledger-for-every-tool).
//!
//! A tool takes the head of an open copy of its account's ledger, the
//! store [`LEDGER`](crate::store::LEDGER) whose backend is the cloud's
//! object, through [`OpenStore::take_ledger_head`]. The take reads the last
//! head it took, kept in the copy's folder; reads the cloud's head keys and
//! asks the ledger's snapshot at the copy's cloud origin, on a sync token
//! from the copy's own source by the rule of each upgrade; and checks the snapshot's checkpoint before the
//! copy: its signed note verifies under the verifier that weir makes from
//! the head's origin and a key served, its origin is the copy's,
//! `<domain>/Ledger/<store id>`, and its size is the snapshot's event
//! (each-stores-log-is-proved-by-a-hash-tree). No call or setting takes a
//! head unchecked. It then waits, for the shorter of the tool's bound and
//! what is left of the take's limit, for the copy's leader to hold the
//! object's events up to the larger of the two heads' sizes, reads the copy's synced events in the log's order, with no event
//! of the host's own that waits to go, and judges the head.
//!
//! The cloud serves its current head key and each earlier one. A head by an
//! earlier key is taken only where no head signed by a later key stands
//! before it: neither a store's head among the events that it covers, nor
//! the last head taken, where that is the smaller. The rule is the tree's
//! crate's, [`weir_tree::HeadOrder`], and reads no time.
//!
//! The take's three calls and its wait for the copy are one wait to its
//! client, so they run as one group, to one limit, weir-bounded's
//! [`TRY_FOR`], and to the store's shut, however long each call's own limit
//! is (no-wait-on-another-tool-holds-a-resident-past-its-bounds,
//! weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote).
//!
//! The judge of a head is one pure function over the copy's synced events,
//! the last head's size and root, or none, and the new head's: it takes the
//! new head where the copy's events give its root at its size, give the
//! last head's root at the last head's size, and the new head is the
//! larger; it keeps the last head where both roots are the copy's and the
//! new head is no larger; and it refuses the new head otherwise, naming
//! each root that the copy's events do not give. It computes the roots
//! with the tree's crate, `weir_tree`, and never with a tree of its own
//! (a-capability-is-built-once-in-the-context-responsible-for-it). The last
//! head's signature was checked when it was taken: a take reads it again
//! only to know its key's place, and fails for none of it.
//!
//! A tool reads the last head taken through [`OpenStore::ledger_head`],
//! from the copy's folder as the take reads it, and the copy's synced
//! events under it through [`OpenStore::under_ledger_head`], as
//! [`UnderHead`]: their count is the head's size, and their root at that
//! size, through the judge's own roots, is the head's root, or the read is
//! refused with [`HeadError::Unproduced`]. That root proves every event
//! under the head at once, so a reader of the ledger counts only those
//! (a-key-event-counts-only-with-its-domains-proof,
//! weir-reads-the-hosts-copy-of-the-ledger-for-every-tool).
//!
//! A head taken is the last head from then on: its signed note, as the
//! cloud signed it, lies in [`LEDGER_HEAD`] of the copy's folder, written
//! whole by a file beside it renamed into place, through the store's shut
//! and a new opening, as the copy's client id is kept. It is the cloud's
//! note, so it carries no format line of weir's
//! (every-record-names-its-format-and-major). A refused head is named in
//! the take's answer and kept in the store's health until a take takes a
//! head (a-refused-push-waits-on-its-copy-and-is-shown).

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use time::OffsetDateTime;
use tokio::time::{sleep, Instant};
use weir_attach::{snapshot, tree_head_keys, CallError, HeadWords};
use weir_bounded::{grouped, Stopped, TRY_FOR};
use weir_tree::{read_head, Event, HeadKeys, TreeHash};

use crate::restored::roots_of;
use crate::store::{OpenStore, LEDGER_CLASS};

/// The file in the ledger copy's folder that keeps the last head taken:
/// its signed note, byte for byte as the cloud signed it.
pub const LEDGER_HEAD: &str = "ledger-head";

/// The ledger's event of a store's head, whose `checkpoint` is the head's
/// signed note, whether the store's object in the cloud wrote it or a host.
const STORE_HEAD: &str = "v1.HeadWritten";

/// A signed head of an account's ledger: its size, its root, and its signed
/// note as the cloud signed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerHead {
    size: u64,
    root: TreeHash,
    note: String,
}

impl LedgerHead {
    /// The head's size: the number of the ledger's events it covers.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The root of the tree over the head's events.
    pub fn root(&self) -> TreeHash {
        self.root
    }

    /// The head's signed note, a C2SP checkpoint in a C2SP signed note, as
    /// the cloud signed it.
    pub fn note(&self) -> &str {
        &self.note
    }

    /// The head's size and root.
    pub fn at(&self) -> HeadAt {
        HeadAt {
            size: self.size,
            root: self.root,
        }
    }
}

/// What a take of a ledger copy's head answers, where it fails in none of
/// the ways that [`HeadError`] names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadTake {
    /// The new head extends the last head taken, or is the copy's first:
    /// it is taken, and is the last head from then on.
    Taken {
        /// The head taken.
        head: LedgerHead,
        /// The last head taken before it, or none for the copy's first.
        before: Option<LedgerHead>,
    },
    /// The copy's events give the head answered, which is no larger than
    /// the last head taken: the last head stays, and nothing is reported.
    Kept {
        /// The last head taken, which stays.
        last: LedgerHead,
        /// The head that the cloud answered.
        answered: LedgerHead,
    },
    /// The cloud keeps no snapshot of the ledger, so no head was answered,
    /// and the last head stays.
    NoSnapshot,
}

/// A head that the copy's events do not give, refused: the store, the new
/// head's size and root, the last head's where the host took one, each
/// root that the copy's events do not give, and when the take refused it,
/// on the store's clock. The heads are public, so it holds no secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadRefusal {
    /// The ledger copy's store id.
    pub store: String,
    /// The head refused.
    pub head: HeadAt,
    /// The last head taken, which stays, or none where the host has taken
    /// none.
    pub last: Option<HeadAt>,
    /// Each head whose root the copy's events do not give at its size: the
    /// new head's, the last head's, or both.
    pub unproduced: Vec<HeadAt>,
    /// When the take refused it, on the store's clock.
    pub at: OffsetDateTime,
}

impl fmt::Display for HeadRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let HeadAt { size, root } = self.head;
        write!(
            f,
            "the ledger copy {} refused the head at size {size} with the root {root}, as its events do not give",
            self.store
        )?;
        for (place, unproduced) in self.unproduced.iter().enumerate() {
            let whose = if Some(*unproduced) == self.last && *unproduced != self.head {
                "the last head's"
            } else {
                "the new head's"
            };
            let and = if place == 0 { "" } else { " and" };
            write!(
                f,
                "{and} {whose} root {} at size {}",
                unproduced.root, unproduced.size
            )?;
        }
        match self.last {
            Some(HeadAt { size, root }) => write!(
                f,
                "; the last head it took, which stays, is at size {size} with the root {root}"
            ),
            None => write!(f, "; it has taken no head"),
        }
    }
}

/// Why a take of a ledger copy's head took and kept no head. Each variant
/// names the store, the file or the call.
#[derive(Debug)]
pub enum HeadError {
    /// The store is no open copy of an account's ledger whose backend is
    /// the cloud's object: no request was made.
    NotALedgerCopy {
        /// The store's id.
        store: String,
    },
    /// The copy's events do not give the head, which is refused and kept
    /// in the store's health; the last head stays. Boxed, so that a take's
    /// answer stays small.
    Refused(Box<HeadRefusal>),
    /// The copy did not hold the heads' events within the wait, so no head
    /// was taken and none refused; the last head stays.
    Behind {
        /// The store's id.
        store: String,
        /// The number of the object's events that the copy held.
        held: u64,
        /// The number of the object's events that the heads need.
        needed: u64,
        /// How long the take waited: the shorter of the tool's bound and
        /// what was left of the take's limit.
        within: Duration,
    },
    /// The take's calls were still going at the take's limit, so no head
    /// was taken and none refused; the last head stays. A later take may
    /// pass.
    AtLimit {
        /// The store's id.
        store: String,
        /// The limit of the take, its calls and its wait together.
        limit: Duration,
    },
    /// The head that the cloud answered is not checked: its signed note
    /// does not verify under a key served, a later key's head stands
    /// before it, its origin is not the copy's, or its size is not its
    /// snapshot's event. No head was taken,
    /// and the last head stays.
    NotChecked {
        /// The store's id.
        store: String,
        /// Why it is not checked.
        why: String,
    },
    /// The read of the cloud's head keys, the ask of a sync token or the
    /// snapshot ask failed, so no head was taken and none refused. Boxed,
    /// so that a take's answer stays small.
    Call(Box<CallError>),
    /// The last head taken, kept in the copy's folder, does not read, or
    /// the head taken cannot be kept there.
    Kept {
        /// The file of the kept head.
        file: PathBuf,
        /// Why.
        why: String,
    },
    /// The copy's log does not read.
    Log {
        /// The store's id.
        store: String,
        /// SQLite's words, as LiveStore gives them.
        why: String,
    },
    /// The copy's synced events do not give the last head taken: they are
    /// fewer than its size, or their root at its size, through the tree's
    /// crate, is not its root. Nothing under the head is read.
    Unproduced {
        /// The store's id.
        store: String,
        /// The last head taken.
        head: HeadAt,
        /// The root that the copy's events give at the head's size, or
        /// none where they are too few to give one.
        root: Option<TreeHash>,
    },
    /// The store is shut, or shut while the take waited, so it takes and
    /// reads no head.
    Shut {
        /// The store's id.
        store: String,
    },
}

impl fmt::Display for HeadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HeadError::NotALedgerCopy { store } => write!(
                f,
                "the store {store} is no copy of an account's ledger that syncs with the cloud's object, so it takes no ledger head, and nothing was asked"
            ),
            HeadError::Refused(refusal) => refusal.fmt(f),
            HeadError::Behind {
                store,
                held,
                needed,
                within,
            } => write!(
                f,
                "the ledger copy {store} held {held} of the object's events, and the heads need {needed}, after a wait of {}; it took no head and refused none",
                weir_bounded::span(*within)
            ),
            HeadError::AtLimit { store, limit } => write!(
                f,
                "the take of a head of the ledger copy {store} was still going after {}, the most a take may wait, and was stopped; it took no head and refused none",
                weir_bounded::span(*limit)
            ),
            HeadError::NotChecked { store, why } => write!(
                f,
                "the head of the ledger copy {store} that the cloud answered is not taken, as {why}"
            ),
            HeadError::Call(error) => write!(
                f,
                "the take of a ledger head took none, as a call failed: {error}"
            ),
            HeadError::Kept { file, why } => write!(
                f,
                "the last ledger head, kept at {}, {why}; the take took no head and refused none",
                file.display()
            ),
            HeadError::Log { store, why } => {
                write!(f, "the log of the ledger copy {store} does not read: {why}")
            }
            HeadError::Unproduced { store, head, root } => {
                let HeadAt { size, root: signed } = head;
                write!(
                    f,
                    "the events of the ledger copy {store} do not give its last head, at size {size} with the root {signed}"
                )?;
                match root {
                    Some(root) => write!(f, ": they give the root {root} at size {size}"),
                    None => write!(f, ": they are too few to give a root at size {size}"),
                }
            }
            HeadError::Shut { store } => {
                write!(f, "the ledger copy {store} is shut, so it takes and reads no head")
            }
        }
    }
}

impl std::error::Error for HeadError {}

/// The last head that a ledger copy took, and the copy's synced events
/// under it, number 1 to the head's size in the log's order, each with its
/// number, its parent's, its name, its arguments, and the client and
/// session that wrote it. The events give the head's root at its size, so
/// the head's signed root proves each of them
/// (a-key-event-counts-only-with-its-domains-proof).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnderHead {
    /// The last head taken.
    pub head: LedgerHead,
    /// The copy's synced events under it.
    pub events: Vec<Event>,
}

/// A head of any log: its size, the number of the log's first events that
/// it covers, and the root of the tree over them, each leaf as the tree's
/// crate makes it. A ledger's signed head is one, and so is a store's head
/// over its history, which its tool writes into the ledger and the judge
/// of a restored history reads
/// (each-stores-log-is-proved-by-a-hash-tree,
/// each-store-writes-its-signed-head-into-the-ledger).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadAt {
    /// The head's size: the number of the log's events that it covers.
    pub size: u64,
    /// The root of the tree over the head's events.
    pub root: TreeHash,
}

/// How the judge of a head came out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Judged {
    /// The copy's events give both roots, and the new head is larger than
    /// the last, or there is no last head: the new head is taken.
    Taken,
    /// The copy's events give both roots, and the new head is no larger
    /// than the last: the last head is kept.
    Kept,
    /// The copy's events do not give each head of `unproduced`, the new
    /// head's, the last head's or both: the new head is refused.
    Refused {
        /// Each head whose root the copy's events do not give at its size.
        unproduced: Vec<HeadAt>,
    },
}

/// The judge of the new head `new` against the copy's synced events
/// `events`, in the ledger's order, and the last head taken, `last`, or
/// none.
pub(crate) fn judged(events: &[Event], last: Option<HeadAt>, new: HeadAt) -> Judged {
    let roots = roots_of(events);
    let gives = |head: &HeadAt| roots.get(&head.size) == Some(&head.root);
    let mut unproduced = Vec::new();
    if !gives(&new) {
        unproduced.push(new);
    }
    if let Some(last) = last.filter(|last| !gives(last)) {
        unproduced.push(last);
    }
    if !unproduced.is_empty() {
        return Judged::Refused { unproduced };
    }
    match last {
        Some(last) if new.size <= last.size => Judged::Kept,
        _ => Judged::Taken,
    }
}

/// The take of `store`'s ledger head, as [`OpenStore::take_ledger_head`]
/// gives it.
pub(crate) async fn take(
    store: &OpenStore,
    words: &HeadWords,
    within: Duration,
) -> Result<HeadTake, HeadError> {
    take_within(store, words, within, TRY_FOR).await
}

/// The take of `store`'s ledger head whose calls and wait for the copy run
/// as one group to `limit`, which a test alone gives shorter than
/// [`TRY_FOR`].
pub(crate) async fn take_within(
    store: &OpenStore,
    words: &HeadWords,
    within: Duration,
    limit: Duration,
) -> Result<HeadTake, HeadError> {
    let begun = Instant::now();
    let id = store.id().to_string();
    let Some(side) = store.ledger_side() else {
        return Err(HeadError::NotALedgerCopy { store: id });
    };
    if side.shut.is_cancelled() {
        return Err(HeadError::Shut { store: id });
    }
    let origin = words.origin(LEDGER_CLASS, &id);

    // The last head taken, read before any call.
    let last = kept_head(store.folder(), &origin)?;

    // The keys and the snapshot, at the copy's cloud origin.
    let calls = async {
        let keys = tree_head_keys(side.origin, words, side.halt).await?;
        let token = side.source.token(&id, side.halt).await?;
        let answered = snapshot(side.origin, &token, side.halt).await?;
        Ok::<_, CallError>((keys, answered))
    };
    let (keys, answered) = match grouped(calls, sleep(limit), side.halt).await {
        Ok(answered) => answered.map_err(|error| HeadError::Call(Box::new(error)))?,
        Err(Stopped::AtLimit) => return Err(HeadError::AtLimit { store: id, limit }),
        Err(Stopped::Halted) => return Err(HeadError::Shut { store: id }),
    };
    let Some(answered) = answered.snapshot() else {
        return Ok(HeadTake::NoSnapshot);
    };

    // The head checked before the copy.
    let not_checked = |why: String| HeadError::NotChecked {
        store: id.clone(),
        why,
    };
    let note = answered.checkpoint();
    let named = note.lines().next().unwrap_or_default();
    if named != origin {
        return Err(not_checked(format!(
            "its origin is {named}, not the copy's {origin}"
        )));
    }
    let signed = keys
        .read(note, &origin)
        .map_err(|why| not_checked(format!("it does not check under the keys served: {why}")))?;
    let (size, root) = (signed.size, signed.root);
    if size != answered.event() {
        return Err(not_checked(format!(
            "its size is {size}, and its snapshot's event is {}",
            answered.event()
        )));
    }
    let head = LedgerHead {
        size,
        root,
        note: note.to_string(),
    };

    // The copy's events up to both heads, in what is left of the limit.
    let within = within.min(limit.saturating_sub(begun.elapsed()));
    let needed = size.max(last.as_ref().map_or(0, LedgerHead::size));
    let held = holding(&side, needed, within).await;
    if side.shut.is_cancelled() {
        return Err(HeadError::Shut { store: id });
    }
    if held < needed {
        return Err(HeadError::Behind {
            store: id,
            held,
            needed,
            within,
        });
    }
    let events = store.synced_events(held).map_err(|error| match error {
        crate::store::ReadError::Shut { store } => HeadError::Shut { store },
        crate::store::ReadError::Log { store, why } => HeadError::Log { store, why },
    })?;

    if signed.key != keys.current() {
        still_counts(&keys, &origin, &events, last.as_ref(), &head).map_err(not_checked)?;
    }

    match judged(&events, last.as_ref().map(LedgerHead::at), head.at()) {
        Judged::Taken => {
            keep_head(store.folder(), &head)?;
            side.memory.head_taken();
            Ok(HeadTake::Taken { head, before: last })
        }
        Judged::Kept => Ok(HeadTake::Kept {
            last: last.expect("a head is kept only where there is a last"),
            answered: head,
        }),
        Judged::Refused { unproduced } => {
            let refusal = side.memory.head_refused(HeadRefusal {
                store: id,
                head: head.at(),
                last: last.as_ref().map(LedgerHead::at),
                unproduced,
                at: OffsetDateTime::UNIX_EPOCH,
            });
            Err(HeadError::Refused(Box::new(refusal)))
        }
    }
}

/// Whether `head`, of the copy's origin `origin`, still counts by its key,
/// or the words why not: [`HeadKeys::order`] over each store's head among
/// the events of `events` that `head` covers, in the ledger's order, then
/// `last` where it is the smaller, then `head`. A store's head is read
/// under the origin it names, since a cloud's one key signs the heads of
/// every store. Its signature alone says whether the cloud signed it, so
/// one that a host's key signed ends no key, whoever `writtenBy` names.
fn still_counts(
    keys: &HeadKeys,
    origin: &str,
    events: &[Event],
    last: Option<&LedgerHead>,
    head: &LedgerHead,
) -> Result<(), String> {
    let mut order = keys.order();
    let heads = events
        .iter()
        .filter(|event| event.number <= head.size && event.name == STORE_HEAD)
        .filter_map(|event| event.args["checkpoint"].as_str());
    for note in heads {
        // One that counts for nothing ends no key.
        let _ = order.next(note, note.lines().next().unwrap_or_default());
    }
    if let Some(last) = last.filter(|last| last.size < head.size) {
        let _ = order.next(&last.note, origin);
    }
    order.next(&head.note, origin).map(drop)
}

/// The last head that `store` took, as [`OpenStore::ledger_head`] gives
/// it: read from the copy's folder as the take reads it, or none where the
/// copy has taken none.
pub(crate) fn last_taken(
    store: &OpenStore,
    words: &HeadWords,
) -> Result<Option<LedgerHead>, HeadError> {
    let id = store.id().to_string();
    let Some(side) = store.ledger_side() else {
        return Err(HeadError::NotALedgerCopy { store: id });
    };
    if side.shut.is_cancelled() {
        return Err(HeadError::Shut { store: id });
    }
    kept_head(store.folder(), &words.origin(LEDGER_CLASS, &id))
}

/// The last head that `store` took and the copy's synced events under it,
/// as [`OpenStore::under_ledger_head`] gives them, or none where the copy
/// has taken no head.
pub(crate) fn under_last(
    store: &OpenStore,
    words: &HeadWords,
) -> Result<Option<UnderHead>, HeadError> {
    let Some(head) = last_taken(store, words)? else {
        return Ok(None);
    };
    let events = store
        .synced_events(head.size())
        .map_err(|error| match error {
            crate::store::ReadError::Shut { store } => HeadError::Shut { store },
            crate::store::ReadError::Log { store, why } => HeadError::Log { store, why },
        })?;
    let root = if events.len() as u64 == head.size() {
        roots_of(&events).get(&head.size()).copied()
    } else {
        None
    };
    if root != Some(head.root()) {
        return Err(HeadError::Unproduced {
            store: store.id().to_string(),
            head: head.at(),
            root,
        });
    }
    Ok(Some(UnderHead { head, events }))
}

/// The number of the object's events that the copy's leader holds, once it
/// holds `needed`, or when `within` passes or the store shuts first.
async fn holding(side: &crate::store::LedgerSide<'_>, needed: u64, within: Duration) -> u64 {
    let mut states = side.states.clone();
    let needed = i64::try_from(needed).unwrap_or(i64::MAX);
    let reached = async {
        loop {
            if states.borrow_and_update().upstream_head.global >= needed {
                return;
            }
            tokio::select! {
                () = side.shut.cancelled() => return,
                moved = states.changed() => if moved.is_err() {
                    side.shut.cancelled().await;
                    return;
                },
            }
        }
    };
    let _ = tokio::time::timeout(within, reached).await;
    let held = states.borrow().upstream_head.global;
    u64::try_from(held).unwrap_or_default()
}

/// The last head taken, kept in [`LEDGER_HEAD`] of `folder`, read as a
/// signed note of a checkpoint of `origin`, or none where no file is
/// there. A file that does not read so fails, naming it, and is never read
/// as no head.
fn kept_head(folder: &Path, origin: &str) -> Result<Option<LedgerHead>, HeadError> {
    let file = folder.join(LEDGER_HEAD);
    let failed = |why: String| HeadError::Kept {
        file: file.clone(),
        why,
    };
    let note = match std::fs::read_to_string(&file) {
        Ok(note) => note,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(failed(format!("could not be read: {error}"))),
    };
    let read = read_head(&note, origin, &[]);
    let (Some(size), Some(root)) = (read.size, read.root) else {
        let why = read.signed.err().unwrap_or_default();
        return Err(failed(format!("does not read as a head: {why}")));
    };
    let named = note.lines().next().unwrap_or_default();
    if named != origin {
        return Err(failed(format!(
            "is a head of {named}, not of the copy's {origin}"
        )));
    }
    Ok(Some(LedgerHead { size, root, note }))
}

/// Keeps `head` as the last head taken, its note in [`LEDGER_HEAD`] of
/// `folder`, written whole to a file beside it and renamed into place.
fn keep_head(folder: &Path, head: &LedgerHead) -> Result<(), HeadError> {
    let file = folder.join(LEDGER_HEAD);
    let beside = folder.join(format!("{LEDGER_HEAD}.new"));
    std::fs::write(&beside, head.note.as_bytes())
        .and_then(|()| std::fs::rename(&beside, &file))
        .map_err(|error| HeadError::Kept {
            file,
            why: format!("could not be written: {error}"),
        })
}
