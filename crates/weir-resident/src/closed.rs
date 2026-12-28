//! The end of a store that LiveStore shut by itself, as where its leader's
//! materializer fails. LiveStore says so on one signal alone, and the store
//! would answer no wait on it any more. weir then shuts the store as its tool
//! would, so that each wait on it ends and the resident goes on for its other
//! stores, and keeps the cause: one line in the resident's log, and the words
//! of every answer that the store no longer gives
//! (a-resident-writes-why-it-ends,
//! a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend).

use std::fmt;
use std::sync::{Arc, OnceLock};

use livestore::store::{await_shutdown, ShutdownDeferred};
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use crate::tasks::Clock;

/// Why a store is closed, though its tool did not shut it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closed {
    /// The store's id.
    pub store: String,
    /// Why LiveStore shut it, with no secret and no path of the computer.
    pub cause: String,
    /// When weir learned of it.
    pub at: OffsetDateTime,
}

impl fmt::Display for Closed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the store {} is closed, as LiveStore shut it by itself: {}; it stays closed until the resident starts again",
            self.store, self.cause
        )
    }
}

/// What an open store knows of its end by LiveStore alone.
#[derive(Debug, Default)]
pub(crate) struct ByItself {
    closed: OnceLock<Closed>,
    /// Cancelled once `closed` holds the cause.
    pub(crate) token: CancellationToken,
}

impl ByItself {
    /// Why the store is closed, or none where LiveStore did not shut it.
    pub(crate) fn closed(&self) -> Option<&Closed> {
        self.closed.get()
    }

    /// Waits until LiveStore shuts the store `id` by itself, as `ended` says,
    /// or until `shut` begins, which is the tool's end of it. Then keeps the
    /// cause, begins `shut` and writes the log's line.
    pub(crate) async fn follow(
        self: Arc<Self>,
        store: String,
        ended: ShutdownDeferred,
        shut: CancellationToken,
        tasks: TaskTracker,
    ) {
        let exit = tokio::select! {
            biased;
            () = shut.cancelled() => return,
            exit = await_shutdown(&ended) => exit,
        };
        let cause = match exit {
            Ok(()) => "it named no cause".to_string(),
            Err(error) => error.to_string(),
        };
        let closed = Closed {
            store,
            cause: weir_words::clean(&cause, &weir_words::Known::default()).words,
            at: Clock::system().now(),
        };
        let line = closed.to_string();
        let _ = self.closed.set(closed);
        self.token.cancel();
        shut.cancel();
        // The log can block.
        tasks.spawn_blocking(move || crate::run::tells(&line));
    }
}
