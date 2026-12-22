//! The kit's watch: a thread of the kit's own, outside the runtime, that
//! measures the test's limit and each real child's on the system's clock,
//! since the test's clock is paused and stands still while a real child
//! runs. It also holds the blocking task that keeps the paused clock still
//! while any real child runs. Where the test's runtime does not answer its
//! limit within weir-bounded's grace, as where the test blocks the kit's
//! one thread, the watch ends each live kit of the test's process, its own
//! among them, and then the process.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use weir_bounded::{span, GRACE};

use super::{live, LIMIT};
use crate::children::Watcher;

/// The kit's watch, shared by the kit, its children and its thread.
#[derive(Clone)]
pub(crate) struct Watch(Arc<Shared>);

struct Shared {
    state: Mutex<State>,
    moved: Condvar,
    thread: Mutex<Option<JoinHandle<()>>>,
    limit: Duration,
}

/// A real child's limit, as the watch measures it.
struct Limited {
    at: Instant,
    what: String,
    limit: Duration,
    token: CancellationToken,
}

#[derive(Default)]
struct State {
    test: Option<(Instant, oneshot::Sender<()>)>,
    answer_by: Option<Instant>,
    children: BTreeMap<u32, Limited>,
    failures: Vec<String>,
    running: usize,
    held: bool,
    done: bool,
}

impl Watch {
    /// Starts the watch of a test whose limit is `limit`: at the limit,
    /// `past` is sent, which wakes the runtime. A limit past the clock's
    /// end never comes.
    pub(crate) fn start(limit: Duration, past: oneshot::Sender<()>) -> Watch {
        let watch = Watch(Arc::new(Shared {
            state: Mutex::new(State {
                test: Instant::now().checked_add(limit).map(|at| (at, past)),
                ..State::default()
            }),
            moved: Condvar::new(),
            thread: Mutex::default(),
            limit,
        }));
        let watching = watch.clone();
        let thread = std::thread::Builder::new()
            .name("the kit's watch".into())
            .spawn(move || watching.watch())
            .expect("the kit's watch starts");
        *watch
            .0
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(thread);
        watch
    }

    /// The watch's state, though a thread panicked holding it.
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The thread: at each limit that passes, it wakes the runtime for the
    /// test, or cancels the child's token and keeps the child's failure.
    fn watch(&self) {
        let mut state = self.state();
        loop {
            if state.done {
                return;
            }
            let now = Instant::now();
            if state.test.as_ref().is_some_and(|(at, _)| *at <= now) {
                if let Some((_, past)) = state.test.take() {
                    let _ = past.send(());
                    state.answer_by = Some(now + GRACE);
                }
            }
            if state.answer_by.is_some_and(|by| by <= now) {
                drop(state);
                self.abandon();
            }
            let due: Vec<u32> = state
                .children
                .iter()
                .filter(|(_, child)| child.at <= now)
                .map(|(pid, _)| *pid)
                .collect();
            for pid in due {
                if let Some(child) = state.children.remove(&pid) {
                    state.failures.push(format!(
                        "the child `{}` was still running at its limit of {}, and was killed",
                        child.what,
                        span(child.limit)
                    ));
                    child.token.cancel();
                }
            }
            let next = state
                .children
                .values()
                .map(|child| child.at)
                .chain(state.test.as_ref().map(|(at, _)| *at))
                .chain(state.answer_by)
                .min();
            state = match next {
                Some(at) => {
                    let wait = at.saturating_duration_since(Instant::now());
                    self.0
                        .moved
                        .wait_timeout(state, wait)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0
                }
                None => self
                    .0
                    .moved
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner),
            };
        }
    }

    /// The end of a test whose runtime did not answer its limit within
    /// weir-bounded's grace: the words go to standard error past the
    /// test's capture; each live kit of the process, this one among them,
    /// ends as the kit's `Drop` ends one, its stop commands that have not
    /// run among it; and the test's process ends, failed.
    fn abandon(&self) -> ! {
        let _ = writeln!(
            std::io::stderr(),
            "the test was still running at its limit of {}, and its runtime did not answer within {}: its thread is blocked, so the kit ends each kit of the test's process, and the process",
            span(self.0.limit),
            span(GRACE)
        );
        live::end_each();
        std::process::exit(101);
    }

    /// Keeps `failure`, which fails the test at the kit's end.
    pub(crate) fn fail(&self, failure: String) {
        self.state().failures.push(failure);
    }

    /// The failures kept.
    pub(crate) fn failures(&self) -> Vec<String> {
        self.state().failures.clone()
    }

    /// Stops the watch: its thread ends, and the blocking task that holds
    /// the paused clock lets it go.
    pub(crate) fn stop(&self) {
        self.state().done = true;
        self.0.moved.notify_all();
        let thread = self
            .0
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }

    /// The blocking task that holds the paused clock while any real child
    /// runs.
    fn hold(&self) {
        let mut state = self.state();
        while state.running > 0 && !state.done {
            state = self
                .0
                .moved
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        state.held = false;
    }
}

/// How long the watch lets a real child run: the shorter of its call's
/// limit and [`LIMIT`], so that a call with a far limit still ends with its
/// test. A child of an earlier image, which has none, has [`LIMIT`].
pub(crate) fn held_to(limit: Option<Duration>) -> Duration {
    limit.map_or(LIMIT, |limit| limit.min(LIMIT))
}

impl Watcher for Watch {
    fn started(&self, pid: u32, what: &str, limit: Option<Duration>) -> CancellationToken {
        let token = CancellationToken::new();
        let limit = held_to(limit);
        let mut state = self.state();
        state.children.insert(
            pid,
            Limited {
                at: Instant::now() + limit,
                what: what.to_string(),
                limit,
                token: token.clone(),
            },
        );
        state.running += 1;
        if !state.held {
            state.held = true;
            let holding = self.clone();
            tokio::task::spawn_blocking(move || holding.hold());
        }
        drop(state);
        self.0.moved.notify_all();
        token
    }

    fn ended(&self, pid: u32) {
        let mut state = self.state();
        state.children.remove(&pid);
        state.running = state.running.saturating_sub(1);
        drop(state);
        self.0.moved.notify_all();
    }
}
