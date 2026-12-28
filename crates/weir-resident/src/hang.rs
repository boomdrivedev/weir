//! The end of a resident whose work stands still, so that its service
//! manager starts it again (the-service-manager-starts-each-resident).
//!
//! A plain thread, outside the runtime, looks at two things. The runtime
//! marks itself every few seconds, and each turn of a queue has a start.
//! Where the runtime made no mark for [`LIMIT`], or one turn ran for as
//! long, the thread has the resident's log take one line that names what
//! stood still (a-resident-writes-why-it-ends), and ends the process with
//! the exit code 1. It waits for nothing else, since what it would wait for
//! may be what stands still. The next start finds the open acts as after
//! any stop.
//!
//! [`tasks::runtime`](crate::tasks::runtime) watches the runtime that it
//! builds. A resident that builds its own is watched from the first store
//! that it opens while its [`Run`](crate::run::Run) goes on.
//!
//! Calls that hang and hold every thread of the blocking pool are not found:
//! the turns that wait for one do not count.
//!
//! What is no hang:
//!
//! - **A sleep of the computer.** [`Instant`] stands still in it on macOS
//!   and on Linux, and a clock that did not would show the thread late.
//! - **A thread that woke late.** The computer was too busy to run it, so
//!   the others may not have run either, and the count starts again.
//! - **An act**, however long it runs, and a turn that waits because acts
//!   hold every thread of the blocking pool: its time stands still until it
//!   has one.
//! - **A turn that goes from one bounded step to the next.** Each commit and
//!   each wait for the store's tables has a bound of its own, and the turn's
//!   count starts again at each, so no slow disk and no long history that
//!   comes from the cloud ends the process.
//! - **Nothing to do.** The runtime marks itself all the same.

use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use tokio::runtime::{Handle, Id, RuntimeFlavor};
use tokio::time::Instant;
use weir_bounded::span;
use weir_words::Held;

/// How long the runtime may make no mark, and one turn may run. No tool
/// sets it.
const LIMIT: Duration = Duration::from_secs(60);

/// How many times within the limit the runtime marks itself and the thread
/// looks: every 5 seconds.
const LOOKS: u32 = 12;

/// The most that the process's end waits for its line, as the log may be
/// what stands still.
const SAYS_WITHIN: Duration = Duration::from_secs(5);

/// The limit that a test gave in place of [`LIMIT`].
#[cfg(feature = "kit")]
pub(crate) static OF_TEST: std::sync::OnceLock<Duration> = std::sync::OnceLock::new();

/// The limit of this process.
fn limit() -> Duration {
    #[cfg(feature = "kit")]
    if let Some(limit) = OF_TEST.get() {
        return *limit;
    }
    LIMIT
}

/// What stood still for a limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Still {
    /// The runtime made no mark.
    Runtime(Duration),
    /// A turn ran on: its queue's thing and its message's kind.
    Turn {
        thing: String,
        kind: &'static str,
        limit: Duration,
    },
}

impl fmt::Display for Still {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Still::Runtime(limit) => write!(f, "the runtime stood still for {}", span(*limit)),
            Still::Turn { thing, kind, limit } => {
                // A request may name a thing that no check has seen yet
                // (no-record-of-weirs-holds-a-secret).
                match weir_words::holds(thing, Held::Secret) {
                    true => f.write_str("the queue of a thing whose name holds a secret")?,
                    false => write!(f, "the queue of `{thing}`")?,
                }
                write!(
                    f,
                    " stood still: its turn of {kind} ran for {}",
                    span(*limit)
                )
            }
        }
    }
}

/// A turn that runs.
#[derive(Debug)]
pub(crate) struct Runs {
    thing: String,
    kind: &'static str,
    /// Its start, or the end of its last step with a bound of its own, moved
    /// on by each wait for a thread that has ended.
    start: Instant,
    /// Since when it waits for a thread of the blocking pool.
    waits: Option<Instant>,
}

/// What the thread looks at.
#[derive(Debug)]
pub(crate) struct Seen {
    /// The runtime's last mark.
    pub(crate) marked: Instant,
    next: u64,
    turns: BTreeMap<u64, Runs>,
}

impl Seen {
    /// A runtime that marked itself at `marked`, with no turn.
    pub(crate) fn new(marked: Instant) -> Seen {
        Seen {
            marked,
            next: 0,
            turns: BTreeMap::new(),
        }
    }

    /// Begins a turn at `now`, and gives its number.
    pub(crate) fn begins(&mut self, thing: String, kind: &'static str, now: Instant) -> u64 {
        self.next += 1;
        let runs = Runs {
            thing,
            kind,
            start: now,
            waits: None,
        };
        self.turns.insert(self.next, runs);
        self.next
    }

    /// The turn waits for a thread from `now`.
    pub(crate) fn waits(&mut self, turn: u64, now: Instant) {
        if let Some(runs) = self.turns.get_mut(&turn) {
            runs.waits = Some(now);
        }
    }

    /// The turn has its thread at `now`.
    pub(crate) fn goes_on(&mut self, turn: u64, now: Instant) {
        if let Some(runs) = self.turns.get_mut(&turn) {
            if let Some(waits) = runs.waits.take() {
                runs.start += now.saturating_duration_since(waits);
            }
        }
    }

    /// A step of the turn that has a bound of its own ended at `now`, or gave
    /// way to the next one.
    pub(crate) fn steps(&mut self, turn: u64, now: Instant) {
        if let Some(runs) = self.turns.get_mut(&turn) {
            runs.start = now;
        }
    }

    /// The turn ended.
    pub(crate) fn ends(&mut self, turn: u64) {
        self.turns.remove(&turn);
    }
}

/// The thread's looks, and the rule that says what stood still.
#[derive(Debug)]
pub(crate) struct Looks {
    limit: Duration,
    /// The time of the last look.
    last: Instant,
    /// Where the count began: the first look, or the last one that came late.
    since: Instant,
}

impl Looks {
    pub(crate) fn new(limit: Duration, now: Instant) -> Looks {
        Looks {
            limit,
            last: now,
            since: now,
        }
    }

    /// The time from one look to the next.
    pub(crate) fn every(&self) -> Duration {
        self.limit / LOOKS
    }

    /// Looks at `seen` at `now`, and says what stood still for the limit. A
    /// look that comes later than one more look would have says nothing, and
    /// the count starts again.
    pub(crate) fn look(&mut self, now: Instant, seen: &Seen) -> Option<Still> {
        let late = now.saturating_duration_since(self.last) > self.every() * 2;
        self.last = now;
        if late {
            self.since = now;
            return None;
        }
        let (limit, since) = (self.limit, self.since);
        let still =
            |from: Instant, to: Instant| to.saturating_duration_since(from.max(since)) >= limit;
        if still(seen.marked, now) {
            return Some(Still::Runtime(limit));
        }
        let mut turns = seen.turns.values();
        let turn = turns.find(|turn| still(turn.start, turn.waits.unwrap_or(now)))?;
        Some(Still::Turn {
            thing: turn.thing.clone(),
            kind: turn.kind,
            limit,
        })
    }
}

/// A runtime and the turns that run on it.
#[derive(Debug)]
pub(crate) struct Watched {
    seen: Mutex<Seen>,
    /// Whether the runtime has ended, so that it marks itself no more.
    over: AtomicBool,
}

impl Watched {
    fn new() -> Arc<Watched> {
        Arc::new(Watched {
            seen: Mutex::new(Seen::new(Instant::now())),
            over: AtomicBool::new(false),
        })
    }

    /// What is seen now. No caller holds it while it calls anything.
    pub(crate) fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ends the watch, as the runtime ends.
    pub(crate) fn ends(&self) {
        self.over.store(true, Ordering::Relaxed);
    }

    /// Begins a turn of `thing`, which runs until the answer drops.
    pub(crate) fn turn(self: &Arc<Self>, thing: String, kind: &'static str) -> Arc<Turn> {
        let number = self.seen().begins(thing, kind, Instant::now());
        Arc::new(Turn {
            watched: self.clone(),
            number,
        })
    }
}

/// A turn that runs, until its drop.
#[derive(Debug)]
pub(crate) struct Turn {
    watched: Arc<Watched>,
    number: u64,
}

impl Turn {
    /// The turn waits for a thread of the blocking pool.
    pub(crate) fn waits(&self) {
        self.watched.seen().waits(self.number, Instant::now());
    }

    /// A step of the turn that has a bound of its own ended.
    pub(crate) fn steps(&self) {
        self.watched.seen().steps(self.number, Instant::now());
    }

    /// The turn has its thread.
    pub(crate) fn goes_on(&self) {
        self.watched.seen().goes_on(self.number, Instant::now());
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.watched.seen().ends(self.number);
    }
}

/// Each runtime of this process that is watched.
static WATCHED: Mutex<Vec<(Id, Weak<Watched>)>> = Mutex::new(Vec::new());

fn watched() -> MutexGuard<'static, Vec<(Id, Weak<Watched>)>> {
    WATCHED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn find(list: &[(Id, Weak<Watched>)], id: Id) -> Option<Arc<Watched>> {
    let (_, found) = list.iter().find(|(of, _)| *of == id)?;
    found.upgrade()
}

/// What the queues that open on the current runtime tell of their turns:
/// its watch, or one that no thread looks at where it has none, as in a
/// test on a paused clock.
pub(crate) fn of_current() -> Arc<Watched> {
    find(&watched(), Handle::current().id()).unwrap_or_else(Watched::new)
}

/// Watches the current runtime of a resident that built its own, where its
/// run goes on. A runtime of one thread marks itself only while its caller
/// drives it, so it is not watched. A computer that can start no thread
/// for the watch starts none for the store either, whose opening says so.
pub(crate) fn watch_current() {
    let handle = Handle::current();
    if handle.runtime_flavor() == RuntimeFlavor::MultiThread && crate::run::goes_on() {
        let _ = watch(&handle);
    }
}

/// Watches the runtime of `handle` from now to its end, once however often
/// it is asked.
pub(crate) fn watch(handle: &Handle) -> io::Result<Arc<Watched>> {
    let mut list = watched();
    if let Some(found) = find(&list, handle.id()) {
        return Ok(found);
    }
    let new = Watched::new();
    let looks = Looks::new(limit(), Instant::now());
    let every = looks.every();
    let looked = Arc::downgrade(&new);
    std::thread::Builder::new()
        .name("weir-hang".to_string())
        .spawn(move || thread(&looked, looks))?;
    let marks = Marks(new.clone());
    handle.spawn(async move {
        loop {
            marks.0.seen().marked = Instant::now();
            tokio::time::sleep(every).await;
        }
    });
    list.retain(|(_, watched)| watched.strong_count() > 0);
    list.push((handle.id(), Arc::downgrade(&new)));
    Ok(new)
}

/// What the runtime's task marks, whose drop with the runtime ends the
/// watch.
struct Marks(Arc<Watched>);

impl Drop for Marks {
    fn drop(&mut self) {
        self.0.ends();
    }
}

/// Looks until the runtime has ended, or ends the process.
fn thread(watched: &Weak<Watched>, mut looks: Looks) {
    loop {
        std::thread::sleep(looks.every());
        let Some(watched) = watched.upgrade() else {
            return;
        };
        let still = looks.look(Instant::now(), &watched.seen());
        if watched.over.load(Ordering::Relaxed) {
            return;
        }
        if let Some(still) = still {
            end(still);
        }
    }
}

/// Writes the line that names `still`, and ends the process. The line is
/// written on a thread of its own, since the log can stand still too.
fn end(still: Still) -> ! {
    let (said, says) = mpsc::channel::<()>();
    let line = std::thread::Builder::new().spawn(move || {
        crate::run::end_at_once(still.to_string());
        drop(said);
    });
    if line.is_ok() {
        // Ends as the line is written, or its thread panicked.
        let _ = says.recv_timeout(SAYS_WITHIN);
    }
    // SAFETY: _exit takes no pointer and never returns. exit would run the
    // process's exit handlers, which can wait for what stands still.
    unsafe { nix::libc::_exit(1) }
}
