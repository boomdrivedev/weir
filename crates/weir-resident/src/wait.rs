//! A tool's wait on a fact about one thing in its open store, such as a
//! place or a branch: it follows the thing's rows through LiveStore's
//! subscription and tokio's `watch`, wakes on a commit that changes them
//! and once a minute where none does, and never wakes on a read
//! (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute,
//! residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop,
//! tokio-streams-before-rxrust).

use std::fmt;
use std::time::Duration;

use livestore::live_queries::DbQueryDef;
use livestore::{Queryable, SubscribeOptions, Subscription};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use crate::store::{parts, OpenStore, Parts};

/// How long a wait sleeps where no commit wakes it, before it wakes, so
/// that the tool reads the thing's rows again.
pub const BACKSTOP: Duration = Duration::from_secs(60);

/// Why a wait ended with no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// The stop token that the tool gave was cancelled.
    Stopped,
    /// The wait's store shut.
    Shut,
}

impl fmt::Display for Ended {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ended::Stopped => write!(f, "the wait stopped, as its tool asked"),
            Ended::Shut => write!(f, "the wait ended, as its store is shut"),
        }
    }
}

impl std::error::Error for Ended {}

/// What closes [`ReadQuery`] to a type of a tool's own.
mod closed {
    /// A query that weir knows to read alone.
    pub trait Closed {}
}

impl<T> closed::Closed for DbQueryDef<T> {}

/// A LiveStore query that a tool can hand weir: its query of the tables,
/// [`DbQueryDef`], and no other. LiveStore's own trait gives each query the
/// store, which can commit, so a query of a tool's own could write events that
/// no check saw
/// (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
pub trait ReadQuery: Queryable + closed::Closed {}

impl<T> ReadQuery for DbQueryDef<T> where DbQueryDef<T>: Queryable {}

/// A wait on one thing's rows: the tool's query of them, its last result,
/// and the subscription that keeps it, which ends when the wait drops.
pub struct Watch<Q: ReadQuery> {
    thing: Q,
    last: watch::Receiver<Q::Result>,
    parts: Parts,
    ending: CancellationToken,
    _subscription: Subscription,
}

impl<Q: ReadQuery> fmt::Debug for Watch<Q> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Watch").finish_non_exhaustive()
    }
}

/// Keeps `result` as the wait's last, and moves its watch where it
/// differs from the last.
fn keep<T: PartialEq>(last: &watch::Sender<T>, result: T) {
    last.send_if_modified(|kept| {
        if *kept == result {
            return false;
        }
        *kept = result;
        true
    });
}

impl OpenStore {
    /// A wait on the thing whose rows `thing` reads, a LiveStore query of
    /// the tool's. Each commit that changes the query's result moves the
    /// wait, whether the tool committed it or the store's sync brought it.
    /// Fails, saying the store is shut, once its end has begun.
    pub fn watch<Q>(&self, thing: Q) -> Result<Watch<Q>, Ended>
    where
        Q: ReadQuery + Send + 'static,
    {
        let held = self.parts();
        let store = parts(&held).as_ref().map(|(store, _)| store.clone());
        let Some(store) = store else {
            return Err(Ended::Shut);
        };
        let (kept, last) = watch::channel(store.query(&thing));
        let subscription = store.subscribe(
            &thing,
            move |result| keep(&kept, result),
            &SubscribeOptions::default(),
        );
        Ok(Watch {
            thing,
            last,
            parts: held,
            ending: self.ending(),
            _subscription: subscription,
        })
    }
}

impl<Q> Watch<Q>
where
    Q: ReadQuery,
{
    /// Marks the last result seen and gives it. A tool marks it seen before
    /// it reads what it needs, so that a commit during that read still
    /// wakes the next [`Watch::changed`].
    pub fn seen(&mut self) -> Q::Result {
        self.last.borrow_and_update().clone()
    }

    /// Returns at the first of three: a commit changed the thing's rows
    /// since the result was last seen, [`BACKSTOP`] passed, or `stop` was
    /// cancelled. Ends, saying why, at the stop or where the store shuts.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), Ended> {
        self.woken(stop).await.map(|_| ())
    }

    /// Runs `fact`, the tool's test of the thing's rows, at the start and at
    /// each wake, and returns its first answer: on the result that the
    /// commits kept, and at the minute on the rows read then. Ends, saying
    /// why, at the stop or where the store shuts.
    pub async fn until<A>(
        &mut self,
        stop: &CancellationToken,
        mut fact: impl FnMut(&Q::Result) -> Option<A>,
    ) -> Result<A, Ended> {
        let mut rows = self.seen();
        loop {
            if let Some(answer) = fact(&rows) {
                return Ok(answer);
            }
            rows = match self.woken(stop).await? {
                Woke::Moved => self.seen(),
                Woke::Minute => self.read()?,
            };
        }
    }

    /// What woke the wait, at the first of a move, the minute, the stop
    /// and the store's end.
    async fn woken(&mut self, stop: &CancellationToken) -> Result<Woke, Ended> {
        tokio::select! {
            biased;
            () = stop.cancelled() => Err(Ended::Stopped),
            () = self.ending.cancelled() => Err(Ended::Shut),
            moved = self.last.changed() => moved.map(|()| Woke::Moved).map_err(|_| Ended::Shut),
            () = tokio::time::sleep(BACKSTOP) => Ok(Woke::Minute),
        }
    }

    /// The thing's rows, read once at the minute and kept nowhere: only a
    /// commit's own result moves the watch, so that a read that crosses a
    /// commit on another thread never puts an older result after a newer
    /// one.
    fn read(&self) -> Result<Q::Result, Ended> {
        let store = parts(&self.parts).as_ref().map(|(store, _)| store.clone());
        let Some(store) = store else {
            return Err(Ended::Shut);
        };
        Ok(store.query(&self.thing))
    }
}

/// What woke a wait.
enum Woke {
    /// A commit moved the thing's rows.
    Moved,
    /// The minute passed.
    Minute,
}
