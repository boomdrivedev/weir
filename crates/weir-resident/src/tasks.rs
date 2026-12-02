//! A resident's tasks: one tracker under one tree of stop tokens, its
//! core's calls on the bounded blocking pool, the one runtime that its
//! `main` builds, and the clock that its edge gives its core
//! (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate,
//! a-residents-core-stays-synchronous-behind-a-tokio-edge,
//! the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock).

use std::future::Future;
use std::io;
use std::time::Duration;

use time::OffsetDateTime;
use tokio::runtime::Runtime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::task_tracker::TaskTrackerToken;
use tokio_util::task::TaskTracker;

/// A resident's tasks, or one scope of them: the resident's one tracker,
/// which holds every task, the scope's own tracker, which holds the
/// scope's tasks alone, and the scope's stop token, a child of its
/// parent's.
#[derive(Clone, Debug)]
pub struct Tasks {
    resident: TaskTracker,
    scopes: Vec<TaskTracker>,
    token: CancellationToken,
}

impl Default for Tasks {
    fn default() -> Tasks {
        Tasks::new()
    }
}

impl Tasks {
    /// A resident's tasks, with a new tracker and a new root token.
    pub fn new() -> Tasks {
        Tasks {
            resident: TaskTracker::new(),
            scopes: Vec::new(),
            token: CancellationToken::new(),
        }
    }

    /// A scope of these tasks, for a part of the resident such as a place
    /// or a repository: its tasks run on the resident's tracker, under a
    /// child of this stop token. Its stop ends its own tasks alone, and a
    /// stop of these tasks ends its tasks too.
    pub fn scope(&self) -> Tasks {
        let mut scopes = self.scopes.clone();
        scopes.push(TaskTracker::new());
        Tasks {
            resident: self.resident.clone(),
            scopes,
            token: self.token.child_token(),
        }
    }

    /// The stop token of these tasks.
    pub fn token(&self) -> &CancellationToken {
        &self.token
    }

    /// The resident's one tracker, which holds every task of each scope.
    pub fn tracker(&self) -> &TaskTracker {
        &self.resident
    }

    /// Runs `task` on the resident's tracker, held by this scope and each
    /// scope above it, and gives it the stop token of these tasks.
    pub fn spawn<F, T>(
        &self,
        task: impl FnOnce(CancellationToken) -> F,
    ) -> tokio::task::JoinHandle<T>
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        let held = self.held();
        let task = task(self.token.clone());
        self.resident.spawn(async move {
            let answer = task.await;
            drop(held);
            answer
        })
    }

    /// Runs `call`, a synchronous call of the core, on the runtime's
    /// blocking pool as a task of the resident's tracker, and gives its
    /// answer. A panic in the call panics the caller with the call's own
    /// payload. A stop waits for the call to answer.
    pub async fn core<T, F>(&self, call: F) -> T
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let held = self.held();
        let answered = self.resident.spawn_blocking(move || {
            let answer = call();
            drop(held);
            answer
        });
        match answered.await {
            Ok(answer) => answer,
            Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
            Err(error) => panic!("the core call did not run: {error}"),
        }
    }

    /// Stops these tasks: cancels their token, and returns once every task
    /// of this scope, and of each scope under it, has ended.
    pub async fn stop(&self) {
        self.token.cancel();
        let own = self.scopes.last().unwrap_or(&self.resident);
        own.close();
        own.wait().await;
    }

    /// A token of each scope's own tracker, so that each scope's wait
    /// holds the task until it ends.
    fn held(&self) -> Vec<TaskTrackerToken> {
        self.scopes.iter().map(TaskTracker::token).collect()
    }

    /// A token of the resident's tracker and of each scope's own, held
    /// while a task is made ready to start, such as a child's owner while
    /// its process forks: a stop that comes meanwhile waits for the task.
    pub(crate) fn hold(&self) -> Vec<TaskTrackerToken> {
        let mut held = self.held();
        held.push(self.resident.token());
        held
    }
}

/// A resident's one runtime, for its `main`: several threads, every driver
/// on, and at most `blocking` threads in its blocking pool.
pub fn runtime(blocking: usize) -> io::Result<Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .max_blocking_threads(blocking)
        .build()
}

/// The wall time that the edge gives its core: its start time, moved on
/// as tokio's clock moves, so that the core's time stands still where
/// tokio's clock is paused.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    start: OffsetDateTime,
    started: tokio::time::Instant,
}

impl Clock {
    /// The clock that reads `start` now, on the current runtime's clock.
    pub fn starting(start: OffsetDateTime) -> Clock {
        Clock {
            start,
            started: tokio::time::Instant::now(),
        }
    }

    /// A resident's clock, which starts at the system's time.
    pub fn system() -> Clock {
        Clock::starting(OffsetDateTime::now_utc())
    }

    /// The wall time now: the start time and what tokio's clock has moved
    /// since.
    pub fn now(&self) -> OffsetDateTime {
        self.start + self.elapsed()
    }

    /// What tokio's clock has moved since the start.
    pub fn elapsed(&self) -> Duration {
        tokio::time::Instant::now() - self.started
    }
}
