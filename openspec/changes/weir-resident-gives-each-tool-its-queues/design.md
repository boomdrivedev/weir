# Design

## Context

See proposal.md for why. The claims that this design rests on:

- `weir-resident-gives-each-tool-its-queues-and-runs-its-acts@b5a1fe513521`:
  what weir does and what the tool gives.
- `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`: what a turn may do.
- `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@5215e8e4ac61`:
  one function takes the state and one message, and makes no call that waits.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`:
  a look before a repeat, and an end that is written until it is recorded.
- `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate@1e0c7dab7153`:
  a task with an `mpsc` inbox, on the one tracker and tree of tokens.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`:
  a stop ends each wait through weir-bounded's halt.
- `weir-residents-kit-makes-a-unit-test-the-easy-test@370ebe06a494` and
  `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`: the kit.

What shapes the approach:

- `Tasks` gives scopes, whose stop sets the halt of each of their core
  calls and reaches no other scope. `Tasks::core` runs on a blocking pool
  that has a bound.
- `OpenStore::commit` writes events all or none, takes turns with each other
  commit to the store, and returns once the leader holds them on disk and
  the session's tables, which a tool reads, hold them. It can fail as
  `Unheld`, where the events may be written all the same.
- An event that waits for the cloud can get a later number, so a number does
  not name it. The leader's sync state lists the events that wait, in order.
- The two tools that have queues differ in one thing. One acts once its
  event is on its host. The other acts, and answers, only once the store's
  order holds the event.

## Goals / Non-Goals

**Goals:**

- A tool writes a pure function and its calls. It cannot write an act with
  no limit, a call in a turn's place, or a repeat with no look: the types ask
  for each.
- weir keeps nothing that the store does not give but what runs now. What
  runs is lost with the process, and the store names it.

**Non-Goals:**

- The move of any tool onto the module, and the socket, which a tool's asks
  come through.
- The order in which acts get their places. A tool that ranks its work
  decides in its function which act begins next, and uses a room as a bound.
- A timer. A tool that wants to be asked later makes the ask later, or
  begins an act that sleeps.
- A subscription that brings another host's events to a queue. A tool
  follows its rows with the wait that weir has, and asks its queue.

## Decisions

### 1. Two traits: one decides, one calls

The public module `queues` holds:

```rust
pub trait Decides: Send + Sync + 'static {
    type Thing: Clone + Eq + Hash + Display + Send + Sync + 'static;
    type State;
    type Ask: Send + 'static;
    type Refusal: Display + Send + 'static;
    type Call: Clone + Send + Sync + 'static;
    type Outcome: Clone + Send + Sync + 'static;

    /// Each thing that has an act with no end.
    fn things(&self, store: &Store) -> Result<Vec<Self::Thing>, String>;
    fn state(&self, store: &Store, thing: &Self::Thing) -> Result<Self::State, String>;
    /// Each act that the state holds as begun with no end.
    fn unended(&self, state: &Self::State) -> Vec<Act<Self::Call>>;
    fn decide(&self, state: &Self::State, message: &Message<Self>)
        -> Result<Decision<Self::Call>, Self::Refusal>;
}

pub trait Calls<D: Decides>: Send + Sync + 'static {
    fn call(&self, thing: &D::Thing, act: &Act<D::Call>, doing: Doing)
        -> impl Future<Output = D::Outcome> + Send;
    fn look(&self, thing: &D::Thing, act: &Act<D::Call>, doing: Doing)
        -> impl Future<Output = Found<D::Outcome>> + Send;
}

pub enum Message<D> { Ask(D::Ask), Ended { act, end: End<D::Outcome> }, Left(act) }
pub enum End<O> {
    Done(O),
    AtLimit { within: Duration, answered: Option<O>, runs_on: bool },
    Panicked(String),
    Unread(String),
    NotBegun,
}
pub enum Found<O> { Happened(O), NotDone, Unread(String) }
```

`Queues::open(store: Arc<OpenStore>, decides, calls, tasks: &Tasks)` gives
the queues of one open store. A tool with a store for each drive opens
queues for each, so no drive waits for another. `Queues` is a handle that
clones.

`state` reads the store at each turn, and weir keeps no copy. After a
restart, and after the cloud brings another host's events, the next turn
reads what the events give. `unended` is the one answer to "which acts have
no end", used at the opening, before a begin and before a call.

The traits are two so that the kit can fake the calls and keep the tool's
own function.

- Not taken: weir folds events into a state in memory. The tables already
  hold what the events give, and a second fold can differ from them.
- Not taken: one trait. A test of the function would have to write calls.

### 2. A decision ties each act to its event

`Decision` is built by its methods:

| method | what it asks |
|---|---|
| `write(event)` | the event |
| `begin(event, act)` | the event, and the act that it begins |
| `again(act)` | a look at an act that has no end, then its call where it did not happen |
| `read(act)` | an act that changes nothing, with no event |

`Act::new(id, limit, call)` takes the limit, a `Duration`, as a child call
does. Long work names a long limit, and a limit past the clock's end never
comes. `Act::in_room(&room)` and `Act::once_settled()` add the rest. The id
is the tool's, and the act's event holds it.

The asker gets `Written`, the events of the decision. A number that the
decision gave a submission is in its event, so weir has no type for a
tool's answer.

- Not taken: acts read from the change of the state across a commit. Another
  host's act that the sync brought in between would look like this one's.

### 3. One task for each thing that has work

A mutex holds a map from each thing to its `mpsc` sender and the acts that
run for it. `Queues::ask` puts the message in the inbox as it is called, and
gives `Asked`, a future of the answer: a caller that drops it has asked all
the same. The first message starts the thing's task on a scope of the
resident's tasks. The task ends once its inbox is empty and takes its entry
out under the same mutex, so no message falls between. No turn holds the
mutex. The inbox has no bound, since a bound would hold the asker.

A turn is: read the state, call `decide`, check its acts' ids, commit,
answer, start the acts. The read and the function run in the queue's own
task, under `catch_unwind`, not on the blocking pool. This is narrower than
`a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd`, whose
core calls do git and file work: a decision does neither. On the pool, acts
that fill its bound with long core calls would hold every queue, which is
the fault that this change ends.

`AskError` says why an ask got no `Written`: `Refused`, `Unread`,
`Panicked`, `Runs { act }`, `Unwritten(CommitError)` or `Stopped`.

### 4. An act's task

The task runs in a scope of its own under the queues' scope, and in order:

1. waits for its earlier call's scope to end, where it is a repeat;
2. waits for `OpenStore::settled`, where the act asks for it (decision 7);
3. waits for a place, where the act names a room;
4. reads the state, and gives `End::NotBegun` where an event begins the act
   and `unended` does not hold it;
5. for a repeat, calls `look`, to the act's limit;
6. calls `call`, to the act's limit;
7. puts the end in the queue.

`Doing` gives a call its scope's `Tasks`, a `Halt` and its `Place`. At the
limit weir cancels the scope, which sets the halt of the call and of each
of its core calls, and polls the call for at most `RETURNS_WITHIN`, 7
seconds: weir-bounded's `GRACE` and `KILLED_FOR`, the time that a child has
to end. What the call answers then goes into the end, since a push can have
moved its branch as the limit came
(`a-landing-stands-once-the-branch-holds-its-work@8c157cedb936`). A panic is
caught in the same poll.

Waits 1 to 3 have no limit of their own. Each has a holder that has one, or
waits for the cloud, a stop ends each, and decision 6 shows each.

- Not taken: a drop of the call at the limit, as `grouped` does. It kills a
  child with no grace, and loses an answer that is on its way.

### 5. Rooms

`Room::new(name, limit)` is a count and a `Notify`, shared by its clones, so
one room can bound the acts of each drive's queues
(`workers-within-their-tools-limit@205585d82c6b`). `Place` gives itself back
as it drops. `Doing::keep_place` hands it to the call, for a worker that
outlives the act. `Room::take` gives a place at once, past the limit too,
for the workers that a tool finds as it starts.

- Not taken: tokio's `Semaphore`. It cannot hold more than its limit, which
  is so after a restart with a lower limit.

### 6. Ends, and acts with no end

An end is a message. Where its turn fails, whether the state did not read,
the function refused or panicked, or the commit failed, weir keeps it and
puts it back in the inbox after 1 second, then twice as long each time, at
most `wait::BACKSTOP`. The other messages go on. The act counts as running
until its end is written, so nothing hands it back or repeats it. After
`CommitError::Unheld`, weir reads the state first, and drops the message
where `unended` no longer holds the act. An end that comes for the first
time is always given, since what it says happened must be recorded.

`Message::Left` is an act that the state holds as begun with no end and that
does not run here. weir puts one in for each at `Queues::open`, at
`Queues::take_up(thing)`, for a host that takes over the lead of a thing,
and after an ask's commit fails as `Unheld`. It is tried as an end is. The
function answers it with an event that ends the act, or with `again`, on the
state of now: an ask to stop may have come first. An act whose repeat
changes nothing answers `NotDone` from `look`, with no read.

`again` always looks, so the same holds for an act that ended at its limit.

`Queues::waits()` gives each act that waits as `Waiting { thing, act, why }`,
where `why` is `Room(name)`, `Settling`, `EarlierCall` or `Unrecorded(words)`.

- Not taken: weir looks at each act by itself as the queues open. The
  function would not see that the act was left, and could not end it.

### 7. Settled events

`OpenStore::settled()` reads the leader's sync state. It keeps the name and
arguments of the last event that waits, and returns once none that waits is
equal to it. The leader keeps the events that wait in order, through each
new numbering, so those before it are settled too. An equal event that comes
later holds the wait longer and never ends it early; an act's event holds
the act's id, so none equals it. With no backend it returns at once. The
word is that of `store-serving`'s settled number.

An asker that answers its client only once its write stands awaits it after
`Written`, and then reads its tables, since the order may have put another
host's event first
(`a-records-write-stands-once-the-stores-order-puts-it-first@ec2309000ca2`).
Step 4 of decision 4 is the same read for an act.

- Not taken: an option of the ask. The wait is the asker's, never the turn's.

### 8. A stop

The queues take a scope of the resident's tasks. At its token a queue's task
ends its turn, answers each ask left as `Stopped`, and ends. An act's task
sets the halt, polls the call for at most `RETURNS_WITHIN`, and puts in no
end. The next opening hands the act back. The stop's bound is the tool's,
as before.

### 9. The kit

`kit::queues`, under the feature `kit`:

- `Outside<D>` implements `Calls<D>`. `Outside::plan(id, Plan)` says how a
  call goes: `Plan::answers(outcome)`, `Plan::panics(words)` or
  `Plan::held()`, with `after(Duration)`, `at_once()`, for a call that takes
  effect as it begins rather than as it answers, and `unreadable(words)`,
  for its look. `Outside::begun(id)` waits for the call, `answer(id, outcome)`
  lets a held one go, and `calls()` and `done()` give what was made and what
  took effect. A call with no plan panics and fails the test through the
  kit's watch.
- `Kit::queues(store, || decides, &outside)` gives `Running<D>`, which
  derefs to `Queues<D, Outside<D>>`. `Running::restart()` cancels a
  crate-private token that drops each task of the queues where it is, with
  no turn finished and no grace, makes the deciding function anew, and opens
  the queues on the same open store. What the store took stays, as after a
  kill, and its own opening has tests of its own.

A planned time passes on the paused clock. The fake honors a halt only as
its plan says, so a late call is one whose `after` is past the limit.

### 10. Where the code lies

`src/queues/` holds `mod.rs` (the traits, `Queues`, `Asked`), `decision.rs`,
`turn.rs` (a thing's task), `act.rs` and `room.rs`. The kit's part is
`src/kit/queues.rs`. Tests lie in `src/tests/queues/`, a file for each part,
under the feature `kit`, with a store of their own whose events begin and
end acts. Fields for tests alone, as `OpenStore::after_try` is, turn a
commit's answer into `Unheld` once it is written.

## Risks / Trade-offs

- [A function that makes a call that waits holds its queue, and a thread of
  the runtime] → `decide` is not async, gets no halt and no tasks, and its
  doc names the rule. No check in the gate looks for it.
- [A tool's `unended` that misses an act loses the act at a restart] →
  weir makes no call for an act that its state does not hold, so a tool's
  first test of the act fails with `NotBegun`.
- [An act whose begin event is never settled waits for ever while the cloud
  is out of reach] → `waits` shows it, and a stop ends it. The act asked for
  that order.
- [A `Left` that the function answers with neither an end nor `again` stays
  open] → the doc of `Message::Left` says so. The next opening hands it back.
- [An end that the function always refuses is tried once a minute] → `waits`
  gives its words, and no outcome is lost.
