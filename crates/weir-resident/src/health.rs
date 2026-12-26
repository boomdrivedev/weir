//! What an open store answers of its sync with the cloud when its tool
//! asks: whether it is connected, how many of its events wait to go, its
//! sync's last error with when it happened, the cloud's refusal that stops
//! its token asks for an hour, the cloud's refusal of its push, which
//! names the refused event and the cloud's reason and lasts until a push
//! goes through, the cloud's refusal of what the host says of itself, until
//! it takes the host's facts or they change, the object's last answer to a push of the store, with
//! when it came, whether the store's copy has caught up with its object,
//! with the object's head and the copy's, of an account's ledger copy,
//! the head that its last take refused, with the last head it took, until
//! a later take takes a head, and, of a copy restored behind the ledger's
//! head, the proof that its restored history waits on, until it holds, or
//! the restore that the proof refused, while the store is open
//! (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend,
//! a-refused-push-waits-on-its-copy-and-is-shown,
//! a-push-that-meets-a-server-ahead-pulls-again-from-the-stores-head,
//! a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up,
//! a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
//! a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
//!
//! The health also gives the words of what waits to go: the store, how
//! many of its events wait, the object's last answer to a push and the
//! sync's last error, so a tool's wait that runs out names why in weir's
//! words, and no tool writes them again. It gives the words of a copy that
//! has not caught up too, for the same reason.
//!
//! The health is plain data, read at the moment of the ask with no call to
//! the network, so a tool's own test can build one to show with no store.
//! No part of a token, a statement or a key is in it
//! (no-record-of-weirs-holds-a-secret).

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use tokio::sync::watch;
use tokio::time::Instant;
use weir_attach::FactsRefusal;
use weir_bounded::Halt;

use crate::ledger_head::{HeadAt, HeadRefusal};
use crate::restored::RestoreRefusal;
use crate::sync::REFUSAL_KEPT_FOR;
use crate::tasks::Clock;

/// An open store's sync health, as [`crate::store::OpenStore::health`]
/// answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncHealth {
    /// The store has no backend, and nothing of it leaves the host.
    NoBackend,
    /// The store syncs with its object in the cloud.
    Cloud(CloudSync),
}

impl SyncHealth {
    /// Whether the store's copy has caught up with its source: always for a
    /// store with no backend, which is its own source, and otherwise as
    /// [`CloudSync::caught_up`] says
    /// (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
    pub fn caught_up(&self) -> bool {
        match self {
            SyncHealth::NoBackend => true,
            SyncHealth::Cloud(sync) => sync.caught_up,
        }
    }
}

/// The sync of a store whose backend is its object in the cloud.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudSync {
    /// Whether the sync's socket to the cloud is open, as LiveStore's
    /// client reports its connection. Always false once the store's shut
    /// has begun.
    pub connected: bool,
    /// How many of the store's events its leader holds on the host that
    /// the cloud has not yet confirmed.
    pub waiting: usize,
    /// Whether the store's copy has caught up with its object: it holds
    /// the object's head as the object answered the sync's last pull when
    /// it began, as [`Heads::caught_up`] says. False until a pull has had
    /// the object's answer, so a fresh copy that holds nothing yet is not
    /// caught up (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
    /// False too while a proof that its restored history waits on, or the
    /// restore that the proof refused, stands
    /// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
    pub caught_up: bool,
    /// The object's head and the copy's.
    pub heads: Heads,
    /// The sync's last failure, of a token ask, a connection, a push or a
    /// pull. A later failure replaces it, and nothing else clears it while
    /// the store is open. A server's answer that it is ahead is none.
    pub last_error: Option<SyncFailure>,
    /// The cloud's refusal of the sync's token, naming the store, which
    /// stops its token asks for an hour after it (a-host-has-no-runner,
    /// a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour).
    /// The sync's first ask after the hour drops it, and a refusal of that
    /// ask takes its place.
    pub token_refusal: Option<String>,
    /// The cloud's refusal of the store's push, which holds the refused
    /// event and each event after it on the host until the cloud takes
    /// them (a-refused-push-waits-on-its-copy-and-is-shown). The first push
    /// of one event or more that goes through drops it, and no other
    /// failure, connection, pull or token ask does.
    pub push_refusal: Option<PushRefusal>,
    /// The cloud's refusal of what the host says of itself, by a connect or
    /// by a change of it. A connect or a call that goes through drops it, and
    /// so does a change of the facts. It is no refusal of the sync's token,
    /// and stops no ask for one.
    pub facts_refusal: Option<HostFactsRefusal>,
    /// The object's last answer to a push of the store: that it took the
    /// push, that it is ahead of it, or that it refused it. A push that
    /// reaches no object gives no answer, so it leaves the last one as it
    /// was, and nothing else clears it while the store is open
    /// (a-push-that-meets-a-server-ahead-pulls-again-from-the-stores-head).
    pub last_answer: Option<PushAnswer>,
    /// The head that the last take of an account's ledger copy refused, as
    /// the copy's events do not give it, with the last head the copy took,
    /// each root that the events do not give, and the time of the refusal
    /// on the store's clock. A later refusal replaces it, the first take
    /// that takes a head drops it, and no other take, failure or sync does
    /// while the store is open. A store that is not a ledger copy never
    /// holds one
    /// (a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
    /// a-refused-push-waits-on-its-copy-and-is-shown).
    pub head_refusal: Option<HeadRefusal>,
    /// The proof that the copy's restored history waits on, from the
    /// opening of a copy behind the ledger's head until the proof holds,
    /// or the restore that the proof refused, for as long as the store is
    /// open. While either stands, the copy is not caught up. A store that
    /// its opening judged nothing of, or whose history holds the ledger's
    /// head, never holds one
    /// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
    /// a-refused-push-waits-on-its-copy-and-is-shown).
    pub proof: Option<Proof>,
}

/// The proof that a synced store's restored history waits on, or the
/// restore that it refused
/// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proof {
    /// The proof waits: the store's sync is held until the object's events
    /// after the restored head show that the ledger's head extends it.
    Waits {
        /// The store's head at its opening.
        restored: HeadAt,
        /// The ledger's head that the tool gave.
        ledger: HeadAt,
    },
    /// The proof refused the restore, so the store's sync stays held while
    /// it is open and it takes no commit.
    Refused(RestoreRefusal),
}

impl CloudSync {
    /// The words of what waits to go of the store `store`, or none where
    /// no event waits: how many of its events its object has not taken,
    /// the object's last answer to a push of the store with when it came,
    /// or that no push has had one, whether it is connected, and the
    /// sync's last error with when it happened. A tool's wait on its sync
    /// that runs out gives these words, so it names why.
    pub fn waits(&self, store: &str) -> Option<String> {
        if self.waiting == 0 {
            return None;
        }
        let events = if self.waiting == 1 { "event" } else { "events" };
        let mut words = format!(
            "the store {store} holds {} {events} that its object has not taken",
            self.waiting
        );
        match &self.last_answer {
            Some(answer) => words.push_str(&format!(
                "; the object's last answer to a push of the store, at {}: {}",
                stamp(answer.at),
                answer.words
            )),
            None => words.push_str("; no push of the store has had an answer from the object"),
        }
        if !self.connected {
            words.push_str("; the store is not connected to its object");
        }
        if let Some(failure) = &self.last_error {
            words.push_str(&format!(
                "; the sync's last error, at {}: {}",
                stamp(failure.at),
                failure.words
            ));
        }
        Some(words)
    }

    /// The words of a copy of the store `store` that has not caught up
    /// with its object, or none where it has: the proof that its restored
    /// history waits on, with both heads, or the restore that the proof
    /// refused, where either stands, the object's head as the sync's last
    /// pull had it, or that no pull has had the object's answer, the
    /// copy's head, whether it is connected, and the sync's last error with
    /// when it happened. A tool's wait for its copy that
    /// runs out gives these words, so it names why, and never reads the
    /// copy as if the object held nothing
    /// (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
    pub fn behind(&self, store: &str) -> Option<String> {
        if self.caught_up {
            return None;
        }
        let mut words =
            format!("the copy of the store {store} has not caught up with its object: ");
        match &self.proof {
            Some(Proof::Waits { restored, ledger }) => words.push_str(&format!(
                "it waits for the proof that the ledger's head at size {} with the root {} extends its head at size {} with the root {}; ",
                ledger.size, ledger.root, restored.size, restored.root
            )),
            Some(Proof::Refused(refusal)) => words.push_str(&format!("{refusal}; ")),
            None => {}
        }
        match self.heads.object {
            Some(object) => words.push_str(&format!(
                "the object's head was event {object} when the sync connected"
            )),
            None => words.push_str("no pull of the sync has had the object's answer"),
        }
        match self.heads.copy {
            0 => words.push_str(", and the copy holds none of its events"),
            copy => words.push_str(&format!(
                ", and the copy holds its events up to event {copy}"
            )),
        }
        if !self.connected {
            words.push_str("; the store is not connected to its object");
        }
        if let Some(failure) = &self.last_error {
            words.push_str(&format!(
                "; the sync's last error, at {}: {}",
                stamp(failure.at),
                failure.words
            ));
        }
        Some(words)
    }
}

/// The head of a store's object and of its copy, each the number of an
/// event of the object's log, as LiveStore numbers it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Heads {
    /// The number of the object's last event, as the object answered the
    /// sync's last pull when the pull began: the last event of its first
    /// answer, or the pull's cursor where that answer held none, and the
    /// count of the events that the answer says remain after it. None
    /// until a pull has had an answer that says how many remain.
    pub object: Option<i64>,
    /// The number of the last of the object's events that the copy holds,
    /// as LiveStore's own pull brought them: the head that LiveStore's
    /// session holds in the tables that the tool reads, never past the
    /// head that its leader holds. 0 for a copy that holds none.
    pub copy: i64,
}

impl Heads {
    /// Whether the copy holds the object's head: a pull has had the
    /// object's answer, and the copy's head is at it or past it.
    pub fn caught_up(&self) -> bool {
        self.object.is_some_and(|object| self.copy >= object)
    }
}

/// A store's copy that has caught up with its source, as
/// [`crate::store::OpenStore::caught_up`] answers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaughtUp {
    /// The store has no backend, so its copy is its own source.
    NoBackend,
    /// The copy holds the object's head: the heads of both.
    At(Heads),
}

/// A store's copy that had not caught up with its object within the bound
/// that its tool named, or before the store shut, as
/// [`crate::store::OpenStore::caught_up`] answers it. A tool whose read
/// needs the store's source answers that read as unreadable, in these
/// words, and never as if the object held nothing
/// (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotCaughtUp {
    /// The store's id.
    pub store: String,
    /// The bound of the wait.
    pub within: Duration,
    /// The store's sync health at the end of the wait, with the object's
    /// head and the copy's, boxed so that the answer of a wait stays small.
    pub sync: Box<CloudSync>,
}

impl fmt::Display for NotCaughtUp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let behind = self.sync.behind(&self.store).unwrap_or_else(|| {
            format!(
                "the copy of the store {} has caught up with its object",
                self.store
            )
        });
        write!(f, "{behind}, after a wait of {}", spoken(self.within))
    }
}

impl std::error::Error for NotCaughtUp {}

/// `span` as a person reads a wait's bound: in seconds where it is whole
/// seconds, and otherwise in milliseconds.
fn spoken(span: Duration) -> String {
    if span.subsec_nanos() == 0 {
        let unit = if span.as_secs() == 1 {
            "second"
        } else {
            "seconds"
        };
        format!("{} {unit}", span.as_secs())
    } else {
        format!("{} ms", span.as_millis())
    }
}

/// `at` in RFC 3339, as a person reads a time in a tool's words.
fn stamp(at: OffsetDateTime) -> String {
    at.format(&Rfc3339).unwrap_or_else(|_| at.to_string())
}

/// The object's answer to a push of a store: its words and when it came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushAnswer {
    /// The answer in weir's words, which name what the object answered:
    /// that it took the push and of how many events, that it is ahead of
    /// the push, or that it refused it, in the cloud's words.
    pub words: String,
    /// When it came, on the store's clock.
    pub at: OffsetDateTime,
}

/// The cloud's refusal of a store's push: the event it refused and why,
/// in the cloud's words, which name the event and hold no value of its
/// arguments
/// (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushRefusal {
    /// The name of the event that the cloud refused, as the store's schema
    /// names it.
    pub event: String,
    /// The cloud's words, which name the event and say why.
    pub reason: String,
    /// When the cloud first refused the event for this reason, on the
    /// store's clock. A refusal of the same event for the same reason keeps
    /// it, so it says how long the events have waited.
    pub since: OffsetDateTime,
}

/// The cloud's refusal of what the host says of itself, in the cloud's own
/// words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostFactsRefusal {
    /// The check that refused it, as the cloud names it: `facts`, `size` or
    /// `host`.
    pub refused: String,
    /// Why, in the cloud's words.
    pub words: String,
    /// When the cloud first refused the facts so, on the store's clock.
    pub since: OffsetDateTime,
}

/// One failure of a store's sync: its words and when it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncFailure {
    /// The failure's own words.
    pub words: String,
    /// When it happened, on the store's clock.
    pub at: OffsetDateTime,
}

/// What the sync of a store with the cloud as its backend keeps while the
/// store is open: its last failure, its token refusal, its push refusal
/// and the object's last answer to a push, behind one lock, the object's
/// head as the sync's last pull had it, on a watch that a wait for the
/// copy follows, and the store's clock, made at its opening, that gives
/// each failure and each push refusal its time. The header provider and
/// the watch on LiveStore's backend write it, and the store reads it at
/// each ask. Once the store's halt is set at its shut, it keeps and drops
/// nothing more, so the health stays as it was at the shut
/// (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend,
/// a-refused-push-waits-on-its-copy-and-is-shown,
/// a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
pub(crate) struct Memory {
    kept: Mutex<Kept>,
    object_head: watch::Sender<Option<i64>>,
    clock: Clock,
    halt: Halt,
}

/// The parts of the health that only the memory holds.
#[derive(Default)]
struct Kept {
    last_error: Option<SyncFailure>,
    token_refusal: Option<Refusal>,
    push_refusal: Option<PushRefusal>,
    facts_refusal: Option<HostFactsRefusal>,
    last_answer: Option<PushAnswer>,
    head_refusal: Option<HeadRefusal>,
    proof: Option<Proof>,
}

/// The cloud's refusal of the sync's token: its words, and when it came,
/// on tokio's clock.
struct Refusal {
    words: String,
    at: Instant,
}

impl Memory {
    /// A memory with nothing kept, on a clock that starts at the system
    /// time now and advances with the current runtime's clock, which
    /// keeps nothing once `halt` is set.
    pub(crate) fn new(halt: &Halt) -> Arc<Memory> {
        Arc::new(Memory {
            kept: Mutex::default(),
            object_head: watch::channel(None).0,
            clock: Clock::system(),
            halt: halt.clone(),
        })
    }

    /// Locks what the memory keeps, even if a thread panicked while
    /// holding the lock.
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `words` as the sync's last failure, at the clock's time now,
    /// in place of the one before it.
    pub(crate) fn failed(&self, words: String) {
        if self.halt.halted() {
            return;
        }
        let at = self.clock.now();
        self.kept().last_error = Some(SyncFailure { words, at });
    }

    /// Keeps `words` as the cloud's refusal that stops the sync's token
    /// asks, from now, in place of the one before it.
    pub(crate) fn refuse(&self, words: String) {
        if self.halt.halted() {
            return;
        }
        let at = Instant::now();
        self.kept().token_refusal = Some(Refusal { words, at });
    }

    /// Keeps the cloud's refusal of a push of `event`, in the cloud's words
    /// `reason`. A held refusal of the same event for the same reason stays
    /// with its time; otherwise this one takes its place, at the clock's
    /// time now.
    pub(crate) fn refused(&self, event: String, reason: String) {
        if self.halt.halted() {
            return;
        }
        let mut kept = self.kept();
        let held = kept
            .push_refusal
            .as_ref()
            .is_some_and(|held| held.event == event && held.reason == reason);
        if !held {
            let since = self.clock.now();
            kept.push_refusal = Some(PushRefusal {
                event,
                reason,
                since,
            });
        }
    }

    /// Drops the cloud's refusal of a push, once a push goes through.
    pub(crate) fn pushed(&self) {
        if self.halt.halted() {
            return;
        }
        self.kept().push_refusal = None;
    }

    /// Keeps `refusal` as the cloud's of the host's facts. The same refusal
    /// stays with its time.
    pub(crate) fn facts_refused(&self, refusal: &FactsRefusal) {
        if self.halt.halted() {
            return;
        }
        let mut kept = self.kept();
        let held = kept
            .facts_refusal
            .as_ref()
            .is_some_and(|held| held.refused == refusal.refused && held.words == refusal.words);
        if !held {
            kept.facts_refusal = Some(HostFactsRefusal {
                refused: refusal.refused.clone(),
                words: refusal.words.clone(),
                since: self.clock.now(),
            });
        }
    }

    /// Drops the refusal of the host's facts, once the cloud took them or
    /// they changed.
    pub(crate) fn facts_taken(&self) {
        if self.halt.halted() {
            return;
        }
        self.kept().facts_refusal = None;
    }

    /// Keeps `words` as the object's last answer to a push, at the clock's
    /// time now, in place of the one before it.
    pub(crate) fn answered(&self, words: String) {
        if self.halt.halted() {
            return;
        }
        let at = self.clock.now();
        self.kept().last_answer = Some(PushAnswer { words, at });
    }

    /// Keeps `refusal` as the head that a take of the ledger copy's head
    /// refused, at the clock's time now, in place of the one before it,
    /// and gives it with its time.
    pub(crate) fn head_refused(&self, mut refusal: HeadRefusal) -> HeadRefusal {
        refusal.at = self.clock.now();
        if !self.halt.halted() {
            self.kept().head_refusal = Some(refusal.clone());
        }
        refusal
    }

    /// Keeps the proof that the store's restored history, at `restored`,
    /// waits on, against the ledger's head `ledger`.
    pub(crate) fn proof_waits(&self, restored: HeadAt, ledger: HeadAt) {
        if self.halt.halted() {
            return;
        }
        self.kept().proof = Some(Proof::Waits { restored, ledger });
    }

    /// Drops the proof that waits, once it holds.
    pub(crate) fn proof_held(&self) {
        if self.halt.halted() {
            return;
        }
        self.kept().proof = None;
    }

    /// Keeps `refusal` as the refusal of the store's restore that its proof
    /// made, at the clock's time now, for as long as the store is open, and
    /// gives it with its time.
    pub(crate) fn restore_refused(&self, mut refusal: RestoreRefusal) -> RestoreRefusal {
        refusal.at = self.clock.now();
        if !self.halt.halted() {
            self.kept().proof = Some(Proof::Refused(refusal.clone()));
        }
        refusal
    }

    /// The refusal of the store's restore that its proof made, or none.
    pub(crate) fn restore_refusal(&self) -> Option<RestoreRefusal> {
        match &self.kept().proof {
            Some(Proof::Refused(refusal)) => Some(refusal.clone()),
            _ => None,
        }
    }

    /// Drops the head that a take refused, once a take takes a head.
    pub(crate) fn head_taken(&self) {
        if self.halt.halted() {
            return;
        }
        self.kept().head_refusal = None;
    }

    /// Keeps `head` as the object's head, as a pull's first answer that
    /// says how many events remain gives it, in place of the one before
    /// it.
    pub(crate) fn object_answered(&self, head: i64) {
        if self.halt.halted() {
            return;
        }
        self.object_head.send_if_modified(|kept| {
            let moved = *kept != Some(head);
            *kept = Some(head);
            moved
        });
    }

    /// The object's head that the memory keeps, on a watch that moves at
    /// each new one.
    pub(crate) fn object_head(&self) -> watch::Receiver<Option<i64>> {
        self.object_head.subscribe()
    }

    /// The cloud's refusal that stops the sync's token asks, while less
    /// than [`REFUSAL_KEPT_FOR`] has passed since it came. A refusal kept
    /// longer is dropped, and the sync asks again.
    pub(crate) fn refusal(&self) -> Option<String> {
        let mut kept = self.kept();
        let words = kept
            .token_refusal
            .as_ref()
            .filter(|refusal| refusal.at.elapsed() < REFUSAL_KEPT_FOR)
            .map(|refusal| refusal.words.clone());
        if words.is_none() && !self.halt.halted() {
            kept.token_refusal = None;
        }
        words
    }

    /// The health of a store whose connection is `connected`, whose
    /// leader holds `waiting` events that the cloud has not confirmed and
    /// whose copy holds the object's events up to `copy`, with the object's
    /// head, the last failure, the token refusal, the push refusal and the
    /// object's last answer kept now.
    pub(crate) fn cloud(&self, connected: bool, waiting: usize, copy: i64) -> CloudSync {
        let heads = Heads {
            object: *self.object_head.borrow(),
            copy,
        };
        let kept = self.kept();
        CloudSync {
            connected,
            waiting,
            caught_up: heads.caught_up() && kept.proof.is_none(),
            heads,
            last_error: kept.last_error.clone(),
            token_refusal: kept
                .token_refusal
                .as_ref()
                .map(|refusal| refusal.words.clone()),
            push_refusal: kept.push_refusal.clone(),
            facts_refusal: kept.facts_refusal.clone(),
            last_answer: kept.last_answer.clone(),
            head_refusal: kept.head_refusal.clone(),
            proof: kept.proof.clone(),
        }
    }
}
