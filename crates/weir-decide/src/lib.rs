//! The types of a decision: what the one function that decides on a tool's
//! things takes, and what it answers
//! (the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it).
//!
//! A thing is what a tool keeps a state of, such as a place or a branch.
//! For each [`Message`] of a thing, the tool's [`Decide::decide`] takes the
//! thing's state and the message, and answers a [`Decision`]: the events
//! that change the state, and the acts to run, each a call to the outside
//! that can wait (a-call-that-can-wait-never-holds-a-queue). The function
//! makes no such call itself. What takes the messages, writes the events
//! and runs the acts is weir-resident
//! (weir-resident-gives-each-tool-its-queues-and-runs-its-acts).
//!
//! The crate has no dependency, so a tool's deciding crate takes no
//! runtime, network client, git binding or database binding with it, and a
//! test of a decision needs none
//! (decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database).
//!
//! A small tool that keeps doors, and opens one with a call to the outside:
//!
//! ```
//! use std::time::Duration;
//! use weir_decide::{Act, Decide, Decision, End, Message};
//!
//! struct Doors;
//!
//! /// What the events of a door give: the act that opens it, while that act
//! /// has no recorded end, and whether it is open.
//! struct Door {
//!     opening: Option<String>,
//!     open: bool,
//! }
//!
//! #[derive(Clone)]
//! enum Event {
//!     Opening { act: String },
//!     Opened { act: String },
//!     Stuck { act: String, why: String },
//! }
//!
//! /// The act that opens a door.
//! fn open(id: &str) -> Act<()> {
//!     Act::new(id, Duration::from_secs(30), ())
//! }
//!
//! impl Decide for Doors {
//!     type Thing = String;
//!     type State = Door;
//!     /// To open the door.
//!     type Request = ();
//!     type Refusal = String;
//!     type Event = Event;
//!     type Job = ();
//!     type Outcome = Result<(), String>;
//!
//!     fn decide(
//!         &self,
//!         thing: &String,
//!         door: &Door,
//!         message: &Message<Self>,
//!     ) -> Result<Decision<Self>, String> {
//!         let decision = Decision::new();
//!         Ok(match message {
//!             Message::Request { .. } if door.open => return Err(format!("{thing} is open")),
//!             // The act takes the request's id, so the event holds it.
//!             Message::Request { id, .. } => {
//!                 decision.begin(Event::Opening { act: id.clone() }, open(id))
//!             }
//!             Message::Unfinished(act) => decision.retry(act.clone()),
//!             Message::Ended { act, end } => {
//!                 let act = act.id().to_string();
//!                 decision.write(match end {
//!                     End::Done(Ok(())) => Event::Opened { act },
//!                     End::Done(Err(why)) | End::Panicked(why) | End::Unknown(why) => {
//!                         Event::Stuck { act, why: why.clone() }
//!                     }
//!                     End::TimedOut { after, .. } => Event::Stuck {
//!                         act,
//!                         why: format!("it took more than {after:?}"),
//!                     },
//!                 })
//!             }
//!             Message::Stored(_) | Message::News | Message::EventsConfirmed => decision,
//!         })
//!     }
//!
//!     fn unfinished(&self, door: &Door) -> Vec<Act<()>> {
//!         door.opening.iter().map(|id| open(id)).collect()
//!     }
//! }
//! ```
#![deny(missing_docs)]

use std::fmt::Display;
use std::hash::Hash;
use std::time::Duration;

#[cfg(test)]
mod tests;

/// The one function of a tool that decides each change of the state of its
/// things
/// (the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it).
pub trait Decide: Sized + Send + Sync + 'static {
    /// The name of a thing, such as a branch's.
    type Thing: Clone + Eq + Hash + Display + Send + Sync + 'static;
    /// What a thing's events give, which the function decides on.
    type State: Send + 'static;
    /// What a caller asks of a thing.
    type Request: Send + Sync + 'static;
    /// Why the function refuses a message.
    type Refusal: Display + Send + 'static;
    /// An event of a thing, which changes its state.
    type Event: Clone + Send + Sync + 'static;
    /// What an act is to do, in the tool's own words.
    type Job: Clone + Send + Sync + 'static;
    /// What an act came to, a failure that the tool foresees among it.
    type Outcome: Clone + Send + Sync + 'static;

    /// Decides `message` of `thing` on `state`. It makes no call that can
    /// wait and changes nothing: what is to happen is in its answer, and a
    /// refusal changes nothing.
    fn decide(
        &self,
        thing: &Self::Thing,
        state: &Self::State,
        message: &Message<Self>,
    ) -> Result<Decision<Self>, Self::Refusal>;

    /// Each act that `state` holds as begun with no recorded end. An act
    /// that this leaves out is lost where the tool stops while it runs
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    fn unfinished(&self, state: &Self::State) -> Vec<Act<Self::Job>>;

    /// Tells `state` which events of its thing still wait for their place in
    /// the cloud's order, in order, just before weir hands the state to
    /// [`Decide::decide`] or [`Decide::unfinished`]. Another writer's event can
    /// still come before each of them.
    ///
    /// Without this, a state says nothing of them. A tool whose function may
    /// act only on what the cloud ordered keeps them in the state here, and
    /// has the function hold off while one that matters waits. Once some of
    /// them have their place, the thing gets [`Message::EventsConfirmed`], with
    /// a state that is told of those no more. On a store with no backend none
    /// ever waits.
    ///
    /// It cannot name an event on which the tool's own reading panics and that
    /// was written before the queues opened, as nobody knows its thing.
    fn still_wait(&self, state: &mut Self::State, waiting: Vec<Self::Event>) {
        let _ = (state, waiting);
    }
}

/// One thing that a queue hands the function.
pub enum Message<D: Decide> {
    /// A caller asks for something.
    Request {
        /// What stands for the cause of the request, such as one press of a
        /// button, the same however often the caller asks. The function puts
        /// it into each event of its answer, by which a repeat is known.
        id: String,
        /// What it asks.
        request: D::Request,
    },
    /// An act ended, or the read of one.
    Ended {
        /// The act.
        act: Act<D::Job>,
        /// How it ended.
        end: End<D::Outcome>,
    },
    /// The state holds this act as begun with no recorded end, and it does
    /// not run. It can have happened, so the function asks for a
    /// [`Decision::retry`], which checks that first, or ends it with an
    /// event (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    Unfinished(Act<D::Job>),
    /// Another writer, such as another host, wrote this event, and the state
    /// holds what it changed.
    Stored(D::Event),
    /// Something outside may have changed. News holds no fact: where a
    /// decision needs one, the function asks for a [`Decision::read`]
    /// (news-from-outside-wakes-a-tool-and-decides-nothing).
    News,
    /// Events of the thing that this host wrote got their place in the cloud's
    /// order, one or more at once. The state holds what they changed and is
    /// told which still wait ([`Decide::still_wait`]), so this names none. A
    /// function that holds off for no event answers it with nothing. One that
    /// answers it with an event gets it again once that event has its place,
    /// so it writes only where something is left to do.
    EventsConfirmed,
}

/// How an act ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End<O> {
    /// The act answered, a failure that the tool foresees among it.
    Done(O),
    /// The act did not answer within its timeout.
    TimedOut {
        /// Its timeout.
        after: Duration,
        /// What it answered in the seconds that it had to return in, as an
        /// act can have happened as its timeout came.
        late: Option<O>,
        /// Whether a part of it still runs.
        still_running: bool,
    },
    /// The act panicked, with these words.
    Panicked(String),
    /// An earlier run of the act may have happened, and its check could not
    /// tell, for this reason. weir did not run it again.
    Unknown(String),
}

/// One call to the outside: its id, its timeout, the limit that it counts
/// against where it names one, and the tool's own data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act<J> {
    id: String,
    timeout: Duration,
    limit: Option<String>,
    job: J,
}

impl<J> Act<J> {
    /// The act `id`, which is to do `job` within `timeout`, counted from the
    /// start of its run. The id is the tool's own, one for each act of a
    /// thing, and the event that begins the act holds it. Work that must not
    /// be cut short names a long timeout.
    pub fn new(id: impl Into<String>, timeout: Duration, job: J) -> Act<J> {
        Act {
            id: id.into(),
            timeout,
            limit: None,
            job,
        }
    }

    /// The act, counted against the limit `limit`, for an act that uses
    /// something scarce. It runs once the limit has room.
    pub fn counted(mut self, limit: impl Into<String>) -> Act<J> {
        self.limit = Some(limit.into());
        self
    }

    /// The act's id.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// How long a run of it may take.
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// The name of the limit that it counts against, where it has one.
    pub fn limit(&self) -> Option<&str> {
        self.limit.as_deref()
    }

    /// What it is to do.
    pub fn job(&self) -> &J {
        &self.job
    }
}

/// What the function answers: the events to write and the acts to run, in
/// the order that it gave them. All its events are written, or none is, and
/// before any of its acts runs. A new one holds nothing, and changes
/// nothing.
pub struct Decision<D: Decide> {
    steps: Vec<Step<D>>,
}

/// One part of a [`Decision`].
pub enum Step<D: Decide> {
    /// Write the event.
    Write(D::Event),
    /// Write the event to the host's own store.
    WriteOnHost(D::Event),
    /// Write the event, which begins the act, and then run the act.
    Begin(D::Event, Act<D::Job>),
    /// Check whether the act happened, and run it only where it did not.
    Retry(Act<D::Job>),
    /// Run the act, which changes nothing.
    Read(Act<D::Job>),
}

impl<D: Decide> Default for Decision<D> {
    fn default() -> Decision<D> {
        Decision::new()
    }
}

impl<D: Decide> Decision<D> {
    /// A decision that writes nothing and runs nothing.
    pub fn new() -> Decision<D> {
        Decision { steps: Vec::new() }
    }

    /// The decision with `step` after its others.
    fn with(mut self, step: Step<D>) -> Decision<D> {
        self.steps.push(step);
        self
    }

    /// Writes `event` to the thing's store.
    pub fn write(self, event: D::Event) -> Decision<D> {
        self.with(Step::Write(event))
    }

    /// Writes `event` to the host's own store, before the events of the
    /// thing's store. A stop between the two leaves it alone there, and a
    /// second decision writes it again, so the tool keys it by what makes
    /// the second write change nothing.
    pub fn write_on_host(self, event: D::Event) -> Decision<D> {
        self.with(Step::WriteOnHost(event))
    }

    /// Writes `event`, which holds the id of `act` and says that it begins,
    /// and then runs `act`.
    pub fn begin(self, event: D::Event, act: Act<D::Job>) -> Decision<D> {
        self.with(Step::Begin(event, act))
    }

    /// Checks whether `act`, which is unfinished or timed out, happened, and
    /// runs it only where it did not
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    pub fn retry(self, act: Act<D::Job>) -> Decision<D> {
        self.with(Step::Retry(act))
    }

    /// Runs `act`, which changes nothing outside, with no event that begins
    /// it. Its end comes back as any act's does, and a restart hands it to
    /// nobody.
    pub fn read(self, act: Act<D::Job>) -> Decision<D> {
        self.with(Step::Read(act))
    }

    /// Its parts, in order.
    pub fn steps(&self) -> &[Step<D>] {
        &self.steps
    }

    /// Its parts, in order, each its caller's own.
    pub fn into_steps(self) -> Vec<Step<D>> {
        self.steps
    }

    /// Each event that it writes, to either store, in order.
    pub fn events(&self) -> impl Iterator<Item = &D::Event> {
        self.steps.iter().filter_map(|step| match step {
            Step::Write(event) | Step::WriteOnHost(event) | Step::Begin(event, _) => Some(event),
            Step::Retry(_) | Step::Read(_) => None,
        })
    }

    /// Each act that it asks for, in order.
    pub fn acts(&self) -> impl Iterator<Item = &Act<D::Job>> {
        self.steps.iter().filter_map(|step| match step {
            Step::Begin(_, act) | Step::Retry(act) | Step::Read(act) => Some(act),
            Step::Write(_) | Step::WriteOnHost(_) => None,
        })
    }
}
