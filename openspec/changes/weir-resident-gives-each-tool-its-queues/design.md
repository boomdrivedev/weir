# Design

## New names

| Name | What it is |
|---|---|
| `weir-decide` | The crate of plain types that a tool's deciding crate takes; it has no dependency. |
| `weir-testing` | The crate of test helpers that only tests take. |
| `Decide` | The trait that a tool's deciding function implements. |
| `Message` | One thing that a queue hands the function: a request, an act's end, an unfinished act, another writer's event, or news. |
| `Decision` | What the function answers: events to write and acts to run. |
| `Act` | One call to the outside, with an id, a timeout and the tool's own data. |
| `End` | How an act ended: done, timed out, panicked, or unknown. |
| `Records` | The trait that reads a thing's state from the store and turns the tool's event into the store's. |
| `Acts` | The trait that runs an act, and checks whether an earlier one happened. |
| `Checked` | What such a check found: the act happened, was not done, or is unknown. |
| `Running` | What a run is given: its tasks, its halt and its permit. |
| `Stores` | The store of a tool's things and, where the tool has one, its host's own store. |
| `Queues` | The handle on the queues of a tool: it takes requests and news. |
| `Limit` | How many acts of one sort may run at one time. |
| `Permit` | One act's share of a limit. |
| `Confirm` | When the events of one thing stand: `OnCommit`, once they are written on the host, or `OnSync`, once the cloud has ordered them. |
| `applied` | The tool's answer to whether its tables applied some events, or passed over them. |
| `Feed` | What the tool's readers follow: each event that stood, in the order that they stood. |
| `Stood` | One event of the feed, with its thing. |
| `Tables` | The store's tables, to read alone. |
| `Unanswered` | Why a request got no events: refused, failed or stopped. |
| `Waiting` | One act or message that waits outside its turn, with its thing and why. |
| `settled` | The call on an open store that waits until its events have their place in the cloud's order. |
| `FakeActs` | The kit's stand-in for a tool's acts, whose replies a test scripts. |
| `StopPoint` | One of the four points at which a test kills a tool. |
| `RestartScenario` | What a tool gives for those tests: its function, its acts, a request and a change of the outside. |
| `restart_cases` | The helper that runs the four restart cases on a tool. |

## Context

See proposal.md for why. The design rests on these claims:

- `weir-resident-gives-each-tool-its-queues-and-runs-its-acts@3b29720a7352`
- `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`
- `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131`
- `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`
- `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate@1e0c7dab7153`
- `each-repositorys-queues-move-apart@d56c6f0e737b`
- `no-crate-keeps-state-or-outlives-its-call@0d4a60ac6bb9`
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`
- `shared-test-helpers-are-a-crate-that-only-tests-take@c21c88df2a03`
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`
- `a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd`
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`
- `weir-residents-kit-makes-a-unit-test-the-easy-test@370ebe06a494`

How the two first users run today, read at their `main`:

| | Flume | Sluice |
|---|---|---|
| Unit of work | one settle for each place, under one permit count | one worker thread for each repository, whose step takes the branch's lock, recovers, decides and performs |
| A slow call | holds the settle of its place, and the permit | holds the round, so each branch of the repository |
| State | a document for each place, moving to the drive's store and to the host's own store | documents beside the store, moving into the store as one event for each write |
| When an event counts | once it is on the host | once the cloud has ordered it, and only where no other host's write came first |
| News | file events, gathered for 2 seconds, and a minute's backstop | triggers that mark one reading due, with one more after a reading in flight |
| Deciding code | `flume-core`, no runtime | `sluice-core`, no runtime |

Three needs follow. The deciding types cannot live in weir-resident, which
takes tokio and LiveStore. A decision can write to the drive's store and to
the host's. And "the event stands" has two meanings, which the tool chooses for
each thing.

## Goals / Non-Goals

**Goals:** one form for every tool; a tool cannot write an act with no
timeout or repeat an act with no check, since the types ask for both; weir
keeps in memory only what runs now.

**Non-Goals:** the move of a tool onto the queues, which is planned for every
tool of the family as that tool's own work; the order in which acts get a permit
(a tool that ranks its work begins the acts in its order); a timer or a file
watcher (a tool sends news from its own, the minute's backstop among them).
No claim above asks for these of weir.

## Decisions

### 1. The deciding function and the act

`weir-decide` holds plain types and a trait, and takes no package:

```rust
pub trait Decide: Send + Sync + 'static {
    type Thing: Clone + Eq + Hash + Display + Send + Sync + 'static;
    type State: Send + 'static;
    type Request: Send + Sync + 'static;
    type Refusal: Display + Send + 'static;
    type Event: Clone + Send + Sync + 'static;
    type Job: Clone + Send + Sync + 'static;
    type Outcome: Clone + Send + Sync + 'static;

    fn decide(&self, thing: &Self::Thing, state: &Self::State, message: &Message<Self>)
        -> Result<Decision<Self>, Self::Refusal>;
    /// Each act that the state holds as begun with no recorded end.
    fn unfinished(&self, state: &Self::State) -> Vec<Act<Self::Job>>;
}

pub enum Message<D> {
    Request(D::Request),
    Ended { act: Act<D::Job>, end: End<D::Outcome> },
    Unfinished(Act<D::Job>),
    Stored(D::Event),                           // of another writer, in the state already
    News,
}
pub enum End<O> {
    Done(O),                                    // a failure of the tool's too
    TimedOut { after: Duration, late: Option<O>, still_running: bool },
    Panicked(String),
    Unknown(String),                            // the check could not tell
}
```

`Act::new(id, timeout, job)` is an act. The tool gives the id, and the event
that begins the act holds it. `Act::counted(name)` names a limit. A timeout
is required. Work that must not be cut short names a long one, and one past
the clock's end never comes.

A `Decision` is built from these:

| Method | Meaning |
|---|---|
| `write(event)` | write the event |
| `write_on_host(event)` | write the event to the host's own store |
| `begin(event, act)` | write the event, then run the act |
| `retry(act)` | check an unfinished or timed-out act, then run it only where it did not happen |
| `read(act)` | run an act that changes nothing, with no event |

The runtime's side is in `weir_resident::queues`:

```rust
pub trait Records<D: Decide>: Send + Sync + 'static {
    fn things(&self, tables: &Tables) -> Result<Vec<D::Thing>, String>;
    fn state(&self, tables: &Tables, thing: &D::Thing) -> Result<D::State, String>;
    fn event(&self, event: &D::Event) -> Result<EventInput, String>;
    /// The thing that an event of the store's log is of, and the event.
    fn stored(&self, event: &Logged) -> Option<(D::Thing, D::Event)>;
    fn confirm(&self, thing: &D::Thing) -> Confirm;     // OnCommit | OnSync
    /// Whether the tables applied these events, whatever came after them.
    fn applied(&self, tables: &Tables, thing: &D::Thing, events: &[D::Event])
        -> Result<bool, String>;
}
pub trait Acts<D: Decide>: Send + Sync + 'static {
    fn run(&self, thing: &D::Thing, act: &Act<D::Job>, running: Running)
        -> impl Future<Output = D::Outcome> + Send;
    fn check(&self, thing: &D::Thing, act: &Act<D::Job>, running: Running)
        -> impl Future<Output = Checked<D::Outcome>> + Send;
}
pub enum Checked<O> { Happened(O), NotDone, Unknown(String) }
```

`Running` holds the act's own `Tasks`, whose core calls get a halt, the
`Halt`, and the act's `Permit`.

`Queues::open(Stores { store, host }, decide, records, acts, limits, &tasks)`
opens the queues. `request(thing, request)` queues at the call and gives a
future of the answer; a caller that drops the future has still asked.
`news(thing)` queues news, and `feed()` gives the events that stand from then
on. A tool opens one `Queues` for each drive's store
or each repository, so a refusal or a slow call in one holds no other.

A turn reads the state, calls `decide`, writes, and starts what follows. The
state is read from the tables each time, so weir holds no copy of it. Each
thing with a message has one tokio task with an `mpsc` inbox, which ends once
the inbox is empty. The read and the function run through
`Tasks::core_caught`, as `a-residents-core-stays-synchronous-behind-a-tokio-edge`
has it, so a panic fails one request with its words.

- Not taken: `Decide` in weir-resident. Each tool's deciding crate would then
  take a runtime and a database.
- Not taken: weir folds events into a state in memory. The tables already
  hold what the events give.
- Not taken: an actor crate, as the claim on tokio-util rules.

### 2. Who gives the events

The queue commits no event of its own. A store's schema is its tool's, so
weir has no event to put there. The function gives every event: the one that
begins an act, the one that ends it, and the one that holds a fact read from
outside. weir commits them unchanged and in order, as one commit, all or
none. What weir decides is when: before the answer, before the act, and again
where an end's write failed.

A LiveStore commit reaches one store. Where a decision also writes to the
host's store, weir commits that part first and the thing's store last. The
last commit counts: before it no caller is answered and no act runs. A stop
between the two leaves only facts of the host about something that did not
happen, and a second decision writes them again. A tool keys such a fact by
the act's id, so the second write changes nothing.

- Not taken: an envelope event of weir's, such as `ActBegun`. It would be a
  second record of what the tool's own event says, in every tool's schema.

### 3. When an event stands

`OpenStore::settled()` returns once each event that the store held at the
call has its place in the cloud's order. It reads the leader's sync state,
which lists the events that wait, in order. It keeps the last one's name and
arguments, since its number can change, and returns once none that waits is
equal and the tables that the tool reads have followed. A store with no backend
settles at once.

weir asks `Records::confirm` for each thing, not once for the tool, since one
synced store can hold two sorts of thing: one that stands once the cloud has
ordered it, and one that this computer alone serves, which stands at its commit
and needs no network.

`OnCommit`: an event stands at its commit. weir answers and runs the acts at
once. Another writer's event that the order later puts first changes the
state that the next turn reads, and undoes nothing. This fits a thing that
one host holds: its act must wait for no sync.

`OnSync`: the queue goes on to its next message, and a task beside it
waits for `settled`. It then asks `Records::applied`, which reads the tool's
tables. Where the write stood, weir answers the caller and runs the acts.
Where another writer's event came first and the tables passed over ours, weir
puts the message back at its place before all later ones, and the function
decides it again on the state that the order left. Nothing was answered and
nothing ran, so nothing is undone. A later turn may have been decided on the
write that fell. Its event names what it was decided on, its `applied` is false
too, and it is decided again after. The tool's event must name that by the
last write's id, since a count alone can match another writer's event.

The tables pass over a turn before the task beside the queue has asked `applied`
and put its message back. Until each overtaken message is back, the queue of
that one thing decides no later one: no request, no news, no act's end, and not
the other writer's own event, which weir queues at that same moment. A turn
takes from the thing's turns that wait for the order what each earlier one rests
on. Once it has read the state, and before the function, it asks `applied` of
them on the same tables. Where one fell, the message goes back to its own place
undecided, and the queue sleeps until a message comes or a turn waits for the
order no more. The task beside it takes an overtaken turn off that list and
queues its message under one lock, so the queue finds it in one of the two. A
turn leaves the list through `State::takes_off` alone, which wakes the queue,
whatever the turn's message is and whether it stands, fell or is given up at a
stop or a shut. So the queue also wakes where overtaken news is dropped, as
later news stands for it. An earlier message is decided meanwhile, another
thing's queue never waits, and no act holds the queue
(`a-call-that-can-wait-never-holds-a-queue`).

An overtaken message comes back once its fallen events have their place in the
order. Where that place never comes, as on a host with no network, a stop of
the queues or the close of the store ends the wait. A stop answers each message
that waits `Stopped`. At the close, the overtaken callers hear `Stopped`, and a
later request fails with the words that the store is shut. No timeout ends it,
for the reason below.

A turn that writes nothing can rest on such a write too: a refusal, an answer
such as "that is there already", a `read`, or news that asks for nothing. So
each turn of an `OnSync` thing notes the thing's events that wait for the order
and that the tables had applied as it read the state. Where the decision has no
event and there is such a one, its answer, its refusal and its acts wait for
`settled`. weir then asks `applied` of the noted events. Where one fell, the
message is decided again, as above. With none, weir answers at once. A decision
with events asks `applied` of its own alone, since each names its last write.

The tables can hold an event that the leader does not hold yet, while a commit
is under way or after one that was not confirmed in time (`Unheld`). The
leader's list of what waits does not name it, so a turn that read it would miss
that it rests on it. So a turn of an `OnSync` thing looks again, each
millisecond, until the tables and the leader hold the same events, and only then
asks the function. `a_refusal_that_rests_on_an_unconfirmed_commit` holds this.
A stop ends that wait, since a leader that is gone never holds them, and the
message, on which nothing was decided, is then answered `Stopped`.

As another writer's event comes first, LiveStore takes back the events that wait
and applies them again after it, one statement at a time. A read on another
thread can meet the tables in between, where they lack events that never fell.
So each read of a state, and the opening's read of the things, compares the
leader's order before and after. Where another writer's event got its place in
between while events waited, the read is made again. That holds for a thing with
`Confirm::OnCommit` too, whose events wait for their place as well. The function
gets only a state that is whole.

The wait for the order has no timeout. The write can still stand after any
timeout, so an answer at the timeout would be wrong either way
(`a-records-write-stands-once-the-stores-order-puts-it-first@ec2309000ca2`: a
submission waits, and says why). It runs in a task of its own and holds no
queue. `Queues::waiting()` shows it, a stop ends it, and a caller with a limit
of its own drops its future.

In both cases one task follows the store's log from the opening. For each event
of another writer that has its place in the order, once the tables hold it, weir
asks `Records::stored` for its thing and queues `Message::Stored`. So a
submission that another host wrote wakes this host's queue. One that came
while the tool was down is in the state that the start's news is decided on.

The same task gives the feed. A tool tells its own readers of a change only once
it stands, so `Queues::feed()` gives each `Stood` event, the host's own and other
writers', in the order that they stood:

| An event | Is given |
|---|---|
| of this host, of an `OnCommit` thing | once it is in the log |
| of this host, of an `OnSync` thing | once it has its place in the order, where `applied` says yes |
| of another writer | once it has its place in the order, where `applied` says yes |

The follower wakes on the leader's own state, so no tool polls. An event that
gets another number is given once. One that fell is never given. Events that one
look finds together are given in the log's order. A reader takes the feed first
and then reads the tables, so it misses nothing.

- Not taken: hold the queue of a thing from each commit until the order. The
  next decision would wait for the network each time, and not only after a fall.
- Not taken: put an overtaken message back as soon as the tables pass over it.
  Its fallen events still wait for their place, and a later order could apply
  them, so the message could be decided twice and both could stand.
- Not taken: the queues give their own events to the feed as they answer. An
  event that the host wrote before a restart, or for a caller of the served
  store, would be missing.

### 4. An act with no recorded end

weir keeps no list. At `Queues::open` it reads each thing's state, asks
`Decide::unfinished`, and queues `Message::Unfinished` for each act that this
process does not run. It does so again for one thing at
`Queues::recover(thing)`, for a host that takes over the thing, and after a
commit whose answer was `Unheld`, which may have been written.

The state that this look reads can hold an act's end that waits for the order, as
one written before a restart. So the look waits for what it rests on, as any turn
with no event does. Where that end fell, the look is made again at its own place,
before every later message, and hands over each act that it had not handed over.

The function answers on the state of now: it ends the act with an event, as
where a stop was asked, or gives `retry`. On `retry` weir calls
`Acts::check` before anything else:

| `check` answers | weir does |
|---|---|
| `Happened(outcome)` | queues the end `Done(outcome)` and does not run the act |
| `NotDone` | runs the act |
| `Unknown(why)`, or it times out | queues the end `Unknown`; the function reports it to a person |

An act whose repeat changes nothing answers `NotDone` with no read. Where
events stand `OnSync`, a retry first waits for `settled` and runs only where
the state still holds the act as unfinished. A retry after a timeout first
waits until the earlier run has wholly ended.

An end is recorded by a turn like any other. Where that turn fails, weir
queues the end again after 1 second, then twice as long each time, at most a
minute, and `waiting()` gives the words of why. The act counts as running
until then. After `Unheld`, weir first reads whether the state still holds the
act as unfinished, so no end is written twice.

At `Queues::open` weir also queues `News` for each of `Records::things`,
after its unfinished acts. News that came before the stop is lost with the
process, and this one stands for all of it. News has no content. Where a
decision needs the fact, the function gives a `read`, and its outcome comes
back and is written as an event. News that waits takes in later news. A `read`
asked for while one of its id runs is run once more after it, so a change
during a read is not missed.

### 5. What is limited

| Limited | By |
|---|---|
| Acts that name a limit | `Limit::new(name, count)`, shared by every queue of the tool that is given it |
| Each run and each check of an act | its timeout, counted from its start |
| Core calls | the bound of the blocking pool, which the tool gives today |

| Not limited |
|---|
| how many things have a queue, and how many messages wait |
| how many turns run side by side |
| acts that name no limit |

An act names a limit only where it uses something scarce: an agent, a run of
checks, or a service that rations its calls. A limit of one makes acts take
turns, as those that change one clone must. A check takes no permit, since the
agent that it looks for can hold the last one. While an act waits for its permit
its queue goes on. A permit comes back at the act's end, or later where the run
kept it for an agent that it started. `Limit::take` counts, at a start, a
worker that outlived the last process, past the count too.

At a timeout weir sets the act's halt and gives the run 7 more seconds, the
time that a child has to end (weir-bounded's `GRACE` and `KILLED_FOR`). What
it answers then is `late`, since a push can have moved its branch as the
timeout came.

- Not taken: tokio's `Semaphore`. It cannot count past its limit.

### 6. A stop

A stop of the resident, or of the scope that the queues were given:

1. The turn that has begun ends, with its commit. No other begins.
2. Each request that waits is answered `Stopped`. The caller got no yes.
3. Each act under way gets its halt and at most 7 seconds to return. Its end
   is not written, so the next start finds it unfinished and checks it.
4. An act that waits for its permit, or for its event to stand, does not run.
5. What a run left alive on purpose, such as an agent, lives on.

The stop's bound stays the tool's. A kill leaves the same as a stop, but for
the turn, which can end before or after its commit.

### 7. The kit and the restart cases

`FakeActs`, in the kit, scripts each act by its id: `reply(outcome)`,
`.after(time)`, `panic(words)`, or `hold()` until the test lets it go, and
whether the effect takes place at the start of the run or at its reply. It
keeps the runs made and the effects done, and answers `check` from them. Slow
is a time inside the timeout, late one past it or a held reply let go after
another message. The queues are weir-resident's own, on the kit's tasks and
clock. `Kit::queues` opens them so that a test can wait until they are idle,
and kill them at a `StopPoint`: every task drops where it is.

`weir-testing` depends on `weir-resident` with `kit`, and a tool takes it as a
dev-dependency. A tool gives a `RestartScenario`: its `Decide`, `Records` and
`Acts` over its own fakes of the outside, how its stores open, one request
that begins an act, one change of the outside, the effects done so far, and
what of its state to compare. `restart_cases(new)` first runs a fresh scenario
with no stop, then each case on another fresh one:

| `StopPoint` | Killed when | Checked at the kill | After the start |
|---|---|---|---|
| `BeforeCommit` | the function answered, nothing is committed | the caller has no yes, no event, no effect | the caller asks again |
| `BeforeRun` | the begin event is committed | no effect | the act runs |
| `BeforeEndCommit` | the act ran | one effect, no end in the store | `check` finds it, no second effect |
| `BeforeNews` | news waits | no read | the start's news makes the read |

The helper shuts the store and opens it again from its folder. Each case ends
once the queues are idle, with the same compared state as the first run and no
effect done twice.

Two property tests draw the order. `any_order_of_acts_and_kills` runs on the kit's
store, which has no backend, and draws slow, failed and late acts and kills.
`any_order_of_events_pushes_and_restarts` draws, from a seed, requests, news,
another host's events, pushes that the object takes late, loses or leaves with no
answer, and restarts. Its object is a sync backend in the test's own process, so it
needs no socket and runs on the paused clock. A plain model, with no task and no
clock, reads what was noted and says what must hold. A failure gives its seed.
`a_later_request_as_another_writers_event_arrives` holds the same on two threads
and a real clock.

- Not taken: the cases in the kit. Several crates' tests take them, so they
  are a crate that only tests take. The kit itself stays the feature that its
  own accepted decision made it.
- Not taken: a counter of runs in place of effects. A harmless repeat would
  fail, though the claim allows it.

## Risks / Trade-offs

- [Core calls that fill the blocking pool hold every turn] → the pool's bound
  is the tool's, 512 and 256 today, and a call that waits belongs in async
  code or in a child. To run turns off the pool would depart from the claim on
  the synchronous core, so this design does not.
- [A function that blocks holds its thing's queue] → it is not async and gets
  no halt, no tasks and no store.
- [`unfinished` misses an act, so a restart loses it] → the case `BeforeRun`
  fails for that tool.
- [`applied` that always says yes hides another writer's event] → each tool that
  chooses `OnSync` tests one such event; weir's own test holds the queue's part.
- [An `applied` that reads only the last write says no once a later one came] →
  its doc asks for an answer that a later event does not change.
- [An equal event written later holds `settled` longer] → never shorter, and an
  event with an id has no equal.
