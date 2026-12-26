//! The points at which a test kills a tool's queues, as a kill of its
//! process would end them there. Without the feature `kit` nothing can kill
//! them, and each point is passed at once.

use std::future::Future;

#[cfg(feature = "kit")]
use std::sync::{Mutex, PoisonError};

#[cfg(feature = "kit")]
use tokio_util::sync::CancellationToken;

/// One of the four points at which a test kills a tool's queues.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    clippy::enum_variant_names,
    reason = "each point is named by what it comes before, as the restart cases name them"
)]
pub enum StopPoint {
    /// The function answered a message that is no act's end, and none of
    /// its events is committed.
    BeforeCommit,
    /// The event that begins an act is committed, and the act has not run.
    BeforeRun,
    /// An act ran, and the events that its end gave are not committed.
    BeforeEndCommit,
    /// News waits, and the function has not got it.
    BeforeNews,
}

/// Where a test has the queues killed, and whether they were.
#[derive(Default)]
pub(super) struct Probe {
    #[cfg(feature = "kit")]
    armed: Mutex<Option<StopPoint>>,
    #[cfg(feature = "kit")]
    killed: CancellationToken,
}

#[cfg(not(feature = "kit"))]
impl Probe {
    /// Passes the point.
    pub(super) async fn at(&self, _: StopPoint) {}

    /// Runs `task` to its end.
    pub(super) async fn until_killed(&self, task: impl Future<Output = ()>) {
        task.await;
    }
}

#[cfg(feature = "kit")]
impl Probe {
    /// Has the queues killed at `point`.
    pub(super) fn arm(&self, point: StopPoint) {
        *self.armed.lock().unwrap_or_else(PoisonError::into_inner) = Some(point);
    }

    /// Kills the queues now.
    pub(super) fn kill(&self) {
        self.killed.cancel();
    }

    /// The token that is cancelled at the kill.
    pub(super) fn killed(&self) -> &CancellationToken {
        &self.killed
    }

    /// Kills the queues and never returns where the test named `point`, and
    /// else passes it.
    pub(super) async fn at(&self, point: StopPoint) {
        let armed = *self.armed.lock().unwrap_or_else(PoisonError::into_inner);
        if armed == Some(point) {
            self.kill();
            std::future::pending::<()>().await;
        }
    }

    /// Runs `task` to its end, or drops it where it is at the kill.
    pub(super) async fn until_killed(&self, task: impl Future<Output = ()>) {
        tokio::select! {
            biased;
            () = self.killed.cancelled() => {}
            () = task => {}
        }
    }
}
