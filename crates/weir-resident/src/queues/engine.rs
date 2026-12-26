//! The queues themselves: each thing's messages in their order, and each
//! turn, which reads the state, asks the function and writes its events.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use livestore_schema::EventInput;
use tokio::sync::{mpsc, oneshot, watch, Notify};
use tokio::time::Instant;

use super::confirm::{Rest, RestsOn, Turned};
use super::follow::Follower;
use super::probe::{Probe, StopPoint};
use super::waiting::{Waits, Why};
use super::{
    Act, Answer, AnyActs, Confirm, Decide, Decision, Limit, Message, Records, Step, Stood, Stores,
    Tables, Unanswered,
};
use crate::check::{CheckedEvents, Unfit};
use crate::hang::{self, Turn, Watched};
use crate::settled::{is, Ahead, Known};
use crate::store::{moved, CommitError, Logged, OpenStore};
use crate::tasks::{Panicked, Tasks};

/// How long after a failure its first new try comes. Each later one comes
/// after twice as long, at most [`AGAIN_AT_MOST`].
const AGAIN_AFTER: Duration = Duration::from_secs(1);

/// The longest wait between two tries of what fails.
const AGAIN_AT_MOST: Duration = Duration::from_secs(60);

/// The wait before the second look at the tables, where the first has to
/// look again.
const LOOKS_AGAIN_AFTER: Duration = Duration::from_millis(1);

/// The longest wait between two looks at a thing's state. The first is
/// [`LOOKS_AGAIN_AFTER`] and each later one twice as long, so that a leader whose
/// disk stalls has the state read seldom.
const LOOKS_AT_MOST: Duration = Duration::from_millis(100);

/// The most that a failed commit's answer waits for LiveStore to shut the
/// store of a leader that stopped, which takes it about a second.
const CLOSES_WITHIN: Duration = Duration::from_secs(5);

/// How long to wait before the try after `failures` failed ones.
pub(super) fn again_after(failures: u32) -> Duration {
    let doubled = 2u32.saturating_pow(failures.saturating_sub(1));
    AGAIN_AFTER.saturating_mul(doubled).min(AGAIN_AT_MOST)
}

/// The place of a message among its thing's: the order in which messages
/// came, and among the unfinished acts that one look found, theirs.
pub(super) type At = (u64, u32);

/// An act of a thing.
pub(super) type Key<D> = (<D as Decide>::Thing, String);

/// The queues of a tool's things.
pub(super) struct Engine<D: Decide> {
    pub(super) store: Arc<OpenStore>,
    host: Option<Arc<OpenStore>>,
    pub(super) decide: D,
    pub(super) records: Arc<dyn Records<D>>,
    pub(super) acts: Arc<dyn AnyActs<D>>,
    pub(super) limits: HashMap<String, Limit>,
    pub(super) tasks: Tasks,
    state: Mutex<State<D>>,
    pub(super) waits: Waits<D::Thing>,
    pub(super) busy: Busy,
    pub(super) probe: Probe,
    /// Where each turn tells that it runs.
    pub(super) watched: Arc<Watched>,
}

/// What runs now, and nothing that the store holds.
pub(super) struct State<D: Decide> {
    /// The place of the next message.
    next: u64,
    /// The inbox of each thing with a message, while its task runs.
    inboxes: HashMap<D::Thing, Inbox<D>>,
    /// The turns of each thing that wait until what they rest on stands, in
    /// their order, while the task that waits for them runs. A turn leaves the
    /// list only through [`State::takes_off`].
    unconfirmed: HashMap<D::Thing, VecDeque<Turned<D>>>,
    /// Each act that runs, waits to, or whose end is not recorded yet, and
    /// each read that runs.
    pub(super) acts: HashMap<Key<D>, Slot<D>>,
    /// What still runs of an act whose end has come.
    pub(super) left: HashMap<Key<D>, Vec<Tasks>>,
    /// The end of each read whose turn failed and is to be tried again,
    /// marked once a later end of the read is decided.
    late_reads: HashMap<Key<D>, Arc<AtomicBool>>,
    /// Each event that the queues wrote to the thing's own store and that waits
    /// for its place in the cloud's order, with its thing, in the order of
    /// their write. One of the host's own store is never here. It tells the thing of one on which the
    /// tool's words panic.
    written: VecDeque<(Known, D::Thing, D::Event)>,
    /// The tool's feeds, or none once the follower of the log has ended.
    feeds: Option<Vec<mpsc::UnboundedSender<Stood<D>>>>,
    /// The events that waited in the host's own store as the queues opened,
    /// and those that the queues wrote there since, in the order of their
    /// commits, until its leader holds them.
    noted: VecDeque<Noted<D>>,
    /// Whether a task waits until the leader holds each noted event.
    watched: bool,
}

/// An event of the host's own store, whose leader may lack it.
struct Noted<D: Decide> {
    /// Its thing, or none for one that waited as the queues opened, which can
    /// be of any thing.
    thing: Option<D::Thing>,
    /// The event as the store knows it.
    known: Known,
    /// What the feeds get once the leader holds it: the event, where a request
    /// wrote to this store alone.
    feeds: Option<D::Event>,
}

impl<D: Decide> State<D> {
    /// Gives an event that stood to each of the tool's feeds.
    fn gives(&mut self, thing: &D::Thing, event: &D::Event) {
        if let Some(feeds) = &mut self.feeds {
            feeds.retain(|feed| {
                feed.send(Stood {
                    thing: thing.clone(),
                    event: event.clone(),
                })
                .is_ok()
            });
        }
    }

    /// What each turn of `thing` rests on that came before `at` and waits for
    /// the order.
    fn unconfirmed_before(&self, thing: &D::Thing, at: At) -> Vec<RestsOn<D>> {
        let turns = self.unconfirmed.get(thing).into_iter().flatten();
        turns
            .filter(|turned| turned.queued.at < at)
            .filter_map(Turned::rests_on)
            .collect()
    }

    /// The thing of the event `known`, where the queues wrote it and it waits,
    /// and the tool's own event of it.
    pub(super) fn written(&self, known: &Known) -> Option<(D::Thing, D::Event)> {
        let mut written = self.written.iter();
        let (_, thing, event) = written.find(|(other, ..)| other == known)?;
        Some((thing.clone(), event.clone()))
    }

    /// Forgets the queues' own event `known`, which has its place or was not
    /// written.
    pub(super) fn waits_no_more(&mut self, known: &Known) {
        let place = self.written.iter().position(|(other, ..)| other == known);
        if let Some(place) = place {
            self.written.remove(place);
        }
    }

    /// Gives up the places of the acts that `decision` begins, as none of
    /// its events is known to stand.
    pub(super) fn release(&mut self, thing: &D::Thing, decision: &Decision<D>) {
        for step in decision.steps() {
            if let Step::Begin(_, act) = step {
                self.acts.remove(&(thing.clone(), act.id().to_string()));
            }
        }
    }

    /// Puts `turned` after the turns of `thing` that wait for the order, and
    /// says whether it is the first, so that no task waits for them yet.
    pub(super) fn puts_on(&mut self, thing: &D::Thing, turned: Turned<D>) -> bool {
        let first = !self.unconfirmed.contains_key(thing);
        self.unconfirmed
            .entry(thing.clone())
            .or_default()
            .push_back(turned);
        first
    }

    /// The first turn of `thing` that waits for the order.
    pub(super) fn first_on(&self, thing: &D::Thing) -> Option<&Turned<D>> {
        self.unconfirmed.get(thing)?.front()
    }

    /// Whether `turned` is of a message that only wakes and decided nothing,
    /// and an earlier such message of `thing` waits for each event that it
    /// rests on. That one is decided again where one of them falls, so it
    /// stands for this one too.
    pub(super) fn holds_wake(&self, thing: &D::Thing, turned: &Turned<D>) -> bool {
        let wake = turned.queued.wake();
        let nothing = (turned.answer.as_ref()).is_ok_and(|decision| decision.steps().is_empty());
        let takes_in = |earlier: &Turned<D>| {
            let mut rests = turned.rests.iter();
            earlier.queued.wake() == wake
                && earlier.last.is_none()
                && rests.all(|(known, _)| earlier.rests.iter().any(|(other, _)| other == known))
        };
        let mut turns = self.unconfirmed.get(thing).into_iter().flatten();
        wake.is_some() && nothing && turns.any(takes_in)
    }

    /// Takes the first `count` turns of `thing` off those that wait for the
    /// order, and wakes the thing's queue, which can sleep until one of them
    /// waits no more. Each way off the list, whether the turn stands, fell or
    /// is given up, and whatever its message is, goes through here.
    pub(super) fn takes_off(&mut self, thing: &D::Thing, count: usize) -> VecDeque<Turned<D>> {
        let Some(turns) = self.unconfirmed.get_mut(thing) else {
            return VecDeque::new();
        };
        let stay = turns.split_off(count.min(turns.len()));
        let off = std::mem::replace(turns, stay);
        if let Some(inbox) = self.inboxes.get(thing).filter(|_| !off.is_empty()) {
            inbox.moved.notify_one();
        }
        off
    }

    /// Takes every turn of `thing` off those that wait for the order, as the
    /// task that waits for them ends.
    pub(super) fn takes_all_off(&mut self, thing: &D::Thing) -> VecDeque<Turned<D>> {
        let off = self.takes_off(thing, usize::MAX);
        self.unconfirmed.remove(thing);
        off
    }
}

/// An act that is under way.
pub(super) enum Slot<D: Decide> {
    /// An act that changes something, until its end is recorded.
    Begun,
    /// A read, until its run ends, and the read that was asked for since.
    Read(Option<Act<D::Job>>),
}

struct Inbox<D: Decide> {
    sender: mpsc::UnboundedSender<Queued<D>>,
    /// Which messages that only wake wait in it, each once.
    wakes: Vec<Wake>,
    /// Wakes its task, where that waits for an overtaken message, as a
    /// message comes or a turn waits for the order no more.
    moved: Arc<Notify>,
}

/// A message that holds nothing, so that one that waits stands for each later
/// one of its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Wake {
    /// [`Message::News`].
    News,
    /// [`Message::EventsConfirmed`].
    Confirmed,
}

/// A message in its queue, or on its way back to it. Its drop leaves its
/// caller without an answer, which says that the queues stop.
pub(super) struct Queued<D: Decide> {
    pub(super) at: At,
    pub(super) what: What<D>,
    reply: Option<oneshot::Sender<Answer<D>>>,
    /// Whether it is the end of a read.
    of_read: bool,
    /// How many of its turns failed.
    failures: u32,
    /// The events of its last turn, whose commit may have been written.
    unheld: Option<Vec<D::Event>>,
    /// Whether a later end of the same read was decided.
    late: Option<Arc<AtomicBool>>,
    _busy: Token,
}

/// What a turn is of.
pub(super) enum What<D: Decide> {
    /// A message for the function.
    Message(Arc<Message<D>>),
    /// A look for the thing's acts with no recorded end, with the ids of those
    /// that it has handed over. Each of these answers for itself from then on.
    Recover(Vec<String>),
}

impl<D: Decide> Clone for What<D> {
    fn clone(&self) -> What<D> {
        match self {
            What::Message(message) => What::Message(message.clone()),
            What::Recover(handed) => What::Recover(handed.clone()),
        }
    }
}

impl<D: Decide> Queued<D> {
    /// What it is, where it only wakes its queue.
    fn wake(&self) -> Option<Wake> {
        match &self.what {
            What::Message(message) => match **message {
                Message::News => Some(Wake::News),
                Message::EventsConfirmed => Some(Wake::Confirmed),
                _ => None,
            },
            What::Recover(_) => None,
        }
    }

    /// The act whose end it is, or that is unfinished.
    pub(super) fn act(&self) -> Option<&Act<D::Job>> {
        match &self.what {
            What::Message(message) => match &**message {
                Message::Ended { act, .. } | Message::Unfinished(act) => Some(act),
                Message::Request { .. }
                | Message::Stored(_)
                | Message::News
                | Message::EventsConfirmed => None,
            },
            What::Recover(_) => None,
        }
    }

    /// Whether it is the end of an act that changes something.
    fn ends_an_act(&self) -> bool {
        !self.of_read && self.is_end()
    }

    /// Its kind, as the line of a turn that stood still names it.
    fn kind(&self) -> &'static str {
        match &self.what {
            What::Message(message) => match &**message {
                Message::Request { .. } => "a request",
                Message::Ended { .. } if self.of_read => "the end of a read",
                Message::Ended { .. } => "the end of an act",
                Message::Unfinished(_) => "an unfinished act",
                Message::Stored(_) => "a stored event",
                Message::News => "news",
                Message::EventsConfirmed => "its confirmed events",
            },
            What::Recover(_) => "the look for unfinished acts",
        }
    }

    fn is_end(&self) -> bool {
        matches!(&self.what, What::Message(message) if matches!(**message, Message::Ended { .. }))
    }

    /// The id of the request that it is.
    fn request(&self) -> Option<&str> {
        match &self.what {
            What::Message(message) => match &**message {
                Message::Request { id, .. } => Some(id),
                _ => None,
            },
            What::Recover(_) => None,
        }
    }

    /// Answers its caller, where it has one.
    pub(super) fn answer(&mut self, answer: Answer<D>) {
        if let Some(reply) = self.reply.take() {
            // A caller that left has asked all the same.
            let _ = reply.send(answer);
        }
    }
}

/// What a look does with a thing's state: with whether the tables applied each
/// group of events that it asked for, and with the events of the request that
/// it asked for.
type Reads<D, T> = dyn Fn(&Engine<D>, &<D as Decide>::State, &[bool], Vec<<D as Decide>::Event>) -> Result<T, String>
    + Send
    + Sync;

/// What a look asks whether it stands: events that the tables must have
/// applied, and events that must still wait, as nobody can tell of them.
type Asks<D> = (Vec<<D as Decide>::Event>, Vec<Known>);

/// What one look at a thing on the blocking pool gave.
pub(super) struct Looked<D: Decide, T> {
    pub(super) found: T,
    /// Whether the thing's events stand only on sync, on a store that syncs.
    pub(super) on_sync: bool,
    /// The thing's events that the state held and that waited for their
    /// place in the cloud's order, in order.
    pub(super) rests: Vec<Rest<D>>,
}

/// Why a look at a thing has to come again.
enum Again {
    /// The tables were torn.
    Torn,
    /// The leader of this store may lack an event that a request rests on.
    Unheld(Arc<OpenStore>),
}

/// Why a look at a thing gave nothing.
pub(super) enum Unread {
    /// The queues stop, and the tables and the leader did not hold the same
    /// events yet, which may never come.
    Stops,
    /// It failed with these words.
    Failed(String),
}

impl Unread {
    fn words(self) -> String {
        match self {
            Unread::Stops => "the resident stops".to_string(),
            Unread::Failed(words) => words,
        }
    }
}

impl From<String> for Unread {
    fn from(words: String) -> Unread {
        Unread::Failed(words)
    }
}

/// What a turn found on the state.
enum Found<D: Decide> {
    /// The order passed over an earlier turn of the thing, whose message is
    /// not back in the queue yet.
    Overtaken,
    /// The acts with no recorded end.
    Unfinished(Vec<Act<D::Job>>),
    /// There is nothing to decide: an unfinished act that has an end since,
    /// or an end that an earlier try has recorded.
    Nothing,
    /// The request came before, and these are the events that the tables
    /// applied for it.
    Answered(Vec<D::Event>),
    /// The function's answer, with each event as the store takes it, and the
    /// acts with no recorded end.
    Decided {
        answer: Result<Written<D>, D::Refusal>,
        unfinished: HashSet<String>,
    },
}

/// A decision with its events as the stores take them.
struct Written<D: Decide> {
    decision: Decision<D>,
    host: Vec<EventInput>,
    own: Vec<EventInput>,
}

/// A decision's events, each checked for its store, and none for a store
/// that gets none.
struct Checks<'a> {
    host: Option<CheckedEvents<'a, EventInput>>,
    own: Option<CheckedEvents<'a, EventInput>>,
}

/// Which store did not say that it holds a decision's events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unwritten {
    /// The host's own, so the thing's got none.
    Host,
    /// The thing's own, which holds none.
    Own,
    /// The thing's own, which may hold them all the same.
    Unheld,
}

/// The words of a commit to `store` that failed with `error`: why the store is
/// closed, where that is what stopped it.
async fn why_unwritten(store: &OpenStore, error: &CommitError) -> String {
    if matches!(error, CommitError::Stopped { .. }) {
        // The leader says so first, and LiveStore then shuts the store.
        let ending = store.ending();
        let _ = tokio::time::timeout(CLOSES_WITHIN, ending.cancelled()).await;
        if let Some(closed) = store.closed() {
            return closed.to_string();
        }
    }
    error.to_string()
}

/// `events` checked for `store`, or the words of the refusal, which names
/// `other`, the other store of the queues, where that one speaks the event
/// and `store` does not.
fn checked<'a>(
    store: &'a OpenStore,
    events: Vec<EventInput>,
    other: Option<&OpenStore>,
) -> Result<CheckedEvents<'a, EventInput>, String> {
    CheckedEvents::of(store, events).map_err(|mut misfit| {
        if let (Unfit::Unspoken, Some(other)) = (&misfit.why, other) {
            if other.speaks(&misfit.event) {
                misfit.why = Unfit::OtherStore {
                    store: other.id().to_string(),
                };
            }
        }
        store.unfit(misfit).to_string()
    })
}

/// The events of `decision`, those for the host's own store first, as they
/// were written.
fn written_by<D: Decide>(decision: &Decision<D>) -> Vec<D::Event> {
    let on_host = |step: &&Step<D>| matches!(step, Step::WriteOnHost(_));
    let (host, own): (Vec<_>, Vec<_>) = decision.steps().iter().partition(on_host);
    let steps = host.into_iter().chain(own);
    steps
        .filter_map(|step| match step {
            Step::Write(event) | Step::WriteOnHost(event) | Step::Begin(event, _) => {
                Some(event.clone())
            }
            Step::Retry(_) | Step::Read(_) => None,
        })
        .collect()
}

/// The words of a call's panic.
pub(super) fn panicked(panic: &Panicked) -> String {
    match panic.words() {
        Some(words) => words.to_string(),
        None => panic.to_string(),
    }
}

impl<D: Decide> Engine<D> {
    pub(super) async fn open(
        stores: Stores,
        decide: D,
        records: Arc<dyn Records<D>>,
        acts: Arc<dyn AnyActs<D>>,
        limits: Vec<Limit>,
        tasks: &Tasks,
    ) -> Result<Arc<Engine<D>>, String> {
        // Earlier queues on the same open store can have left events there.
        let hosts = stores.host.as_ref();
        let ahead = hosts.and_then(|host| host.session_ahead().ok());
        let noted = ahead.into_iter().flatten().map(|event| Noted {
            thing: None,
            known: (event.name, event.args),
            feeds: None,
        });
        let noted = noted.collect();
        let engine = Arc::new(Engine {
            store: stores.store,
            host: stores.host,
            decide,
            records,
            acts,
            limits: limits
                .into_iter()
                .map(|limit| (limit.name().to_string(), limit))
                .collect(),
            tasks: tasks.clone(),
            state: Mutex::new(State {
                next: 0,
                inboxes: HashMap::new(),
                unconfirmed: HashMap::new(),
                acts: HashMap::new(),
                left: HashMap::new(),
                late_reads: HashMap::new(),
                written: VecDeque::new(),
                feeds: Some(Vec::new()),
                noted,
                watched: false,
            }),
            waits: Waits::default(),
            busy: Busy::default(),
            probe: Probe::default(),
            watched: hang::of_current(),
        });
        // The follower begins before the things are read, so an event that
        // comes between the two is a message and never missed.
        let follower = Follower::start(&engine.store).ok_or_else(|| engine.store.shut_words())?;
        let things = loop {
            engine.follows().await.map_err(Unread::words)?;
            let reads = engine.clone();
            let things = engine
                .tasks
                .core_caught(move |_| reads.untorn(false, |tables, _| reads.records.things(tables)))
                .await
                .map_err(|panic| panicked(&panic))??;
            match things {
                Some(things) => break things,
                None if engine.sleeps(LOOKS_AGAIN_AFTER).await => {}
                None => return Err(engine.cut_short().words()),
            }
        };
        for thing in things {
            engine.recover(thing.clone());
            engine.news(thing);
        }
        engine.spawn(follower.follow(engine.clone()));
        Ok(engine)
    }

    /// What runs now, though a thread panicked holding it.
    pub(super) fn state(&self) -> MutexGuard<'_, State<D>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `task` on the tool's tasks.
    pub(super) fn spawn(
        self: &Arc<Self>,
        task: impl std::future::Future<Output = ()> + Send + 'static,
    ) {
        let engine = self.clone();
        self.tasks
            .spawn(|_| async move { engine.probe.until_killed(task).await });
    }

    /// Whether the queues stop.
    pub(super) fn stops(&self) -> bool {
        self.tasks.token().is_cancelled()
    }

    /// Waits for `time`, or answers no as the queues stop or the things' store
    /// is shut, after which no try helps.
    pub(super) async fn sleeps(&self, time: Duration) -> bool {
        let ending = self.store.ending();
        tokio::select! {
            biased;
            () = self.tasks.token().cancelled() => false,
            () = ending.cancelled() => false,
            () = tokio::time::sleep(time) => true,
        }
    }

    /// Waits until the tables hold all that the leader holds, which never comes
    /// where the leader is gone. The queues' stop and the store's shut end it.
    async fn follows(&self) -> Result<(), Unread> {
        tokio::select! {
            biased;
            follows = self.store.follows() => follows.map_err(|_| Unread::Failed(self.shut())),
            () = self.tasks.token().cancelled() => Err(Unread::Stops),
        }
    }

    /// Why a wait ended that [`Engine::sleeps`] cut short.
    fn cut_short(&self) -> Unread {
        match self.stops() {
            true => Unread::Stops,
            false => Unread::Failed(self.shut()),
        }
    }

    /// The words of an answer that the thing's store does not give, as it is
    /// shut.
    pub(super) fn shut(&self) -> String {
        self.store.shut_words()
    }

    pub(super) fn request(
        self: &Arc<Self>,
        thing: D::Thing,
        id: String,
        request: D::Request,
    ) -> oneshot::Receiver<Answer<D>> {
        let (reply, answer) = oneshot::channel();
        let mut queued = self.queued(What::Message(Arc::new(Message::Request { id, request })));
        queued.reply = Some(reply);
        self.enqueue(&thing, queued);
        answer
    }

    pub(super) fn news(self: &Arc<Self>, thing: D::Thing) {
        self.message(&thing, Message::News);
    }

    pub(super) fn recover(self: &Arc<Self>, thing: D::Thing) {
        let queued = self.queued(What::Recover(Vec::new()));
        self.enqueue(&thing, queued);
    }

    /// Queues `message` of `thing` after every other.
    pub(super) fn message(self: &Arc<Self>, thing: &D::Thing, message: Message<D>) {
        let queued = self.queued(What::Message(Arc::new(message)));
        self.enqueue(thing, queued);
    }

    /// Queues the end of `act`.
    pub(super) fn ended(
        self: &Arc<Self>,
        thing: &D::Thing,
        act: Act<D::Job>,
        end: super::End<D::Outcome>,
        of_read: bool,
    ) {
        let mut queued = self.queued(What::Message(Arc::new(Message::Ended { act, end })));
        queued.of_read = of_read;
        self.enqueue(thing, queued);
    }

    /// A new message, at the place after every other.
    fn queued(&self, what: What<D>) -> Queued<D> {
        let next = {
            let mut state = self.state();
            state.next += 1;
            state.next
        };
        Queued {
            at: (next, 0),
            what,
            reply: None,
            of_read: false,
            failures: 0,
            unheld: None,
            late: None,
            _busy: self.busy.token(),
        }
    }

    /// Puts `queued` into its thing's queue, at its own place, and starts the
    /// queue's task where none runs. Where the queues stop, it is dropped.
    pub(super) fn enqueue(self: &Arc<Self>, thing: &D::Thing, queued: Queued<D>) {
        self.enqueue_in(self.state(), thing, queued);
    }

    /// [`Engine::enqueue`] under a lock that the caller holds already.
    pub(super) fn enqueue_in(
        self: &Arc<Self>,
        mut state: MutexGuard<'_, State<D>>,
        thing: &D::Thing,
        queued: Queued<D>,
    ) {
        let wake = queued.wake();
        if self.stops() {
            return;
        }
        if let Some(inbox) = state.inboxes.get_mut(thing) {
            if wake.is_some_and(|wake| inbox.wakes.contains(&wake)) {
                return;
            }
            inbox.wakes.extend(wake);
            // Its task takes the inbox away under this lock before it ends.
            let _ = inbox.sender.send(queued);
            inbox.moved.notify_one();
            return;
        }
        let (sender, inbox) = mpsc::unbounded_channel();
        let moved = Arc::new(Notify::new());
        let _ = sender.send(queued);
        state.inboxes.insert(
            thing.clone(),
            Inbox {
                sender,
                wakes: wake.into_iter().collect(),
                moved: moved.clone(),
            },
        );
        drop(state);
        self.spawn(self.clone().queue(thing.clone(), inbox, moved));
    }

    /// The task of one thing's queue: one turn after another, until no
    /// message is left or the queues stop.
    ///
    /// A message that comes after one that the order passed over is not
    /// decided until that one is back. It keeps its place meanwhile, and the
    /// task waits for the next message or for the end of a turn's wait.
    async fn queue(
        self: Arc<Self>,
        thing: D::Thing,
        mut inbox: mpsc::UnboundedReceiver<Queued<D>>,
        moved: Arc<Notify>,
    ) {
        let mut waiting: BTreeMap<At, Queued<D>> = BTreeMap::new();
        loop {
            let (next, earlier) = {
                let mut state = self.state();
                while let Ok(queued) = inbox.try_recv() {
                    waiting.insert(queued.at, queued);
                }
                match waiting.pop_first() {
                    Some((_, queued)) if !self.stops() => {
                        if let Some(inbox) = state.inboxes.get_mut(&thing) {
                            inbox.wakes.retain(|wake| Some(*wake) != queued.wake());
                        }
                        // Under the lock that emptied the inbox, so each
                        // overtaken message is here or among the messages.
                        let earlier = state.unconfirmed_before(&thing, queued.at);
                        (queued, earlier)
                    }
                    _ => {
                        state.inboxes.remove(&thing);
                        return;
                    }
                }
            };
            let Some(overtaken) = self.turn(&thing, next, earlier).await else {
                continue;
            };
            let wake = overtaken.wake();
            if wake.is_none_or(|wake| self.keeps_wake(&thing, wake)) {
                waiting.insert(overtaken.at, overtaken);
            }
            tokio::select! {
                biased;
                () = self.tasks.token().cancelled() => {}
                () = moved.notified() => {}
            }
        }
    }

    /// Marks that a `wake` of `thing` waits again, or answers no where a later
    /// one waits already and stands for it.
    fn keeps_wake(&self, thing: &D::Thing, wake: Wake) -> bool {
        let mut state = self.state();
        let Some(inbox) = state.inboxes.get_mut(thing) else {
            return false;
        };
        let keeps = !inbox.wakes.contains(&wake);
        if keeps {
            inbox.wakes.push(wake);
        }
        keeps
    }

    /// One turn: the message `queued` decided on the thing's state, and its
    /// events written. Gives the message back undecided where the order passed
    /// over one of the turns that rest on `earlier`.
    async fn turn(
        self: &Arc<Self>,
        thing: &D::Thing,
        queued: Queued<D>,
        earlier: Vec<RestsOn<D>>,
    ) -> Option<Queued<D>> {
        let runs = self.watched.turn(thing.to_string(), queued.kind());
        if queued.wake() == Some(Wake::News) {
            self.probe.at(StopPoint::BeforeNews).await;
        }
        if queued
            .late
            .as_ref()
            .is_some_and(|late| late.load(Ordering::Relaxed))
        {
            return None;
        }
        if let What::Message(message) = &queued.what {
            if let Message::Unfinished(act) = &**message {
                let key = (thing.clone(), act.id().to_string());
                if self.state().acts.contains_key(&key) {
                    return None;
                }
            }
        }
        let looked = match self.found(thing, &queued, earlier, &runs).await {
            Ok(looked) => looked,
            // Nothing was decided, and the drop tells the caller of the stop.
            Err(Unread::Stops) => return None,
            Err(Unread::Failed(words)) => {
                self.failed(thing, queued, words);
                return None;
            }
        };
        let mut turned = Turned {
            answer: Ok(Decision::new()),
            events: Vec::new(),
            on_sync: looked.on_sync,
            rests: looked.rests,
            last: None,
            waits: Vec::new(),
            queued,
        };
        let (answer, unfinished) = match looked.found {
            Found::Overtaken => return Some(turned.queued),
            Found::Unfinished(acts) => {
                self.hands_over(thing, &mut turned.queued, acts);
                self.confirm(thing, turned);
                return None;
            }
            // The state can hold an act's end, or an end that an earlier try
            // wrote, that falls, and then there is something to decide.
            Found::Nothing => {
                self.confirm(thing, turned);
                return None;
            }
            // The state can hold them while they wait for the order, so the
            // answer waits as the first one does.
            Found::Answered(events) => {
                turned.answer = Ok(events.into_iter().fold(Decision::new(), Decision::write));
                self.confirm(thing, turned);
                return None;
            }
            Found::Decided { answer, unfinished } => (answer, unfinished),
        };
        match answer {
            // An end is a fact, so a refusal of it is a turn that failed.
            Err(refusal) if turned.queued.is_end() => {
                self.failed(thing, turned.queued, refusal.to_string());
                return None;
            }
            Err(refusal) => turned.answer = Err(Unanswered::Refused(refusal)),
            Ok(written) => {
                if let Err(words) = self.has_limits(&written.decision) {
                    self.failed(thing, turned.queued, words);
                    return None;
                }
                let known = |event: &EventInput| (event.name().to_string(), event.args().clone());
                let own: Vec<Known> = written.own.iter().map(known).collect();
                turned.last = own.last().cloned();
                let checked = self.passes(written.host, written.own).and_then(|checked| {
                    self.reserve(thing, &written.decision, &unfinished)
                        .map(|()| checked)
                });
                let checked = match checked {
                    Ok(checked) => checked,
                    Err(words) => {
                        // An end is tried again, as where the function
                        // refuses it.
                        if turned.queued.is_end() {
                            self.failed(thing, turned.queued, words);
                            return None;
                        }
                        // What the decision rests on can fall, so this
                        // refusal waits as one of the function's does.
                        turned.last = None;
                        turned.answer = Err(Unanswered::Failed(words));
                        self.confirm(thing, turned);
                        return None;
                    }
                };
                turned.events = written
                    .decision
                    .steps()
                    .iter()
                    .filter_map(|step| match step {
                        Step::Write(event) | Step::Begin(event, _) => Some(event.clone()),
                        Step::WriteOnHost(_) | Step::Retry(_) | Step::Read(_) => None,
                    })
                    .collect();
                if self.store.syncs() {
                    // Before the write, as the follower forgets each of them
                    // once it has its place.
                    let events = own.iter().cloned().zip(turned.events.iter().cloned());
                    let written = events.map(|(known, event)| (known, thing.clone(), event));
                    self.state().written.extend(written);
                }
                if let Err((words, not)) = self
                    .write(thing, &turned.queued, &written.decision, checked, &runs)
                    .await
                {
                    let unheld = not == Unwritten::Unheld;
                    {
                        let mut state = self.state();
                        state.release(thing, &written.decision);
                        if !unheld {
                            own.iter().for_each(|known| state.waits_no_more(known));
                        }
                    }
                    if unheld {
                        // The events may be written, and then the acts that
                        // they begin have no recorded end.
                        turned.queued.unheld = Some(turned.events);
                        self.recover(thing.clone());
                        // No event begins a read, so nothing hands it over,
                        // and a repeat of a request starts none.
                        let steps = written.decision.steps();
                        if steps.iter().any(|step| matches!(step, Step::Read(_))) {
                            self.news(thing.clone());
                        }
                    }
                    self.failed(thing, turned.queued, words);
                    return None;
                }
                turned.answer = Ok(written.decision);
            }
        }
        self.confirm(thing, turned);
        None
    }

    /// Starts the one task that takes off each noted event once the leader of
    /// `host` holds it, where none runs. It is for the events of a write that
    /// was not held in time, as each write that succeeds takes off its own
    /// and every earlier one.
    fn watches_noted(self: &Arc<Self>, host: &Arc<OpenStore>) {
        if std::mem::replace(&mut self.state().watched, true) {
            return;
        }
        let (engine, host) = (self.clone(), host.clone());
        self.spawn(async move {
            let ending = host.ending();
            let mut moves = host.moves();
            loop {
                moves.borrow_and_update();
                match engine.unheld_on(&host) {
                    Ok(mut state) if state.noted.is_empty() => {
                        // Under the lock, so a later note finds no task.
                        state.watched = false;
                        return;
                    }
                    Ok(_) => {}
                    Err(_) => return,
                }
                tokio::select! {
                    () = engine.tasks.token().cancelled() => return,
                    () = ending.cancelled() => return,
                    () = moved(&mut moves) => {}
                }
            }
        });
    }

    /// Takes off each noted event that the leader of `host` holds, and gives
    /// it to the feeds where they get it. The follower reads the thing's own
    /// store, so nothing else would give it. The state comes back under its
    /// lock, with the noted events that the leader may lack.
    ///
    /// An event is noted once the session has it, and the leader takes the
    /// session's events in their order, so it holds each one before the first
    /// that waits, whatever was written since.
    fn unheld_on(&self, host: &OpenStore) -> Result<MutexGuard<'_, State<D>>, String> {
        let mut state = self.state();
        if state.noted.is_empty() {
            return Ok(state);
        }
        let ahead = host.session_ahead().map_err(|_| host.shut_words())?;
        while let Some(noted) = state.noted.pop_front() {
            if ahead.iter().any(|event| is(event, &noted.known)) {
                state.noted.push_front(noted);
                break;
            }
            if let (Some(thing), Some(event)) = (&noted.thing, &noted.feeds) {
                state.gives(thing, event);
            }
        }
        Ok(state)
    }

    /// Whether the leader of `host` may lack an event that the queues wrote
    /// there for `thing`, or one that waited as they opened. Gives the words of
    /// the stop where it may and the leader has stopped or the store is shut,
    /// as it then never holds the event.
    fn lacks(&self, host: &OpenStore, thing: &D::Thing) -> Result<bool, String> {
        let of = |state: &State<D>| {
            let mut of = state.noted.iter().map(|noted| noted.thing.as_ref());
            of.any(|of| of.is_none_or(|of| of == thing))
        };
        let lacks = match self.unheld_on(host) {
            Ok(state) => of(&state),
            // A shut store keeps no other thing's request from its turn.
            Err(words) if of(&self.state()) => return Err(words),
            Err(_) => false,
        };
        match host.stopped().filter(|_| lacks) {
            Some(stopped) => Err(stopped.to_string()),
            None => Ok(lacks),
        }
    }

    /// Queues each of `acts` that `recover` has not handed over yet, after it
    /// and before every later message. It comes back where the state that it
    /// read held an end that fell, and then finds that act too.
    fn hands_over(
        self: &Arc<Self>,
        thing: &D::Thing,
        recover: &mut Queued<D>,
        acts: Vec<Act<D::Job>>,
    ) {
        let What::Recover(handed) = &mut recover.what else {
            return;
        };
        for act in acts {
            if handed.iter().any(|id| id == act.id()) {
                continue;
            }
            handed.push(act.id().to_string());
            let place = u32::try_from(handed.len()).unwrap_or(u32::MAX);
            let mut unfinished = self.queued(What::Message(Arc::new(Message::Unfinished(act))));
            unfinished.at = (recover.at.0, place);
            self.enqueue(thing, unfinished);
        }
    }

    /// Checks each of a decision's events for the store that it goes to,
    /// `host` for the host's own and `own` for the thing's, or gives the words
    /// of the first refusal. Neither store has taken anything by then.
    fn passes(&self, host: Vec<EventInput>, own: Vec<EventInput>) -> Result<Checks<'_>, String> {
        let hosts = self.host.as_deref();
        let host = match hosts {
            _ if host.is_empty() => None,
            None => {
                return Err(
                    "the decision writes to the host's own store, and the queues have none"
                        .to_string(),
                );
            }
            Some(store) => Some(checked(store, host, Some(&self.store))?),
        };
        let own = match own.is_empty() {
            true => None,
            false => Some(checked(&self.store, own, hosts)?),
        };
        Ok(Checks { host, own })
    }

    /// Writes the events of the `decision` on `queued`, those for the host's
    /// store first, as steps of the turn `runs`. Gives the words of why it
    /// failed, and where.
    async fn write(
        self: &Arc<Self>,
        thing: &D::Thing,
        queued: &Queued<D>,
        decision: &Decision<D>,
        checked: Checks<'_>,
        runs: &Arc<Turn>,
    ) -> Result<(), (String, Unwritten)> {
        let steps = || runs.steps();
        let Checks { host, own } = checked;
        if host.is_none() && own.is_none() {
            return Ok(());
        }
        if queued.ends_an_act() {
            self.probe.at(StopPoint::BeforeEndCommit).await;
        } else if !queued.is_end() {
            self.probe.at(StopPoint::BeforeCommit).await;
        }
        if let Some(host) = host {
            let store = host.store();
            let feeds = own.is_none() && queued.request().is_some();
            let events = decision.steps().iter().filter_map(|step| match step {
                Step::WriteOnHost(event) => Some(event.clone()),
                _ => None,
            });
            let noted: Vec<_> = events
                .zip(host.events())
                .map(|(event, input)| Noted {
                    thing: Some(thing.clone()),
                    known: (input.name().to_string(), input.args().clone()),
                    feeds: feeds.then_some(event),
                })
                .collect();
            runs.steps();
            let written = host
                .write_and(&steps, || self.state().noted.extend(noted))
                .await;
            runs.steps();
            if let Some(host) = &self.host {
                match &written {
                    Ok(()) => drop(self.unheld_on(host)),
                    Err(CommitError::Unheld { .. }) => self.watches_noted(host),
                    // It wrote nothing, or the leader holds nothing more.
                    Err(_) => {}
                }
            }
            if let Err(error) = written {
                return Err((why_unwritten(store, &error).await, Unwritten::Host));
            }
        }
        let Some(own) = own else {
            return Ok(());
        };
        runs.steps();
        let written = own.write(&steps).await;
        runs.steps();
        let Err(error) = written else {
            return Ok(());
        };
        let not = match error {
            CommitError::Unheld { .. } => Unwritten::Unheld,
            _ => Unwritten::Own,
        };
        Err((why_unwritten(&self.store, &error).await, not))
    }

    /// Reads the thing's state and asks what `queued` is for.
    async fn found(
        self: &Arc<Self>,
        thing: &D::Thing,
        queued: &Queued<D>,
        earlier: Vec<RestsOn<D>>,
        runs: &Arc<Turn>,
    ) -> Result<Looked<D, Found<D>>, Unread> {
        let what = queued.what.clone();
        let of_read = queued.of_read;
        let retried = queued.unheld.is_some();
        let of = thing.clone();
        let mut asks: Vec<_> = (earlier.into_iter())
            .map(|earlier| (earlier.events, earlier.untold))
            .collect();
        let before = asks.len();
        asks.extend(queued.unheld.clone().map(|events| (events, Vec::new())));
        let asked = queued.request().map(str::to_string);
        if asked.as_deref() == Some("") {
            return Err(Unread::Failed(
                "the request has an empty id, and each request names its cause by one".to_string(),
            ));
        }
        self.look(
            thing,
            Some(runs),
            asks,
            asked,
            move |engine, state, applied, answered| {
                // Asked after the state was read, so where each earlier turn stood
                // then, it stands in the state too.
                let (earlier, unheld) = applied.split_at(before);
                if earlier.contains(&false) {
                    return Ok(Found::Overtaken);
                }
                if !answered.is_empty() {
                    return Ok(Found::Answered(answered));
                }
                let unheld = retried.then(|| unheld == [true]);
                engine.finds(&of, state, &what, of_read, unheld)
            },
        )
        .await
    }

    /// What a turn finds on `state`, on the blocking pool. `unheld` says of a
    /// turn that is tried again whether the tables applied the events of its
    /// last try.
    fn finds(
        &self,
        thing: &D::Thing,
        state: &D::State,
        what: &What<D>,
        of_read: bool,
        unheld: Option<bool>,
    ) -> Result<Found<D>, String> {
        let unfinished = self.decide.unfinished(state);
        let holds = |act: &Act<D::Job>| unfinished.iter().any(|other| other.id() == act.id());
        let message = match what {
            What::Recover(_) => return Ok(Found::Unfinished(unfinished)),
            What::Message(message) => message,
        };
        match (&**message, unheld) {
            (Message::Unfinished(act), _) if !holds(act) => return Ok(Found::Nothing),
            // No event of the tool's begins a read, so the tables say whether
            // they hold the events that its end gave.
            (Message::Ended { .. }, Some(applied)) if of_read => {
                if applied {
                    return Ok(Found::Nothing);
                }
            }
            (Message::Ended { act, .. }, Some(_)) if !holds(act) => return Ok(Found::Nothing),
            _ => {}
        }
        let answer = match self.decide.decide(thing, state, message) {
            Err(refusal) => Err(refusal),
            Ok(decision) => {
                if let Message::Request { id, .. } = &**message {
                    self.is_of(&decision, id)?;
                }
                let (mut host, mut own) = (Vec::new(), Vec::new());
                for step in decision.steps() {
                    match step {
                        Step::WriteOnHost(event) => host.push(self.records.event(event)?),
                        Step::Write(event) | Step::Begin(event, _) => {
                            own.push(self.records.event(event)?);
                        }
                        Step::Retry(_) | Step::Read(_) => {}
                    }
                }
                Ok(Written {
                    decision,
                    host,
                    own,
                })
            }
        };
        Ok(Found::Decided {
            answer,
            unfinished: unfinished.iter().map(|act| act.id().to_string()).collect(),
        })
    }

    /// Refuses `decision` of the request `id`, with the words of why, where a
    /// repeat of the request could not be known by its events: where one does
    /// not hold the id, or where it asks for a retry or a read and writes
    /// nothing to the thing's own store. Both are faults of the tool's
    /// function, which rest on no event.
    ///
    /// A decision that writes to the host's own store alone starts nothing, so
    /// it passes. The function decides a repeat of it again, on a state that
    /// holds the first write where [`Records::state`] reads that store, so the
    /// second changes nothing, as [`Decision::write_on_host`] asks of the tool.
    fn is_of(&self, decision: &Decision<D>, id: &str) -> Result<(), String> {
        let holds = |event| self.records.cause(event).as_deref() == Some(id);
        if !decision.events().all(holds) {
            return Err(format!(
                "the function answered the request `{id}` with an event that does not hold the request's id"
            ));
        }
        let steps = decision.steps();
        let mut own = steps.iter();
        let kept = own.any(|step| matches!(step, Step::Write(_) | Step::Begin(..)));
        let mut asks = steps.iter();
        if !kept && asks.any(|step| matches!(step, Step::Retry(_) | Step::Read(_))) {
            return Err(format!(
                "the function answered the request `{id}` with a retry or a read and no event for the thing's own store, so a repeat of it could not be known"
            ));
        }
        Ok(())
    }

    /// Runs `read` on the state of `thing` on the blocking pool, with whether
    /// the tables applied each group of events in `asks`, and says which of the
    /// thing's events the state held that wait for their place in the cloud's
    /// order, which the state is told of ([`Decide::still_wait`]). Where `asked`
    /// is a request's id, `read` gets the events that the tables applied under
    /// it too, read with the state. Gives the words of why the state did not
    /// read, or of a panic. A stop ends its waits for the tables, but no read
    /// that began. The time of `turn`, whose look it is, stands still until the
    /// pool has a thread for it, as long acts can hold them all.
    ///
    /// Each wait here ends after [`OpenStore::answered_within`]: the one for
    /// the tables to follow the leader, the one for tables that are not torn,
    /// and a request's for a leader to hold an event. The last two end with the
    /// words of a commit that was not held in time, as for a thing on sync an
    /// event that the leader lacks leaves the tables torn. While a long history
    /// comes from the cloud the leader takes no event of the host's, so each of
    /// them can last longer on a resident that is sound. The turn's count
    /// starts again at each look, and those bounds end the looks. A store that
    /// LiveStore shut by itself ends each wait at once with its cause.
    pub(super) async fn look<T, F>(
        self: &Arc<Self>,
        thing: &D::Thing,
        turn: Option<&Arc<Turn>>,
        asks: Vec<Asks<D>>,
        asked: Option<String>,
        read: F,
    ) -> Result<Looked<D, T>, Unread>
    where
        T: Send + 'static,
        F: Fn(&Engine<D>, &D::State, &[bool], Vec<D::Event>) -> Result<T, String>
            + Send
            + Sync
            + 'static,
    {
        let (asks, read) = (Arc::new(asks), Arc::new(read));
        let mut wait = LOOKS_AGAIN_AFTER;
        let (mut torn_since, mut unheld_since) = (None, None);
        let within = self.store.answered_within();
        loop {
            if let Some(turn) = turn {
                turn.steps();
            }
            match tokio::time::timeout(within, self.follows()).await {
                Ok(follows) => follows?,
                Err(_) => {
                    return Err(Unread::Failed(format!(
                        "the tables of the store {} did not follow its leader within {} seconds",
                        self.store.id(),
                        within.as_secs()
                    )));
                }
            }
            let (engine, thing) = (self.clone(), thing.clone());
            let (asks, asked, read) = (asks.clone(), asked.clone(), read.clone());
            let turn = turn.cloned();
            if let Some(turn) = &turn {
                turn.waits();
            }
            let looks = self.tasks.core_caught(move |_| {
                if let Some(turn) = &turn {
                    turn.goes_on();
                }
                engine.looks(&thing, &asks, asked.as_deref(), &*read)
            });
            let looked = tokio::select! {
                biased;
                looked = looks => looked.map_err(|panic| panicked(&panic))??,
                // Acts can hold each thread for long.
                () = self.store.closes() => return Err(Unread::Failed(self.shut())),
            };
            match looked {
                Ok(looked) => return Ok(looked),
                // It says nothing of the host's store, whose bound goes on.
                Err(Again::Torn) => {
                    let since = torn_since.get_or_insert_with(Instant::now);
                    if since.elapsed() >= within {
                        return Err(Unread::Failed(self.store.unheld().to_string()));
                    }
                }
                Err(Again::Unheld(store)) => {
                    let since = unheld_since.get_or_insert_with(Instant::now);
                    if since.elapsed() >= store.answered_within() {
                        return Err(Unread::Failed(store.unheld().to_string()));
                    }
                }
            }
            if !self.sleeps(wait).await {
                return Err(self.cut_short());
            }
            wait = wait.saturating_mul(2).min(LOOKS_AT_MOST);
        }
    }

    /// One look at the state of `thing`, or why it has to look again:
    /// where the tables were torn ([`Engine::untorn`]), and where they hold the
    /// events of the request `asked` and the leader may not, since a stop
    /// would still lose those. The state of a request that has no such events
    /// can hold what an earlier ask of it wrote to the host's own store, so
    /// there it looks again too while that store's leader may lack an event of
    /// `thing`, or one that waited as the queues opened. It waits for no other
    /// thing's, on which the request does not rest where the tool keeps to what
    /// [`Records::state`] says, and fails where that leader has stopped or that
    /// store is shut. `read` gets a state that is whole, and once.
    fn looks<T>(
        &self,
        thing: &D::Thing,
        asks: &[Asks<D>],
        asked: Option<&str>,
        read: &Reads<D, T>,
    ) -> Result<Result<Looked<D, T>, Again>, String> {
        let on_sync = self.store.syncs() && self.records.confirm(thing) == Confirm::OnSync;
        let seen = self.untorn(on_sync, |tables, before| {
            let applied = || {
                let asks = asks.iter();
                asks.map(|(events, untold)| {
                    // One that has its place may have fallen, and nobody can
                    // tell.
                    let waits = untold.is_empty() || {
                        let ahead = self.store.ahead().ok_or_else(|| self.shut())?;
                        untold.iter().all(|known| ahead.waits(known))
                    };
                    Ok(waits && self.records.applied(tables, thing, events)?)
                })
                .collect::<Result<Vec<bool>, String>>()
            };
            let answered = || self.answered(tables, thing, asked);
            if !on_sync {
                let state = self.records.state(tables, thing)?;
                let (applied, answered) = (applied()?, answered()?);
                let waiting =
                    self.of_thing(thing, &self.store.waiting().ok_or_else(|| self.shut())?);
                let waiting = waiting.into_iter().filter_map(|(_, event)| event).collect();
                return Ok((state, applied, answered, Vec::new(), waiting));
            }
            // An event that the state holds waits before the read of the state
            // or after it, as one can get its place, or come, between the two.
            let mut waiting = self.of_thing(thing, &before.pending);
            let mut held = self.held(tables, thing, &waiting)?;
            let state = self.records.state(tables, thing)?;
            let (applied, answered) = (applied()?, answered()?);
            let after = self.store.ahead().ok_or_else(|| self.shut())?;
            for (known, event) in self.of_thing(thing, &after.pending) {
                if !waiting.iter().any(|(other, _)| *other == known) {
                    waiting.push((known, event));
                }
            }
            held.resize(waiting.len(), false);
            for (held, after) in held.iter_mut().zip(self.held(tables, thing, &waiting)?) {
                *held |= after;
            }
            let rests = waiting.into_iter().zip(held);
            let rests: Vec<_> = rests
                .filter_map(|(waits, held)| held.then_some(waits))
                .collect();
            let waiting = rests
                .iter()
                .filter_map(|(_, event)| event.clone())
                .collect();
            Ok((state, applied, answered, rests, waiting))
        });
        // A tool that reads the host's store for the state cannot say why that
        // store is closed.
        let closed = self.host.as_ref().and_then(|host| host.closed());
        let seen = seen.map_err(|words| match closed.map(ToString::to_string) {
            Some(closed) if !words.contains(&closed) => format!("{words}; {closed}"),
            _ => words,
        });
        let Some((mut state, applied, answered, rests, waiting)) = seen? else {
            return Ok(Err(Again::Torn));
        };
        // Asked after the events were read, so where none waits, the leader
        // holds them.
        if !answered.is_empty() && self.store.session_waits().map_err(|_| self.shut())? {
            return Ok(Err(Again::Unheld(self.store.clone())));
        }
        if asked.is_some() && answered.is_empty() {
            if let Some(host) = &self.host {
                if self.lacks(host, thing)? {
                    return Ok(Err(Again::Unheld(host.clone())));
                }
            }
        }
        self.decide.still_wait(&mut state, waiting);
        Ok(Ok(Looked {
            found: read(self, &state, &applied, answered)?,
            on_sync,
            rests,
        }))
    }

    /// The events of `thing` that the tables applied under the request
    /// `asked`, or none where it is no request. A closed store of the host
    /// keeps no new request from its turn, but a repeat fails, as nobody can
    /// tell whether the host's store holds an event of it too.
    fn answered(
        &self,
        tables: &Tables,
        thing: &D::Thing,
        asked: Option<&str>,
    ) -> Result<Vec<D::Event>, String> {
        let Some(id) = asked else {
            return Ok(Vec::new());
        };
        let host = match &self.host {
            Some(host) if host.closed().is_some() => {
                return match self.records.answered(tables, None, thing, id)?.is_empty() {
                    true => Ok(Vec::new()),
                    false => Err(host.shut_words()),
                };
            }
            Some(host) => Some(host.tables().ok_or_else(|| host.shut_words())?),
            None => None,
        };
        self.records.answered(tables, host.as_ref(), thing, id)
    }

    /// What `read` gives of the store's tables, or none where they have to be
    /// read again. LiveStore takes back the events that wait for their place
    /// and applies them again in steps, as another writer's event comes first,
    /// and a read beside it sees tables that lack some of them. With `even`,
    /// the leader must hold each event that the tables hold too, as only then
    /// it says which of them wait for their place.
    fn untorn<T>(
        &self,
        even: bool,
        read: impl FnOnce(&Tables, &Ahead) -> Result<T, String>,
    ) -> Result<Option<T>, String> {
        let tables = self.store.tables().ok_or_else(|| self.shut())?;
        let before = self.store.ahead().ok_or_else(|| self.shut())?;
        // The session says so only between two steps of its own.
        let waits = self.store.session_waits().map_err(|_| self.shut())?;
        if (even && waits) || !self.store.at(before.head).map_err(|_| self.shut())? {
            return Ok(None);
        }
        let given = read(&tables, &before);
        // The leader moves before the session, so a step that began during the
        // read shows here.
        let after = self.store.ahead().ok_or_else(|| self.shut())?;
        let taken_back = waits || !before.pending.is_empty();
        if taken_back && before.overtaken_by(&after) {
            return Ok(None);
        }
        given.map(Some)
    }

    /// Whether the tables applied each of `waiting`, which one that nobody can
    /// tell of may be.
    fn held(
        &self,
        tables: &Tables,
        thing: &D::Thing,
        waiting: &[Rest<D>],
    ) -> Result<Vec<bool>, String> {
        waiting
            .iter()
            .map(|(_, event)| match event {
                Some(event) => (self.records).applied(tables, thing, std::slice::from_ref(event)),
                None => Ok(true),
            })
            .collect()
    }

    /// Those of `events`, which wait for their place, that are of `thing`.
    /// Where the tool's words on one panic, it is the thing's that wrote it
    /// here. One that no queue of this opening wrote then can be any thing's,
    /// so it is given with no event of the tool's.
    fn of_thing(&self, thing: &D::Thing, events: &[livestore_core::Event]) -> Vec<Rest<D>> {
        events
            .iter()
            .filter_map(|event| {
                let logged = Logged {
                    number: event.seq_num.global,
                    name: event.name.clone(),
                    args: event.args.clone(),
                };
                let stored = catch_unwind(AssertUnwindSafe(|| self.records.stored(&logged)));
                let known = (logged.name, logged.args);
                let (of, own) = match stored {
                    Ok(stored) => stored?,
                    Err(_) => match self.state().written(&known) {
                        Some(written) => written,
                        None => return Some((known, None)),
                    },
                };
                (of == *thing).then_some((known, Some(own)))
            })
            .collect()
    }

    /// Refuses `decision`, with the words of why, where an act of it names a
    /// limit that the queues do not have. That rests on no event.
    fn has_limits(&self, decision: &Decision<D>) -> Result<(), String> {
        for act in decision.acts() {
            if let Some(limit) = act.limit() {
                if !self.limits.contains_key(limit) {
                    return Err(format!(
                        "the act `{}` names the limit `{limit}`, which the queues do not have",
                        act.id()
                    ));
                }
            }
        }
        Ok(())
    }

    /// Keeps a place for each act that `decision` begins, so that nothing
    /// begins it twice, or refuses the whole decision with the words of why.
    fn reserve(
        &self,
        thing: &D::Thing,
        decision: &Decision<D>,
        unfinished: &HashSet<String>,
    ) -> Result<(), String> {
        let mut state = self.state();
        let mut begins = HashSet::new();
        for step in decision.steps() {
            let Step::Begin(_, act) = step else { continue };
            let key = (thing.clone(), act.id().to_string());
            if unfinished.contains(act.id()) || state.acts.contains_key(&key) || !begins.insert(key)
            {
                return Err(format!(
                    "the act `{}` had begun already, and its end did not stand when this was decided, so it does not begin again",
                    act.id()
                ));
            }
        }
        let slots = begins.into_iter().map(|key| (key, Slot::Begun));
        state.acts.extend(slots);
        Ok(())
    }

    /// The end that `queued` is has been recorded, so its act runs no more.
    fn recorded(&self, thing: &D::Thing, queued: &Queued<D>) {
        let Some(act) = queued.act().filter(|_| queued.is_end()) else {
            return;
        };
        let key = (thing.clone(), act.id().to_string());
        let mut state = self.state();
        if queued.of_read {
            if let Some(late) = state.late_reads.remove(&key) {
                late.store(true, Ordering::Relaxed);
            }
        } else {
            state.acts.remove(&key);
        }
    }

    /// Answers a turn whose events and whose state stand, and starts the acts
    /// of its decision. One that begins an act which is begun already failed.
    pub(super) fn conclude(self: &Arc<Self>, thing: &D::Thing, turned: Turned<D>) {
        let Turned {
            mut queued,
            answer,
            on_sync,
            ..
        } = turned;
        let decision = match answer {
            Ok(decision) => decision,
            Err(Unanswered::Failed(words)) => return self.failed(thing, queued, words),
            Err(why) => return queued.answer(Err(why)),
        };
        self.recorded(thing, &queued);
        queued.answer(Ok(written_by(&decision)));
        for step in decision.into_steps() {
            match step {
                Step::Begin(_, act) => self.begin(thing, act),
                Step::Retry(act) => self.retry(thing, act, on_sync),
                Step::Read(act) => self.read(thing, act),
                Step::Write(_) | Step::WriteOnHost(_) => {}
            }
        }
    }

    /// Ends a turn that failed with `words`: a request with those words, and
    /// any other message with a new try after a while, at its own place, as
    /// nobody else would send it again. On a store that is shut no try helps,
    /// and the next start finds what the message was of.
    fn failed(self: &Arc<Self>, thing: &D::Thing, mut queued: Queued<D>, words: String) {
        if queued.reply.is_some() {
            return queued.answer(Err(Unanswered::Failed(words)));
        }
        if matches!(&queued.what, What::Message(message) if matches!(**message, Message::Request { .. }))
        {
            return;
        }
        if self.store.ending().is_cancelled() {
            return;
        }
        queued.failures += 1;
        if queued.of_read && queued.late.is_none() {
            // Of two ends of one read that wait, the later one holds.
            let late = Arc::new(AtomicBool::new(false));
            if let Some(act) = queued.act() {
                let key = (thing.clone(), act.id().to_string());
                let earlier = self.state().late_reads.insert(key, late.clone());
                if let Some(earlier) = earlier {
                    earlier.store(true, Ordering::Relaxed);
                }
            }
            queued.late = Some(late);
        }
        let act = queued.act().map(|act| act.id().to_string());
        let waits = self
            .waits
            .add(Some(thing), act.as_deref(), Why::Failed(words));
        let (engine, thing) = (self.clone(), thing.clone());
        self.spawn(async move {
            let goes_on = engine.sleeps(again_after(queued.failures)).await;
            drop(waits);
            if goes_on {
                engine.enqueue(&thing, queued);
            }
        });
    }

    /// Gives `stood` to each of the tool's feeds.
    pub(super) fn feeds(&self, thing: &D::Thing, event: &D::Event) {
        self.state().gives(thing, event);
    }

    /// A new feed, which ends at once where the queues have stopped.
    pub(super) fn feed(&self) -> mpsc::UnboundedReceiver<Stood<D>> {
        let (feed, stood) = mpsc::unbounded_channel();
        if let Some(feeds) = &mut self.state().feeds {
            feeds.push(feed);
        }
        stood
    }

    /// Ends each feed, and each one taken from now on.
    pub(super) fn end_feeds(&self) {
        self.state().feeds = None;
    }
}

/// How many messages and acts are left.
#[derive(Default)]
pub(super) struct Busy(watch::Sender<usize>);

impl Busy {
    /// Counts one more until the answer drops.
    pub(super) fn token(&self) -> Token {
        self.0.send_modify(|count| *count += 1);
        Token(self.0.clone())
    }

    /// Returns once none is left.
    #[cfg(feature = "kit")]
    pub(super) async fn none(&self) {
        // This holds the sender, so the wait ends only at none.
        let _ = self.0.subscribe().wait_for(|count| *count == 0).await;
    }
}

/// One message or act that is left.
pub(super) struct Token(watch::Sender<usize>);

impl Drop for Token {
    fn drop(&mut self) {
        self.0.send_modify(|count| *count -= 1);
    }
}
