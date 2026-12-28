//! How a resident runs its work: every task on one tracker under one tree
//! of stop tokens, the synchronous core's calls on tokio's bounded
//! blocking pool, the single runtime that the resident's `main` builds,
//! and the clock that the async edge passes to the core
//! (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate,
//! a-residents-core-stays-synchronous-behind-a-tokio-edge,
//! the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock).
//!
//! When a core call panics, the panic either propagates to the task that
//! awaits it ([`Tasks::core`]) or comes back as the panic's message
//! ([`Tasks::core_caught`]). The second lets a resident that serves
//! clients fail only the request that panicked and keep serving
//! (a-core-call-can-answer-its-panic-as-words).
//!
//! A stop is bounded at each step, so that no wait on another tool or a
//! remote holds it (no-wait-on-another-tool-holds-a-resident-past-its-bounds):
//! each core call is given a [`Halt`] that the stop sets, for the call to
//! hand to its waits; [`Tasks::stop`] waits no longer than the bound that
//! the tool gives, and says what still runs; and the runtime's drop waits
//! at most [`DROPS_WITHIN`] for a call that is still blocked.

use std::any::Any;
use std::fmt;
use std::future::Future;
use std::io;
use std::ops::Deref;
use std::sync::Arc;
use std::time::Duration;

use time::OffsetDateTime;
use tokio::runtime::Runtime;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use tokio_util::task::task_tracker::TaskTrackerToken;
use tokio_util::task::TaskTracker;
use weir_bounded::{span, Halt};

use crate::hang::{self, Watched};

/// The most that the drop of a [`ResidentRuntime`] waits for the runtime's
/// threads: time for each to drop its task, and so for a child's guard to
/// kill its group (workers-end-with-their-owner).
pub const DROPS_WITHIN: Duration = Duration::from_secs(1);

/// A resident's tasks, or one scope of them. It holds the resident's
/// single tracker, which tracks every task; the scope's own tracker, which
/// tracks only the scope's tasks; the scope's stop token, a child of its
/// parent scope's token; and the count of the tasks that set the core
/// calls' halts, which the resident's tracker tracks too.
#[derive(Clone, Debug)]
pub struct Tasks {
    resident: TaskTracker,
    scopes: Vec<TaskTracker>,
    halts: TaskTracker,
    token: CancellationToken,
}

impl Default for Tasks {
    fn default() -> Tasks {
        Tasks::new()
    }
}

impl Tasks {
    /// A resident's tasks, with a new tracker and a new root stop token.
    pub fn new() -> Tasks {
        Tasks {
            resident: TaskTracker::new(),
            scopes: Vec::new(),
            halts: TaskTracker::new(),
            token: CancellationToken::new(),
        }
    }

    /// A new scope under these tasks, for one part of the resident, such
    /// as a place or a repository. Its tasks run on the resident's tracker
    /// under a child of this stop token. Stopping the scope ends only its
    /// own tasks, and stopping these tasks ends the scope's tasks too.
    pub fn scope(&self) -> Tasks {
        let mut scopes = self.scopes.clone();
        scopes.push(TaskTracker::new());
        Tasks {
            resident: self.resident.clone(),
            scopes,
            halts: self.halts.clone(),
            token: self.token.child_token(),
        }
    }

    /// The stop token of these tasks.
    pub fn token(&self) -> &CancellationToken {
        &self.token
    }

    /// The resident's single tracker, which tracks every task of every
    /// scope.
    pub fn tracker(&self) -> &TaskTracker {
        &self.resident
    }

    /// Spawns `task` on the resident's tracker, tracked by this scope and
    /// every scope above it, and passes it the stop token of these tasks.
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

    /// Runs `call`, a synchronous call into the core, on the runtime's
    /// blocking pool as a task of the resident's tracker, and returns its
    /// result. If the call panics, the caller panics with the call's own
    /// payload.
    ///
    /// The call is given a halt for its waits on another tool or a remote.
    /// A stop of these tasks, or of a scope above them, sets it, also where
    /// the caller has dropped, and then waits for the call to return,
    /// within the stop's bound.
    pub async fn core<T, F>(&self, call: F) -> T
    where
        F: FnOnce(&Halt) -> T + Send + 'static,
        T: Send + 'static,
    {
        match self.blocking(call).await {
            Ok(answer) => answer,
            Err(payload) => std::panic::resume_unwind(payload),
        }
    }

    /// Runs `call` as [`Tasks::core`] does, on the blocking pool as a task
    /// of the resident's tracker, and returns its result. A panic in the
    /// call ends only that call: the caller gets [`Panicked`], which holds
    /// the panic's message, and carries on. A resident that serves clients
    /// can then refuse that one request and keep serving
    /// (a-core-call-can-answer-its-panic-as-words). The call is given the
    /// same halt, and a stop waits for it in the same way.
    pub async fn core_caught<T, F>(&self, call: F) -> Result<T, Panicked>
    where
        F: FnOnce(&Halt) -> T + Send + 'static,
        T: Send + 'static,
    {
        self.blocking(call).await.map_err(Panicked::of)
    }

    /// Runs `call` on the blocking pool as a task of the resident's
    /// tracker, tracked by every scope until it ends, with a halt that
    /// follows the stop token. Returns its result, or the payload of its
    /// panic.
    async fn blocking<T, F>(&self, call: F) -> Result<T, Box<dyn Any + Send>>
    where
        F: FnOnce(&Halt) -> T + Send + 'static,
        T: Send + 'static,
    {
        let held = self.held();
        let (halt, running) = self.halt();
        let answered = self.resident.spawn_blocking(move || {
            let answer = call(&halt);
            drop(running);
            drop(held);
            answer
        });
        match answered.await {
            Ok(answer) => Ok(answer),
            Err(error) if error.is_panic() => Err(error.into_panic()),
            Err(error) => panic!("the core call did not run: {error}"),
        }
    }

    /// A halt for one core call, and what the call holds while it runs. A
    /// task of its own on the resident's tracker sets the halt once the
    /// stop token of these tasks is cancelled, or ends with the call. The
    /// future that awaits the call does not set it, so the halt is set
    /// though that future has dropped.
    fn halt(&self) -> (Halt, oneshot::Sender<()>) {
        let halt = Halt::default();
        let (running, ended) = oneshot::channel::<()>();
        let (set, stop, counted) = (halt.clone(), self.token.clone(), self.halts.token());
        self.resident.spawn(async move {
            tokio::select! {
                () = stop.cancelled() => set.halt(),
                _ = ended => {}
            }
            drop(counted);
        });
        (halt, running)
    }

    /// Stops these tasks: cancels their stop token, which sets the halt of
    /// each of their core calls, and returns once every task of this scope
    /// and of every scope under it has ended, or once `within` has passed,
    /// on tokio's clock, with how many still run.
    ///
    /// weir gives no bound of its own: the tool knows how long its service
    /// manager and a client at a hand-over wait, and leaves room in that
    /// for the runtime's drop ([`DROPS_WITHIN`]). A child whose grace is
    /// longer than the bound is killed as the runtime drops its owner task.
    pub async fn stop(&self, within: Duration) -> Result<(), StillRunning> {
        if tokio::time::timeout(within, self.ended()).await.is_ok() {
            return Ok(());
        }
        match self.running() {
            0 => Ok(()),
            count => Err(StillRunning { count, within }),
        }
    }

    /// Cancels the stop token of these tasks, and returns once every one of
    /// them has ended, with no bound: the kit's end, which the test's limit
    /// bounds on the system's clock, waits so, since a bound on the test's
    /// paused clock would pass at once.
    pub(crate) async fn ended(&self) {
        self.token.cancel();
        let own = self.scopes.last().unwrap_or(&self.resident);
        own.close();
        own.wait().await;
    }

    /// How many tasks and core calls of this scope and of every scope under
    /// it run now. The tasks that set the halts, which end at the stop
    /// token, are on the resident's tracker alone and are left out.
    pub(crate) fn running(&self) -> usize {
        match self.scopes.last() {
            Some(own) => own.len(),
            None => self.resident.len().saturating_sub(self.halts.len()),
        }
    }

    /// A token from each scope's own tracker, so that each scope's wait
    /// includes the task until it ends.
    fn held(&self) -> Vec<TaskTrackerToken> {
        self.scopes.iter().map(TaskTracker::token).collect()
    }

    /// A token from the resident's tracker and from each scope's own,
    /// held while a task is being set up, such as a child's owner while
    /// its process forks. A stop that arrives meanwhile waits for the task.
    pub(crate) fn hold(&self) -> Vec<TaskTrackerToken> {
        let mut held = self.held();
        held.push(self.resident.token());
        held
    }
}

/// A core call's panic, as [`Tasks::core_caught`] returns it: the panic's
/// message when the payload is a `String` or a `&str`, and no message for
/// any other payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panicked {
    words: Option<String>,
}

impl Panicked {
    /// The panic with the payload `payload`, keeping its message if it
    /// has one.
    pub(crate) fn of(payload: Box<dyn Any + Send>) -> Panicked {
        let words = match payload.downcast::<String>() {
            Ok(words) => Some(*words),
            Err(payload) => payload
                .downcast_ref::<&str>()
                .map(|words| words.to_string()),
        };
        Panicked { words }
    }

    /// The panic's message, or `None` if its payload held none.
    pub fn words(&self) -> Option<&str> {
        self.words.as_deref()
    }
}

impl fmt::Display for Panicked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.words {
            Some(words) => write!(f, "the core call panicked: {words}"),
            None => f.write_str("the core call panicked with no words"),
        }
    }
}

impl std::error::Error for Panicked {}

/// What a stop left running at its bound: how many tasks and core calls,
/// and the bound that passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StillRunning {
    /// How many tasks and core calls still run.
    pub count: usize,
    /// The stop's bound.
    pub within: Duration,
}

impl fmt::Display for StillRunning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let runs = if self.count == 1 { "runs" } else { "run" };
        write!(
            f,
            "{} of the resident's tasks and core calls still {runs} {} after the stop",
            self.count,
            span(self.within)
        )
    }
}

impl std::error::Error for StillRunning {}

/// A resident's single runtime, built in its `main`: multi-threaded, with
/// every driver enabled and at most `blocking` threads in the blocking
/// pool. A thread beside it ends the process where the runtime, or a turn
/// of a queue on it, stands still for 60 seconds, with one line in the
/// resident's log that names what stood still.
pub fn runtime(blocking: usize) -> io::Result<ResidentRuntime> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .max_blocking_threads(blocking)
        .build()?;
    let watched = hang::watch(runtime.handle())?;
    Ok(ResidentRuntime {
        runtime: Some(runtime),
        watched,
    })
}

/// A resident's runtime, which is tokio's [`Runtime`] but for its drop:
/// tokio's own waits for ever for a blocked core call, and this one drops
/// each task that is left and waits at most [`DROPS_WITHIN`] for the
/// runtime's threads, so that `main` returns though a call is blocked.
#[derive(Debug)]
pub struct ResidentRuntime {
    runtime: Option<Runtime>,
    watched: Arc<Watched>,
}

impl Deref for ResidentRuntime {
    type Target = Runtime;

    fn deref(&self) -> &Runtime {
        self.runtime
            .as_ref()
            .expect("the runtime is there until its drop")
    }
}

impl Drop for ResidentRuntime {
    fn drop(&mut self) {
        // Before the threads end, as a blocked one can outlive this.
        self.watched.ends();
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_timeout(DROPS_WITHIN);
        }
    }
}

/// The wall-clock time that the async edge passes to the core: a start
/// time that advances as tokio's clock advances, so the core's time stands
/// still whenever tokio's clock is paused.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    start: OffsetDateTime,
    started: tokio::time::Instant,
}

impl Clock {
    /// A clock that reads `start` now and advances with the current
    /// runtime's clock.
    pub fn starting(start: OffsetDateTime) -> Clock {
        Clock {
            start,
            started: tokio::time::Instant::now(),
        }
    }

    /// A resident's clock, starting at the system time.
    pub fn system() -> Clock {
        Clock::starting(OffsetDateTime::now_utc())
    }

    /// The current wall-clock time: the start time plus how far tokio's
    /// clock has advanced since.
    pub fn now(&self) -> OffsetDateTime {
        self.start + self.elapsed()
    }

    /// How far tokio's clock has advanced since the start.
    pub fn elapsed(&self) -> Duration {
        tokio::time::Instant::now() - self.started
    }
}
