//! What waits in a tool's queues outside a turn, and why, for the tool to
//! show.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// One act or message that waits outside its turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting<T> {
    /// Its thing, or none for the read of the store's log, which is of every
    /// thing, and for an event of the log on which the tool's words panic, so
    /// that nobody knows its thing. Its reason then gives the event's number.
    pub thing: Option<T>,
    /// The act that waits, or whose end does, or none for another message.
    pub act: Option<String>,
    /// What it waits for.
    pub why: Why,
}

/// What an act or a message waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// A permit of the limit with this name.
    Limit(String),
    /// The place in the cloud's order of the events that it rests on.
    Order,
    /// The end of what still runs of an earlier run of the act.
    EarlierRun,
    /// The next try of what failed with these words.
    Failed(String),
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Why::Limit(name) => write!(f, "it waits for a permit of the limit `{name}`"),
            Why::Order => f.write_str("it waits until the cloud has ordered its events"),
            Why::EarlierRun => f.write_str("it waits until its earlier run has ended"),
            Why::Failed(words) => write!(f, "it is tried again, as it failed: {words}"),
        }
    }
}

/// Everything that waits, in the order that it began to.
pub(super) struct Waits<T>(Arc<Mutex<Listed<T>>>);

struct Listed<T> {
    next: u64,
    waits: BTreeMap<u64, Waiting<T>>,
}

impl<T> Default for Waits<T> {
    fn default() -> Waits<T> {
        Waits(Arc::new(Mutex::new(Listed {
            next: 0,
            waits: BTreeMap::new(),
        })))
    }
}

/// The list, though a thread panicked holding it.
fn list<T>(listed: &Mutex<Listed<T>>) -> MutexGuard<'_, Listed<T>> {
    listed.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<T: Clone> Waits<T> {
    /// Lists a wait until the answer drops.
    pub(super) fn add(&self, thing: Option<&T>, act: Option<&str>, why: Why) -> Waited<T> {
        let mut listed = list(&self.0);
        let at = listed.next;
        listed.next += 1;
        listed.waits.insert(
            at,
            Waiting {
                thing: thing.cloned(),
                act: act.map(str::to_string),
                why,
            },
        );
        Waited {
            at,
            listed: self.0.clone(),
        }
    }

    /// Each wait now.
    pub(super) fn now(&self) -> Vec<Waiting<T>> {
        list(&self.0).waits.values().cloned().collect()
    }
}

/// A wait's place on the list, which its drop ends.
pub(super) struct Waited<T> {
    at: u64,
    listed: Arc<Mutex<Listed<T>>>,
}

impl<T> Waited<T> {
    /// Says that it now waits for `why`.
    pub(super) fn now_for(&self, why: Why) {
        if let Some(waiting) = list(&self.listed).waits.get_mut(&self.at) {
            waiting.why = why;
        }
    }
}

impl<T> Drop for Waited<T> {
    fn drop(&mut self) {
        list(&self.listed).waits.remove(&self.at);
    }
}
