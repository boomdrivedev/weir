//! What an open store answers of its sync with the cloud when its tool
//! asks: whether it is connected, how many of its events wait to go, its
//! sync's last error with when it happened, and the cloud's refusal that
//! stops its token asks for an hour
//! (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend).
//!
//! The health is plain data, read at the moment of the ask with no call to
//! the network, so a tool's own test can build one to show with no store.
//! No part of a token, a statement or a key is in it
//! (no-record-of-weirs-holds-a-secret).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use time::OffsetDateTime;
use tokio::time::Instant;
use weir_bounded::Halt;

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
/// store is open: its last failure and its token refusal, behind one lock,
/// and the store's clock, made at its opening, that gives each failure its
/// time. The header provider and the watch on LiveStore's backend write
/// it, and the store reads it at each ask. Once the store's halt is set at
/// its shut, it keeps nothing more, so the health stays as it was at the
/// shut.
pub(crate) struct Memory {
    kept: Mutex<Kept>,
    clock: Clock,
    halt: Halt,
}

/// The parts of the health that only the memory holds.
#[derive(Default)]
struct Kept {
    last_error: Option<SyncFailure>,
    token_refusal: Option<Refusal>,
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

    /// The health of a store whose connection is `connected` and whose
    /// leader holds `waiting` events that the cloud has not confirmed,
    /// with the last failure and the token refusal kept now.
    pub(crate) fn cloud(&self, connected: bool, waiting: usize) -> CloudSync {
        let kept = self.kept();
        CloudSync {
            connected,
            waiting,
            last_error: kept.last_error.clone(),
            token_refusal: kept
                .token_refusal
                .as_ref()
                .map(|refusal| refusal.words.clone()),
        }
    }
}
