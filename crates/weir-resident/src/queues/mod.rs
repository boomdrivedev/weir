//! The queue of each thing that a tool decides on, such as a place or a
//! branch, and the acts, the calls to the outside, that run beside it
//! (weir-resident-gives-each-tool-its-queues-and-runs-its-acts).
//!
//! A tool gives one function that decides ([`Decide`]), what reads a
//! thing's state from its store and writes its events ([`Records`]), and
//! what runs its acts ([`Acts`]). [`Queues`] then takes each request and
//! each piece of news.
//!
//! - **A turn.** Each thing has one queue, which takes one message at a
//!   time: it reads the thing's state from the store's tables, asks the
//!   function, writes the events that it answers, as one commit, and starts
//!   what follows
//!   (the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it).
//!   The function and the reads run on the blocking pool
//!   (a-residents-core-stays-synchronous-behind-a-tokio-edge). weir writes
//!   no event of its own and keeps no copy of a state.
//! - **The check** of a decision is of the whole of it: each event for the
//!   host's own store and each for the thing's passes before either store
//!   takes one ([`check`](crate::check)). A refusal is the request's answer,
//!   and an act's end that is refused is tried again. An event that is of no
//!   thing goes through [`OpenStore::commit`] instead, with the same check.
//! - **A request** has the id of its cause, which each event of its decision
//!   holds ([`Records::cause`]). One that comes again gets the events that
//!   the store holds under the id ([`Records::answered`]), and nothing is
//!   decided, written or run twice, also after a restart. So a decision of a
//!   request that starts anything writes an event of the thing with it. One
//!   that writes to the host's own store alone starts nothing, and a repeat
//!   of it is decided again, on a state that holds the first write where
//!   the tool reads that store too ([`Records::state`]).
//! - **An act** runs in a task of its own, once the event that begins it is
//!   written, to its timeout, and its end comes back to the queue as a
//!   message (a-call-that-can-wait-never-holds-a-queue). An end whose turn
//!   fails is tried again until it is recorded.
//! - **An act with no recorded end** goes to the function at the opening,
//!   which can ask for a retry. weir then checks first whether the act
//!   happened
//!   (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
//! - **News** wakes a queue and holds no fact
//!   (news-from-outside-wakes-a-tool-and-decides-nothing).
//! - **What the cloud ordered.** The function's state is told which events of
//!   its thing still wait for their place ([`Decide::still_wait`]). Once some
//!   of this host's have it, the thing gets [`Message::EventsConfirmed`].
//! - **A thing whose events do not read** waits alone, with its later events
//!   behind the one that failed, and [`Queues::waiting`] names it. The log
//!   goes on for every other thing.
//! - **When an event stands** is the tool's word for each thing
//!   ([`Confirm`]): at its commit, or once the cloud has ordered it. weir
//!   answers and acts only on what stands, and decides a message again
//!   where another writer's event came first. A refusal waits so too, the
//!   function's and weir's own of an act that is begun already.
//!   [`Queues::feed`] gives the tool each event that stood, its own and
//!   other writers'.
//! - **Tasks.** Each queue with a message and each act is a task of the
//!   tool's [`Tasks`], and ends at their stop
//!   (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
//!
//! A tool opens one [`Queues`] for each store whose things it decides on,
//! so a refusal or a slow call in one holds no other
//! (each-repositorys-queues-move-apart).
//!
//! A small tool's records, acts and opening, for a [`Decide`] whose thing
//! is a door:
//!
//! ```ignore
//! /// It reads the store's events by the checkers that the store holds.
//! struct DoorRecords {
//!     checkers: HeldCheckers,
//! }
//!
//! impl Records<Doors> for DoorRecords {
//!     fn things(&self, tables: &Tables) -> Result<Vec<String>, String> {
//!         let rows = tables.rows(r#"select "id" from "doors""#, &[])?;
//!         Ok(rows.iter().map(|row| text(row, "id")).collect())
//!     }
//!     fn state(&self, tables: &Tables, door: &String) -> Result<Door, String> {
//!         door_of(tables.rows(DOOR, &[SqlValue::Text(door.clone())])?)
//!     }
//!     fn event(&self, event: &Event) -> Result<EventInput, String> {
//!         event.input_by(&self.checkers).map_err(|refused| refused.to_string())
//!     }
//!     fn stored(&self, event: &Logged) -> Option<(String, Event)> {
//!         let event = Event::read_by(&event.name, event.args.clone(), &self.checkers).ok()?;
//!         Some((event.door().to_string(), event))
//!     }
//!     fn confirm(&self, _: &String) -> Confirm {
//!         Confirm::OnSync
//!     }
//!     fn applied(&self, tables: &Tables, _: &String, events: &[Event]) -> Result<bool, String> {
//!         // The tables keep the id of each event that they applied.
//!         events.iter().try_fold(true, |all, event| {
//!             let id = SqlValue::Text(event.id().to_string());
//!             Ok(all && !tables.rows(APPLIED, &[id])?.is_empty())
//!         })
//!     }
//!     fn cause(&self, event: &Event) -> Option<String> {
//!         event.request().map(str::to_string)
//!     }
//!     fn answered(
//!         &self,
//!         tables: &Tables,
//!         _: Option<&Tables>,
//!         door: &String,
//!         id: &str,
//!     ) -> Result<Vec<Event>, String> {
//!         // The tables keep the request of each event that they applied.
//!         let binds = [SqlValue::Text(door.clone()), SqlValue::Text(id.to_string())];
//!         events_of(tables.rows(OF_REQUEST, &binds)?)
//!     }
//! }
//!
//! impl Acts<Doors> for Hinges {
//!     async fn run(&self, door: &String, act: &Act<()>, running: Running) -> Opened {
//!         let hinges = self.clone();
//!         let door = door.clone();
//!         running.tasks().core(move |halt| hinges.open(&door, halt)).await
//!     }
//!     async fn check(&self, door: &String, act: &Act<()>, _: Running) -> Checked<Opened> {
//!         match self.is_open(door).await {
//!             Ok(true) => Checked::Happened(Ok(())),
//!             Ok(false) => Checked::NotDone,
//!             Err(why) => Checked::Unknown(why),
//!         }
//!     }
//! }
//!
//! let records = DoorRecords { checkers: store.checkers().clone() };
//! let stores = Stores { store: Arc::new(store), host: None };
//! let queues = Queues::open(stores, Doors, records, hinges, vec![], &tasks).await?;
//! let written = queues.request("front".into(), press, Request::Open).await?;
//! ```

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use livestore::Store;
use livestore_schema::{EventInput, SqlValue};
use livestore_sqlite::Row;
use tokio::sync::mpsc;

use crate::children::Halt;
use crate::store::{Logged, OpenStore};
use crate::tasks::Tasks;
use crate::wait::ReadQuery;

mod act;
mod confirm;
mod engine;
mod follow;
mod limit;
mod probe;
mod waiting;

pub use limit::{Limit, Permit};
#[cfg(feature = "kit")]
pub use probe::StopPoint;
pub use waiting::{Waiting, Why};
pub use weir_decide::{Act, Decide, Decision, End, Message, Step};

use engine::Engine;

/// The tables of an open store, to read alone.
pub struct Tables(Store);

impl Tables {
    /// The rows that the SQL query `sql` reads with `binds`, or why it does
    /// not read.
    pub fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, String> {
        self.0
            .query_raw(sql, binds)
            .map_err(|error| error.to_string())
    }

    /// The result of `query`, a LiveStore query of the tool's.
    pub fn read<Q: ReadQuery>(&self, query: &Q) -> Q::Result {
        self.0.query(query)
    }
}

impl OpenStore {
    /// The store's tables, or none once its shut has begun. What a tool
    /// keeps of them past the shut keeps the store's databases open.
    pub fn tables(&self) -> Option<Tables> {
        self.store().map(Tables)
    }
}

/// When the events of a thing stand, so that weir answers and acts on them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirm {
    /// Once they are written on the host, for a thing that this host alone
    /// serves. No answer and no act waits for the network. Another writer's
    /// event that the cloud later orders first changes the state that the
    /// next message is decided on, and undoes nothing.
    OnCommit,
    /// Once the cloud has ordered them and the tables applied them, for a
    /// thing that another host can decide on too. Where another writer's
    /// event came first, so that the tables passed over them, the message is
    /// decided again. On a store with no backend this is at the commit.
    OnSync,
}

/// What reads a tool's things from its store and turns its events into the
/// store's. Each call runs on the blocking pool, and one that panics or
/// fails fails its turn alone, with its words.
pub trait Records<D: Decide>: Send + Sync + 'static {
    /// Each thing that the store holds, which gets news at the opening.
    fn things(&self, tables: &Tables) -> Result<Vec<D::Thing>, String>;

    /// The state of `thing`, as the thing's events give it. A thing with no
    /// event has a state too.
    ///
    /// `tables` are those of the thing's own store alone. A tool that writes
    /// to the host's own store with [`Decision::write_on_host`] reads that
    /// store here itself, since only then does the state hold what an earlier
    /// decision wrote there, and a repeat change nothing. Of that store it
    /// reads only what decisions on `thing` wrote: a request waits until the
    /// store's leader holds those events, and not those of other things, so a
    /// stop could still lose another thing's fact that the state held. Once
    /// LiveStore has shut that store by itself, no such state reads until the
    /// resident starts again, and each request gets the store's words.
    fn state(&self, tables: &Tables, thing: &D::Thing) -> Result<D::State, String>;

    /// The store's input of `event`.
    fn event(&self, event: &D::Event) -> Result<EventInput, String>;

    /// The thing that `event` of the store's log is of, and the tool's own
    /// event of it, or none for an event of no thing. weir asks it of this
    /// host's events and of other writers'.
    fn stored(&self, event: &Logged) -> Option<(D::Thing, D::Event)>;

    /// When the events of `thing` stand. The answer for one thing never
    /// changes. One store can hold things of both sorts.
    fn confirm(&self, thing: &D::Thing) -> Confirm;

    /// Whether the tables applied every one of `events`, which are of
    /// `thing`, and passed over none. An event that they applied stays
    /// applied whatever came after it, so the tool keeps what tells it, such
    /// as each event's id or the number of its write.
    ///
    /// For a thing whose events stand on sync, each event names the write
    /// that it was decided on, by that write's id, and the tables pass over
    /// one whose write is not the thing's last. A count alone can match
    /// another writer's event.
    fn applied(
        &self,
        tables: &Tables,
        thing: &D::Thing,
        events: &[D::Event],
    ) -> Result<bool, String>;

    /// The id of the request that `event` is of, as the event holds it, or
    /// none for an event of no request. weir asks it of each event of a
    /// request's decision before it writes any.
    fn cause(&self, event: &D::Event) -> Option<String>;

    /// The events of `thing` that the tables applied under the request `id`,
    /// those of the host's own store first, each store's in the order of
    /// their write, or none where the thing's own store applied none. `host`
    /// is the tables of the host's own store, where the queues have one.
    ///
    /// The host's store can hold events of a request whose events the
    /// thing's store then did not take, and the request is then decided
    /// again. So the tool keeps there, for each id, the events of its last
    /// write alone.
    fn answered(
        &self,
        tables: &Tables,
        host: Option<&Tables>,
        thing: &D::Thing,
        id: &str,
    ) -> Result<Vec<D::Event>, String>;
}

/// What runs a tool's acts, and looks whether an earlier one happened.
pub trait Acts<D: Decide>: Send + Sync + 'static {
    /// Runs `act` of `thing` to its outcome, a failure among it. At the
    /// act's timeout and at a stop, the halt of `running` is set, and the
    /// run has 7 seconds to return in.
    fn run(
        &self,
        thing: &D::Thing,
        act: &Act<D::Job>,
        running: Running,
    ) -> impl Future<Output = D::Outcome> + Send;

    /// Looks, at what `act` changes, whether an earlier run of it happened
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated). It
    /// has the act's timeout and changes nothing. It holds no permit, since
    /// the agent that it looks for can hold the limit's last one. An act
    /// whose repeat changes nothing answers [`Checked::NotDone`].
    fn check(
        &self,
        thing: &D::Thing,
        act: &Act<D::Job>,
        running: Running,
    ) -> impl Future<Output = Checked<D::Outcome>> + Send;
}

/// What a check found of an earlier run of an act.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Checked<O> {
    /// The act happened, with this outcome, so it is not run again.
    Happened(O),
    /// The act did not happen, so it is run.
    NotDone,
    /// The check cannot tell, for this reason, so the act is not run and its
    /// end is [`End::Unknown`].
    Unknown(String),
}

/// What a run or a check of an act is given.
#[derive(Debug)]
pub struct Running {
    tasks: Tasks,
    halt: Halt,
    permit: Option<Permit>,
}

impl Running {
    /// Tasks of the act's own, whose stop token is cancelled as its halt is
    /// set, and through which the act makes its core calls, each with a halt
    /// that is set then too.
    pub fn tasks(&self) -> &Tasks {
        &self.tasks
    }

    /// The act's halt, set at its timeout and at a stop, for its calls that
    /// take one.
    pub fn halt(&self) -> &Halt {
        &self.halt
    }

    /// The act's permit, where the act names a limit, for a run that leaves
    /// something alive that counts against it, such as an agent. The run
    /// keeps the permit with it, and its drop gives it back. A permit that
    /// no run takes comes back at the act's end.
    pub fn keep_permit(&mut self) -> Option<Permit> {
        self.permit.take()
    }
}

/// The store of a tool's things and, where the tool has one, its host's own
/// store, whose events are written first.
#[derive(Clone, Debug)]
pub struct Stores {
    /// The store that holds the things and their events.
    pub store: Arc<OpenStore>,
    /// The host's own store, for what [`Decision::write_on_host`] writes.
    pub host: Option<Arc<OpenStore>>,
}

/// Why a request got no events.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unanswered<R> {
    /// The function refused it, for this reason.
    Refused(R),
    /// Its turn failed with these words, those of an event that does not pass
    /// the check of its store among them. None of its events is known to be
    /// written, but for those of the host's own store where the thing's own
    /// then did not take its own.
    Failed(String),
    /// The resident stops, or the store is shut. The request may have been
    /// decided, and then the next start finds what it wrote.
    Stopped,
}

impl<R: fmt::Display> fmt::Display for Unanswered<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unanswered::Refused(why) => write!(f, "the request was refused: {why}"),
            Unanswered::Failed(words) => write!(f, "the request failed: {words}"),
            Unanswered::Stopped => f.write_str("the request got no answer, as the resident stops"),
        }
    }
}

impl<R: fmt::Display + fmt::Debug> std::error::Error for Unanswered<R> {}

/// The answer of a request: the events that its decision wrote, those of the
/// host's own store first, each store's in order, which stand.
pub type Answer<D> = Result<Vec<<D as Decide>::Event>, Unanswered<<D as Decide>::Refusal>>;

/// The queues of a tool's things. Its clones are one set of queues. They
/// run until the tasks that they were opened with stop, also where each
/// clone has dropped.
pub struct Queues<D: Decide>(Arc<Engine<D>>);

impl<D: Decide> Clone for Queues<D> {
    fn clone(&self) -> Queues<D> {
        Queues(self.0.clone())
    }
}

impl<D: Decide> fmt::Debug for Queues<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Queues").finish_non_exhaustive()
    }
}

impl<D: Decide> Queues<D> {
    /// Opens the queues of the things of `stores`, which `decide` decides
    /// on, with the limits that its acts name. Each task of them runs on
    /// `tasks`, whose stop ends them.
    ///
    /// Each thing of the store first gets its acts with no recorded end
    /// ([`Message::Unfinished`]), and then news, which stands for all the
    /// news that came while the tool was down. Fails with the words of why
    /// the store's things do not read.
    pub async fn open(
        stores: Stores,
        decide: D,
        records: impl Records<D>,
        acts: impl Acts<D>,
        limits: Vec<Limit>,
        tasks: &Tasks,
    ) -> Result<Queues<D>, String> {
        Engine::open(
            stores,
            decide,
            Arc::new(records),
            Arc::new(acts),
            limits,
            tasks,
        )
        .await
        .map(Queues)
    }

    /// Queues `request` of `thing` at this call, and gives its answer: the
    /// events that it wrote, once they stand, or why there are none. A
    /// caller that drops the answer has asked all the same.
    ///
    /// `id` stands for the cause of the request, such as one press of a
    /// button or one call of a command, and is the same however often the
    /// caller asks. A request whose id has events of the thing already is
    /// answered with those, and nothing is decided, written or run again,
    /// also after a restart. One that was refused, failed, wrote nothing or
    /// wrote to the host's own store alone is decided anew. weir makes no id,
    /// since only the caller knows that two asks are one.
    pub fn request(
        &self,
        thing: D::Thing,
        id: impl Into<String>,
        request: D::Request,
    ) -> impl Future<Output = Answer<D>> + Send + 'static {
        let answer = self.0.request(thing, id.into(), request);
        // A queue that stops drops each request that it holds.
        async move { answer.await.unwrap_or(Err(Unanswered::Stopped)) }
    }

    /// Queues news of `thing`: something outside may have changed. News that
    /// waits takes in later news.
    pub fn news(&self, thing: D::Thing) {
        self.0.news(thing);
    }

    /// Hands the function each act of `thing` that the store holds as begun
    /// with no recorded end and that does not run here, for a host that takes
    /// the thing over.
    pub fn recover(&self, thing: D::Thing) {
        self.0.recover(thing);
    }

    /// Each event that stands from this call on, the host's own and other
    /// writers', in the order that they stand within each thing and store, but
    /// for an event that named no thing at first, each once and once the tables
    /// hold it. An event of one store and one of the other come in any order,
    /// and where an event of a thing does not read, that thing's come later
    /// than those of others. It gives no event that can still fall. Of the
    /// host's own store it gives the events of each request that wrote there
    /// alone. A tool that takes the feed first and then reads the tables misses
    /// none of these.
    pub fn feed(&self) -> Feed<D> {
        Feed(self.0.feed())
    }

    /// Each act and each message that waits outside its turn, and why.
    pub fn waiting(&self) -> Vec<Waiting<D::Thing>> {
        self.0.waits.now()
    }
}

/// What the kit has of the queues.
#[cfg(feature = "kit")]
impl<D: Decide> Queues<D> {
    /// Returns once no message and no act is left.
    pub(crate) async fn idle(&self) {
        self.0.busy.none().await;
    }

    /// Has the queues killed at `point`.
    pub(crate) fn arm(&self, point: StopPoint) {
        self.0.probe.arm(point);
    }

    /// What the queues' turns tell of themselves.
    #[cfg(test)]
    pub(crate) fn watched(&self) -> Arc<crate::hang::Watched> {
        self.0.watched.clone()
    }

    /// Kills the queues now.
    pub(crate) fn kill(&self) {
        self.0.probe.kill();
    }

    /// Returns once the queues are killed.
    pub(crate) async fn killed(&self) {
        self.0.probe.killed().cancelled().await;
    }
}

/// An event that stood, and its thing.
pub struct Stood<D: Decide> {
    /// The thing.
    pub thing: D::Thing,
    /// The event.
    pub event: D::Event,
}

/// The events that stand, for a tool to tell its own readers.
pub struct Feed<D: Decide>(mpsc::UnboundedReceiver<Stood<D>>);

impl<D: Decide> Feed<D> {
    /// The next event that stands, or none once the queues have stopped.
    pub async fn next(&mut self) -> Option<Stood<D>> {
        self.0.recv().await
    }
}

/// A future of an act, as [`AnyActs`] gives it.
type Boxed<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The acts of a tool, whatever their type.
trait AnyActs<D: Decide>: Send + Sync {
    fn run<'a>(
        &'a self,
        thing: &'a D::Thing,
        act: &'a Act<D::Job>,
        running: Running,
    ) -> Boxed<'a, D::Outcome>;

    fn check<'a>(
        &'a self,
        thing: &'a D::Thing,
        act: &'a Act<D::Job>,
        running: Running,
    ) -> Boxed<'a, Checked<D::Outcome>>;
}

impl<D: Decide, A: Acts<D>> AnyActs<D> for A {
    fn run<'a>(
        &'a self,
        thing: &'a D::Thing,
        act: &'a Act<D::Job>,
        running: Running,
    ) -> Boxed<'a, D::Outcome> {
        Box::pin(Acts::run(self, thing, act, running))
    }

    fn check<'a>(
        &'a self,
        thing: &'a D::Thing,
        act: &'a Act<D::Job>,
        running: Running,
    ) -> Boxed<'a, Checked<D::Outcome>> {
        Box::pin(Acts::check(self, thing, act, running))
    }
}
