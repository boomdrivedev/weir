# resident-queues Specification

## Purpose
The queue that a resident has for each thing that it decides on, such as a place or a branch, and the acts, the calls to the outside, that run beside it. A tool gives one function that decides and the acts. weir takes the messages, writes the events, runs each act to its timeout, and recovers each act that has no recorded end.

## Requirements

### Requirement: A deciding function needs no runtime and no database

weir SHALL give the types that a deciding function takes and answers in a crate with no dependency, so that a tool's deciding crate and its tests build with no async runtime, network client, git binding or database binding.

#### Scenario: A decision tested alone
- **WHEN** a test hands a deciding function a state and a request, with the types' crate alone
- **THEN** it reads the events and the acts of the decision, with no runtime

#### Scenario: No package
- **WHEN** a test reads the manifest of the types' crate
- **THEN** it finds no dependency

### Requirement: Each thing has one queue that takes one message at a time

weir SHALL decide the messages of one thing one at a time, in the order that they came, each on the state that the store gives with every earlier decision's events. Queues of different things SHALL run side by side, with no limit on their number.

#### Scenario: Many requests of one thing at once
- **WHEN** four tasks each make 5 requests of one thing, and each decision writes one more than the count in the state
- **THEN** the count in the store is 20

#### Scenario: Two things side by side
- **WHEN** the decision of the thing `a` ends only once the decision of the thing `b` has run
- **THEN** both requests are answered

### Requirement: A decision's events are written before anything follows

weir SHALL write the events of a decision as one commit, unchanged and in order, before it answers the caller or runs an act. weir SHALL write no event of its own. Where the function refuses, or the commit fails, weir SHALL give the caller the words of why, write nothing and run no act.

#### Scenario: A request that is answered
- **WHEN** a decision gives two events
- **THEN** the caller gets the two events, and the store holds those two and no other

#### Scenario: A request that is refused
- **WHEN** the function refuses a request
- **THEN** the caller gets the refusal, and the store holds no new event

#### Scenario: A commit that fails
- **WHEN** a decision begins an act with an event that does not fit the store
- **THEN** the caller gets the store's words, the store holds no new event, and the act does not run

### Requirement: Events for the host's own store are written first

Where a decision also gives events for the host's own store, weir SHALL write those first and the thing's own store last. Only the last commit SHALL make the decision count: where it fails, weir SHALL give the caller the store's words and run no act.

#### Scenario: A decision for both stores
- **WHEN** a decision gives an event for the host's store and one that begins an act
- **THEN** both stores hold their event when the act runs

#### Scenario: The thing's own store refuses
- **WHEN** the host's store takes its event and the thing's own store refuses its own
- **THEN** the caller gets the store's words, and the act does not run

### Requirement: No request ends its thing's queue

A panic of the function, or a state that does not read, SHALL fail that request alone, with its words, and the queue SHALL take its next message. A request whose caller leaves SHALL be decided all the same.

#### Scenario: A decision that panics
- **WHEN** a decision panics with the words `no such door`, and another request follows
- **THEN** the first caller gets `no such door`, and the second request is decided

#### Scenario: A caller that leaves
- **WHEN** a caller drops its request before the request's turn
- **THEN** the request is decided, and its events are in the store

### Requirement: An act runs beside its queue

weir SHALL run each act in a task of its own, after the event that begins it is written. The queue SHALL take its next message while the act runs.

#### Scenario: A request during a slow act
- **WHEN** an act takes 20 seconds and a request of the same thing comes after one second
- **THEN** the request is answered before the act ends

### Requirement: Each act ends at its timeout

Each act SHALL have a timeout, counted on tokio's clock from the start of its run. At the timeout weir SHALL set the act's halt and give the run at most 7 seconds to return. The act's end SHALL then say that it timed out and after how long, hold what the run answered in those seconds, and say whether a part of the run still goes on.

#### Scenario: An answer that comes as the timeout passes
- **WHEN** an act has a timeout of 30 seconds and its run answers after 32
- **THEN** its end comes at 32 seconds, says that it timed out after `30s`, and holds the answer

#### Scenario: A run that ignores its halt
- **WHEN** a core call of an act with a timeout of 30 seconds never reads its halt
- **THEN** the act's end comes at 37 seconds, holds no answer, and says that a part still runs

### Requirement: Each end of an act comes back to its queue

weir SHALL hand the function each act's end as a message: the tool's outcome, a failure among them, a timeout or a panic's words. The function SHALL decide it on the state as it is then. weir SHALL hand over each end whatever was decided since the act began.

#### Scenario: A run that fails
- **WHEN** an act's run answers the tool's outcome `refused`, and another's panics with the words `no route`
- **THEN** the function gets `refused` as the end of the first and `no route` as the end of the second

#### Scenario: A withdrawal before the end
- **WHEN** a push runs, a request to withdraw its submission is decided, and the push then answers that the branch moved
- **THEN** the function gets that end on a state that holds the withdrawal, and the event that it gives for the landing is in the store

### Requirement: An end is tried until it is recorded

Where the turn of an act's end fails, weir SHALL try it again on the state of that time, after 1 second at first, then twice as long each time, at most 60 seconds, until its events are written or the resident stops. Other messages SHALL be decided in between. Where the store holds the end though its commit failed, weir SHALL NOT write it again.

#### Scenario: A store that is busy as an act ends
- **WHEN** an act ends while the store refuses each commit, and the store takes commits again after a minute
- **THEN** the end is written once, and the act ran once

#### Scenario: A write that stood though it failed
- **WHEN** the commit of an end fails as not held in time, and the store holds the end
- **THEN** the store holds one such event after the next try

### Requirement: An act with no recorded end is handed back

When queues open, weir SHALL hand the function each act that the state holds as begun with no recorded end, and SHALL NOT run it unasked. It SHALL do so for one thing where the tool asks, and after a commit whose write is unknown. It SHALL NOT hand back an act that runs in this process. Where the state held an act's end that waited for the order and that fell, weir SHALL hand that act back too, before every later message.

#### Scenario: Acts of two things after a restart
- **WHEN** a tool is killed while an act of `a` and an act of `b` run, and its queues open again
- **THEN** the function gets each act as unfinished in its own thing's queue, and neither runs before the function asks

#### Scenario: A thing that a host takes over
- **WHEN** the store holds another host's unfinished act of `a`, an act of this process runs on `a`, and the tool recovers `a`
- **THEN** the function gets the other host's act alone

#### Scenario: A commit whose write is unknown
- **WHEN** the commit that begins an act fails as not held in time, and the store holds its event
- **THEN** the caller gets the store's words, and the function gets the act as unfinished

#### Scenario: An end that falls after a restart
- **WHEN** queues open on a store whose end of an act waits for the order, and the object orders another host's event before that end
- **THEN** the function gets the act as unfinished, once, and the act comes to have one end

### Requirement: A retry checks first whether the act happened

Where the function asks for a retry of an act, weir SHALL first ask the tool whether the act happened, within the act's timeout. Where it happened, its outcome SHALL be the act's end and weir SHALL NOT run it. Where it did not, weir SHALL run it. Where the tool cannot tell or the check times out, the end SHALL be unknown, with the words of why, and weir SHALL NOT run it.

#### Scenario: An act that happened
- **WHEN** the function retries an act and the check answers its outcome
- **THEN** the act does not run, and the function gets that outcome as its end

#### Scenario: An act that did not happen
- **WHEN** the function retries an act and the check answers that it was not done
- **THEN** the act runs once

#### Scenario: An act that cannot be checked
- **WHEN** the function retries two acts, the check of the first answers that the service does not say, and the check of the second never answers
- **THEN** neither act runs, and the function gets an unknown end for each, with its words

### Requirement: No act runs twice at one time

A decision that begins an act whose id already runs, or is unfinished, SHALL be refused with that id, and nothing SHALL be written. Where the state holds an event of the thing that the cloud has not ordered, that refusal SHALL wait for it as a refusal of the function does. A retry of an act that runs SHALL start nothing, and a retry of an act that timed out SHALL wait until its earlier run has wholly ended.

#### Scenario: A second begin of one act
- **WHEN** the act `push-1` runs, and a decision begins an act `push-1`
- **THEN** the caller gets a failure that names `push-1`, the store holds no new event, and there is one run

#### Scenario: A second begin of an act whose begin stands
- **WHEN** the object holds the push of the event that begins `push-1`, a second request begins `push-1`, and the object then takes the push
- **THEN** the second caller gets the failure that names `push-1` once, only after the object has taken the push, and there is one run

#### Scenario: A second begin of an act whose begin fell
- **WHEN** a second request begins `push-1`, whose begin waits for the order, the object orders another host's event first, and the first request is then refused
- **THEN** the function gets the second request again before every later message, its caller gets the event that begins `push-1` and no failure, and the act runs once

#### Scenario: A retry while a part still runs
- **WHEN** an act timed out while a part of its run went on, and the function retries it
- **THEN** the check begins only once that part has ended

### Requirement: News wakes a queue and carries no fact

News of an outside change SHALL reach the function as a message with no content. News that waits in a queue SHALL take in all later news. When queues open, weir SHALL hand the function news once for each of the tool's things, after that thing's unfinished acts.

#### Scenario: Ten pieces of news
- **WHEN** ten pieces of news of one thing come while its queue decides a request
- **THEN** the function gets news once

#### Scenario: News at a start
- **WHEN** queues open on a store that holds the things `a` and `b`, and `a` has an unfinished act
- **THEN** the function gets news once for each, and for `a` after its unfinished act

### Requirement: A read changes nothing and needs no event

A decision SHALL be able to run an act that only reads, with no event that begins it. Its end SHALL come back as any act's does. A read whose id already runs SHALL be run once more after it ends, however often it was asked for. A restart SHALL NOT hand a read back.

#### Scenario: A fact read from outside
- **WHEN** news comes, the function gives a read, and the read's outcome gives an event
- **THEN** the store holds that event and none of the read's start

#### Scenario: A change during a read
- **WHEN** three pieces of news come one after the other while a read runs, and the function gives the same read for each
- **THEN** the read runs once more after it ends, and not a third time

### Requirement: A tool says for each thing when its events stand

A tool SHALL say for each thing whether its events stand on commit, once written on the host, or on sync, once the cloud has ordered them. On commit weir SHALL answer and act with no wait for the cloud. On sync it SHALL answer and act only once the events are ordered and the tool says that its tables applied them, and the queue SHALL go on meanwhile. On a store with no backend both SHALL be the same.

#### Scenario: Events that stand on commit
- **WHEN** the object does not answer a push, and a request begins an act of a thing whose events stand on commit
- **THEN** the caller is answered and the act runs

#### Scenario: Events that stand on sync
- **WHEN** the object holds the push of a thing whose events stand on sync, another request of the thing comes, and the object then takes the push
- **THEN** both requests are decided before the object takes the push, and only after it are the callers answered and the act run

#### Scenario: Two sorts of thing in one store
- **WHEN** one store holds a thing whose events stand on sync and one whose events stand on commit, the object holds each push, and a request of each begins an act
- **THEN** the second thing's caller is answered and its act runs, while the first thing's caller waits and its act does not run until the object takes the push

### Requirement: A decision that another writer overtook is made again

Where a thing's events stand on sync and another writer's event came first, so that the tool's tables passed over a decision's events, weir SHALL answer nobody and run no act for that decision. It SHALL hand its message to the function again, before every later message, on the state that the order left.

#### Scenario: Another writer's event comes first
- **WHEN** two requests are decided and written, and the object orders another host's event before both, so that the tables pass over both
- **THEN** the function gets both requests again in their first order on a state that holds the other host's event, each caller is answered once, with the events that stood, and each act runs once

#### Scenario: Another writer's event where events stand on commit
- **WHEN** a thing's events stand on commit, an act has begun, and the object orders another host's event before the act's
- **THEN** the act runs once, and the next decision reads a state that holds the other host's event

### Requirement: No later message goes before an overtaken one

From the moment that the tables passed over a decision of a thing until its message is back in its place, weir SHALL decide no later message of that thing, of any kind, the other writer's own event among them. The queue of another thing SHALL NOT wait for it. Where the order never comes, a stop of the queues or the shut of the store SHALL end the wait, and no caller that waits SHALL get a yes.

#### Scenario: A later request as another writer's event arrives
- **WHEN** two requests of a thing are decided and written, the object orders another host's event before both, and a third request comes as that event reaches the tables
- **THEN** the function gets the first two requests again in their order, before it gets the third request or the other host's event

#### Scenario: Later messages while the overtaken ones wait
- **WHEN** the tables have passed over two decisions of a thing whose events still wait for the order, and a request and news of that thing and a request of another thing come
- **THEN** the other thing's request is decided at once, and the function gets the later request, the news and the other host's event only after it got both overtaken requests again

#### Scenario: A stop while the overtaken ones wait
- **WHEN** the queues stop while two overtaken requests of a thing wait for the order and a third request waits behind them
- **THEN** the stop ends, and each of the three callers hears that the queues stopped

#### Scenario: A shut store while the overtaken ones wait
- **WHEN** the store shuts while two overtaken requests of a thing wait for the order and a third request waits behind them
- **THEN** no caller gets a yes, and the function gets none of the three requests again

### Requirement: A decision with no event waits for the events that it rests on

Where a thing's events stand on sync and a decision writes nothing, weir SHALL look whether the state that it was decided on holds an event of the thing that the cloud has not ordered. Where it does, the answer, the refusal and each read of the decision SHALL wait until that event is ordered. Where that event fell, weir SHALL hand the message to the function again, on the state that the order left. Where the state holds none, and no event that names no thing waits, weir SHALL wait for nothing.

#### Scenario: A refusal that rests on an event that stands
- **WHEN** the object holds the push of a request's event, a second request is refused because of that event, and the object then takes the push
- **THEN** the second caller gets the refusal only after the object has taken the push, and the function decided it once

#### Scenario: A refusal that rests on an event that fell
- **WHEN** a second request is refused because of an event that waits for the order, and the object orders another host's event first, so that the tables pass over the waiting one
- **THEN** the function gets the second request again, and its caller gets only the answer that the order's state gives

#### Scenario: An answer with no event
- **WHEN** a request is answered with no event because of an event that waits for the order, and that event falls
- **THEN** the caller gets no such answer, and the function gets the request again

#### Scenario: A read that rests on an event that waits
- **WHEN** the function gives a read on a state that holds an event that waits for the order
- **THEN** the read runs only once the object has taken that event

#### Scenario: A state with no event that waits
- **WHEN** the object answers no push, and a request of a thing with no waiting event is refused
- **THEN** the caller gets the refusal at once

### Requirement: Each turn that waits no more wakes its queue

Each turn that waits for the order no more SHALL wake its thing's queue, whatever its message was and however its wait ended: it stands, it fell, or it is given up. That SHALL hold also where later news stands for its news.

#### Scenario: Overtaken news with later news behind it
- **WHEN** the news of a start gives a read that rests on an event that waits for the order, the object orders another host's event before it, later news of the thing comes, and the object then takes the push
- **THEN** the function gets the later news and the other host's event, the read runs, and nothing waits

### Requirement: A state is read whole

As another writer's event comes first, LiveStore takes back the events that wait for the order and applies them again after it. weir SHALL hand the function no state that was read in between, whether the thing's events stand on commit or on sync. It SHALL read the state again, and hand the message to the function once.

#### Scenario: A state read as events are taken back
- **WHEN** the read of a state begins, another host's event is ordered before an event of the thing that waits, and the read gives a state that lacks the waiting event
- **THEN** the function gets the message once, on a state that holds the event

#### Scenario: A state that stands on commit read as events are taken back
- **WHEN** the same happens to a thing whose events stand on commit
- **THEN** the function gets the message once, on a state that holds the event

### Requirement: A tool has one feed of the events that stood

weir SHALL give a tool one feed of each event that stood since the tool took it, with its thing, this host's and other writers' alike, in the order they stood within each thing and store, but for an event that named no thing at first. It SHALL give each once, only once the tables hold it, and never one that waits for the order of a thing on sync or that the tables passed over. Of the host's own store, it SHALL give the events of each request that wrote there alone. The tool SHALL need no poll.

#### Scenario: Events of two writers
- **WHEN** the object takes this host's event of a thing whose events stand on sync, and then gives another host's
- **THEN** the feed gives this host's event and then the other host's, each once

#### Scenario: An event that has not stood
- **WHEN** the object holds the push of an event of a thing whose events stand on sync, and orders another host's event before it, so that the tables pass over the first
- **THEN** the feed gives the other host's event and the event of the message decided again, and never the first

#### Scenario: An event that stands on commit
- **WHEN** the object answers no push, an event of a thing whose events stand on commit is written, and the object later orders it after another host's event
- **THEN** the feed gives the event before the object takes the push, and does not give it again

#### Scenario: An event of the host's store alone
- **WHEN** a request's decision writes to the host's own store alone
- **THEN** the feed gives the event once

#### Scenario: An event that the host's leader holds late
- **WHEN** such a request fails since the host's leader did not write its event in time, and the leader writes it later
- **THEN** the feed gives the event once, after the leader holds it and before each later event of that store, also while other commits to that store wait

### Requirement: Another writer's event wakes its thing's queue

weir SHALL hand the function each event that another writer's store sent after the queues opened, as a message of the thing that the tool names for it, once the event has its place in the cloud's order and the state holds it. It SHALL hand each such event over once, and none of its own host's events.

#### Scenario: A submission from another host
- **WHEN** the object gives the store another host's event of the thing `a`
- **THEN** the function gets that event once, in the queue of `a`, on a state that holds it

#### Scenario: An event of this host
- **WHEN** a decision's event gets its place in the cloud's order
- **THEN** the function gets no message that holds it, and is told once that events of its thing got their place

### Requirement: One thing that does not read holds back no other

Where the tool's words on an event of a thing fail, weir SHALL keep that thing aside with that event and its later ones, SHALL say that it waits and why, and SHALL go on with every other thing. It SHALL try the event again after 1 second, then twice as long each time, at most 60 seconds, for each such thing on its own. Once the event reads, weir SHALL hand on the thing's events in their order, each once. The stop of the queues or the shut of the store SHALL end it.

#### Scenario: Another thing goes on
- **WHEN** an event of `x` does not read, and later events of `x` and `y` get their place
- **THEN** the feed and the function get those of `y`, the queues say that `x` waits with the words of why, and once `x` reads its events come in their order, each once

#### Scenario: Two things aside at once
- **WHEN** an event of `a` does not read, and half a second later one of `b` does not
- **THEN** each is tried again 1, 3 and 7 seconds after its own first failure, and the one that reads first goes on alone

#### Scenario: A store that shuts while a thing is aside
- **WHEN** the store shuts while a thing is aside
- **THEN** the feed ends, and nothing waits

### Requirement: An event that names no thing waits alone

Where the tool's words on an event panic before they give its thing, weir SHALL keep that event alone aside, SHALL say its number in the log, and SHALL hold back no thing for it, but for the decisions with no event that wait for its place. Once it reads, weir SHALL hand it on once, before the later events of its thing that are aside. Before weir hands on an event that was aside, it SHALL try each earlier one that names no thing yet.

#### Scenario: An own event that panics before and after its place
- **WHEN** the words on this host's event panic while it waits for the order and once it has its place, and then read
- **THEN** the queues say one wait, with the event's number and no thing, events of other things go on, and the feed gives the event once

#### Scenario: An event of a thing that is aside
- **WHEN** the words on an event panic, a later event of the same thing does not read, and then both read
- **THEN** the first is handed on before the later one, whichever was to be tried first

#### Scenario: Two events of one thing that both panic
- **WHEN** the words on two events of one thing panic, the later one is to be tried first, and then both read
- **THEN** they are handed on in their order

#### Scenario: A first event that names no thing past its place
- **WHEN** a thing is aside, the words on its next own event panic before and after its place, a second own event follows, and then all read
- **THEN** the feed gives the three in their order, each once

### Requirement: The later events of a thing that is aside are kept in memory

weir SHALL keep each later event of a thing that is aside in memory until the thing reads, with no bound on their number. A restart SHALL give them up as it does every event that no queue got, and the start's news SHALL stand for them.

#### Scenario: A thing that never reads
- **WHEN** an event of a thing never reads, later events of it get their place, and the queues stop and open again
- **THEN** the start's news of the thing stands for all of them

### Requirement: A waiting event that names no thing is waited for

Where the tool's words on an event that waits for the order panic, weir SHALL take it as one of the thing whose decision wrote it since the queues opened. Where no such decision wrote it, each decision with no event, of each thing whose events stand on sync, SHALL wait until that event has its place, and weir SHALL then hand its message to the function again, before every later message, as nobody can tell whether the event fell.

#### Scenario: An event that a decision wrote
- **WHEN** the words on a claim's event of `x` panic while it waits, a second claim of `x` is refused for it, and another host's event overtakes it
- **THEN** the state is told of the event, the second caller gets no answer before the order, the function gets the claim again, and a refusal of another thing is answered at once

#### Scenario: An event from before the opening
- **WHEN** an event from before the queues opened waits, the words on it panic, a request is answered with no event because of it, and another host's event overtakes it
- **THEN** the caller gets no answer before the order, and the function gets the request again, and then the caller gets the event that it wrote

### Requirement: The function is told which events still wait

Before each decision weir SHALL tell the state which events of the thing still wait for the cloud's order, in their order, whether the thing's events stand on commit or on sync. It SHALL name none that has its place, and none on a store with no backend. A tool that has no use for this SHALL need no code for it.

#### Scenario: A decision while an event waits
- **WHEN** the object holds the push of a thing's event, and another request of the thing comes
- **THEN** the function gets the request with a state that is told of that event, and of no event of another thing

#### Scenario: A store with no backend
- **WHEN** a request of a thing follows another on a store with no backend
- **THEN** the state is told of no event that waits

### Requirement: The function is told that its host's events got their place

Once events of a thing that this host wrote have their place in the cloud's order, weir SHALL hand the function a message of its own for it, which is not news and holds no event, with a state that is not told of them. It SHALL do so on commit and on sync alike, once for all that got their place together, also where one does not read or its thing is aside, and SHALL add none where one waits. On a store with no backend there SHALL be none.

#### Scenario: The place of one event
- **WHEN** the object takes the push of a thing's one event, on commit or on sync
- **THEN** the function gets that message of the thing once, with a state that is told of no event that waits

#### Scenario: An event that names no thing
- **WHEN** the words on an event that a decision wrote panic before and after its place
- **THEN** the function gets that message of its thing once, though the event does not read

#### Scenario: An event of the host's own store
- **WHEN** a request writes to the host's own store alone, and a later one of the thing to the thing's own store
- **THEN** the function gets that message once, for the second alone, as the host's own store waits for no order

#### Scenario: Three events at once
- **WHEN** three events of a thing get their place together, and news of the thing came before
- **THEN** the function gets that message once, and news once

### Requirement: News that waits already is not added again

Where news decided nothing and rests on events that wait for the order, and earlier news of the thing waits for each of them, weir SHALL keep the earlier news alone. Where one of the events fell, weir SHALL hand that news to the function again. The same SHALL hold of the message that the host's events got their place.

#### Scenario: Three pieces of news on one event that waits
- **WHEN** the function gets three pieces of news that decide nothing while a request's event waits for the order
- **THEN** the queues say two waits, the request's and one of news

### Requirement: An act counts only against a limit that it names

An act that names a limit SHALL run only once fewer acts than the limit hold a permit of it, whichever queues they come from. Its timeout SHALL count from its run. Its queue SHALL go on while it waits. An act that names no limit SHALL wait for none, and weir SHALL limit neither queues nor turns.

#### Scenario: A limit of two
- **WHEN** three acts of two queues name a limit of 2, and a request comes while the third waits
- **THEN** two acts run, the request is answered, and the third runs once one of the two ends

#### Scenario: Acts that name no limit
- **WHEN** 200 acts that name no limit begin
- **THEN** all 200 run at one time

### Requirement: A permit can outlast its act

A permit SHALL come back at its act's end, unless the run kept it, as for an agent that the run started. A kept permit SHALL count until the tool drops it. A tool SHALL be able to take a permit at once, past the limit too, for what already runs as the tool starts.

#### Scenario: A permit kept for an agent
- **WHEN** an act under a limit of 1 keeps its permit and ends, and another act under the limit begins
- **THEN** the second act runs only once the tool drops the permit

#### Scenario: Agents that outlived a restart
- **WHEN** a tool takes 2 permits of a limit of 1 as it starts, and an act under the limit begins
- **THEN** the act runs only once both permits are dropped

### Requirement: Queues say what waits and why

Queues SHALL give, where the tool asks, each act and each message that waits outside its turn, with its thing and why: the limit that it waits for, its events to be ordered, its earlier run to end, or a write that failed, with the words of the last failure.

#### Scenario: An act and an end that wait
- **WHEN** one act waits for the limit `agents`, and the end of another cannot be written
- **THEN** the tool gets both, with `agents` and with the store's words, and neither once the permit is free and the end is written

### Requirement: A stop leaves every act to be checked

At a stop weir SHALL let the turn that has begun finish and begin no other. It SHALL answer each request that waits that the resident stops, set the halt of each act that runs, and wait for its run to return, for at most 7 seconds. It SHALL write no end for an act that it stopped, and SHALL run no act that waits. A turn that waits for the store to hold a commit, and has decided nothing, has not begun.

#### Scenario: A stop with an act and a request
- **WHEN** a resident stops while one act runs, one waits for a limit, and a request waits for its turn
- **THEN** the caller is told of the stop, the run gets its halt, the stop returns once the run has returned, the second act never runs, and the store holds no end of either

#### Scenario: A stop during a turn
- **WHEN** a resident stops while a turn writes the event that begins an act
- **THEN** the event is in the store, and the act does not run

#### Scenario: A stop while a commit is unconfirmed
- **WHEN** the tables hold an event whose commit the leader does not confirm, a request of its thing waits for that, and the queues stop
- **THEN** the stop ends, the caller is told of the stop, and the function never gets the request

### Requirement: Any order of events, pushes and restarts comes to rest

Whatever the order of requests, news, other writers' events, late, lost and unanswered pushes, and restarts, every queue SHALL come to rest with nothing that waits. Each request SHALL be answered once, after each piece of news the function SHALL get news on a state with every event that stood before it, each event of another writer SHALL be handed over, and each act whose begin stood SHALL have one end.

#### Scenario: Any order of events, pushes and restarts
- **WHEN** a property test draws all of these from a seed, runs them on the paused clock, and compares what is left with a plain model
- **THEN** each of these holds for each seed, no message is decided while an earlier overtaken one is not back, and a failure gives its seed

### Requirement: Any order of restarts leaves each act with one end

Whatever the order of requests, slow, failed and late acts, and kills, each act that began SHALL come to have one end in the store, and its effect SHALL take place at most once.

#### Scenario: Any order of acts and kills
- **WHEN** a property test draws the requests, how each act goes and where the queues are killed, and then lets every act end
- **THEN** the store holds one end for each act that began, and the fake holds no effect twice

### Requirement: A decision is checked whole before a store takes any of it

weir SHALL check every event of a decision, those for the host's own store and those for the thing's own, before either store takes one. Where one fails, neither store SHALL hold an event of the decision, no act SHALL run, and the caller SHALL get the refusal, which names the store, the event, the field and the reason.

#### Scenario: The thing's event does not pass
- **WHEN** a decision gives an event for the host's store that passes, and one for the thing's store that holds a token and begins an act
- **THEN** the caller gets the refusal, naming the event and the field, neither store holds a new event, and the act does not run

#### Scenario: The second of two events does not pass
- **WHEN** a decision gives two events for the thing's store, and the second holds a path of the computer
- **THEN** the caller gets the refusal, naming the second event, and the store holds neither

### Requirement: A refusal of an event is an answer like any other

Where the check refuses a decision of a request, the refusal SHALL be the request's answer, and the queue SHALL take its next message. Where the state that the decision was made on holds an event that waits for the order, the refusal SHALL wait for it, as a refusal of the function does. Where the check refuses the decision of an act's end, weir SHALL try the end again, as it does any end that is not recorded.

#### Scenario: A request after a refused one
- **WHEN** the check refuses the event of a request, and another request of the thing follows
- **THEN** the first caller gets the refusal, and the second request is decided and its event is in the store

#### Scenario: A refused event that rests on an event that fell
- **WHEN** the check refuses a request's event while an event of the thing waits for the order, and the object orders another host's event first, so that the tables pass over the waiting one
- **THEN** the function gets the request again, and its caller gets one answer alone, that of the order's state

#### Scenario: An act's end with a token in its words
- **WHEN** the function answers an act's end with an event that holds a token, and later answers the same end with cleaned words
- **THEN** the queues say that the end waits, with the refusal's event and field and no token, and the cleaned end is then written once

### Requirement: An event goes to the store that speaks it

weir SHALL refuse a decision that gives an event to the one of its two stores that does not speak the event's name where the other does, and SHALL name both stores. Neither store SHALL hold an event of the decision.

#### Scenario: An event of the host's store given to the thing's
- **WHEN** a decision gives the thing's store an event that only the host's store speaks
- **THEN** the caller gets a failure that names the event and both stores, and neither store holds a new event

### Requirement: A request carries the id of its cause

A caller SHALL give each request an id, which stands for its cause and stays the same however often the caller asks, and weir SHALL hand the id to the function with the request. Each event of the request's decision SHALL hold the id, as the tool reads it back. Where one does not, or the id is empty, the turn SHALL fail with nothing written and no act run.

#### Scenario: An event with no id
- **WHEN** the function answers a request with an event that does not hold the request's id
- **THEN** the caller gets a failure that names the id, and the store holds no new event

#### Scenario: An empty id
- **WHEN** a caller makes a request with an empty id
- **THEN** it gets a failure, and the function gets no message

### Requirement: What a request starts is known by an event

Where a decision of a request runs an act or asks for a retry or a read, it SHALL also write an event to the thing's own store. Where it does not, the turn SHALL fail with nothing written and nothing started, since a repeat could not be known. A decision MAY write to the host's own store alone. The function SHALL decide a repeat of that request again, on the state, in which the tool reads that write, so it keys the write by what makes a second change nothing.

#### Scenario: A read with no event
- **WHEN** the function answers a request with a read alone
- **THEN** the caller gets a failure, and the read does not run

#### Scenario: A read with an event of the host's store alone
- **WHEN** the function answers a request with a read, or a retry, and an event for the host's own store alone
- **THEN** the caller gets a failure, neither store holds a new event, and nothing runs

#### Scenario: A request that writes to the host's store alone
- **WHEN** the function answers a request with an event for the host's own store and nothing else
- **THEN** the caller gets the event, which holds the request's id, the host's store holds it, and the thing's next turn reads it

#### Scenario: A repeat of a request that wrote to the host's store alone
- **WHEN** that request comes again with the same id, and the function writes nothing where the state holds the fact
- **THEN** the caller gets an answer with no event, and the host's store holds no new event

#### Scenario: A decision with nothing in it
- **WHEN** the function answers a request with no event and no act
- **THEN** the caller gets an answer with no event

### Requirement: A read whose write is not known to stand is asked for again

Where a decision writes events and runs a read, and its commit is not known to stand in time, weir SHALL hand the thing's news to the function, since no event begins a read and a repeat of the request starts none.

#### Scenario: A read whose write is unknown
- **WHEN** a request's decision writes an event and runs a read, and the store does not say in time that it holds the event
- **THEN** the caller gets a failure, and the function gets news of the thing

### Requirement: A request that comes again gets the first answer

Where the tables of the thing's own store applied events under a request's id, weir SHALL answer a request of that thing with that id with those events, from both stores, in the order of the first answer. It SHALL NOT hand the request to the function, write an event or start an act. That SHALL hold after a restart too.

#### Scenario: A request made twice
- **WHEN** a request begins an act, and a caller makes it again with the same id once the act has ended
- **THEN** it gets the same events, the function got the request once, the store holds no new event, and the act ran once

#### Scenario: A request for both stores made twice
- **WHEN** a request's decision wrote an event to each store, and a caller makes it again with the same id
- **THEN** it gets both events, the host's first, and neither store holds a new event

#### Scenario: A request made again after a restart
- **WHEN** a tool is stopped after a request's commit and before its answer, its queues open again, and the caller makes the request again with the same id
- **THEN** it gets the events that the store holds, and the store holds no second write of them

#### Scenario: Another id
- **WHEN** a caller makes the same request with another id
- **THEN** the function decides it

### Requirement: A repeat takes its turn after the first

A request that comes again while the first waits, or while the first's events wait for the order, SHALL take its own turn in the thing's queue. Its answer SHALL wait for what the first's answer waits for, and until the leader holds the first's events. While the leader does not hold them, weir SHALL wait longer before each look at the thing's state, up to 100 milliseconds. Where the first's events fell, the first SHALL be decided again before the repeat.

#### Scenario: Two requests with one id at once
- **WHEN** two callers make a request with the same id at one time
- **THEN** both get the same events, and the store holds them once

#### Scenario: A repeat before the leader holds the event
- **WHEN** a request fails since the leader did not write its event in time, the request comes again with the same id, and the queues stop before the leader writes the event
- **THEN** the repeat is told of the stop and not that the event stands, and one made after a restart, once the leader has written the event, gets it

#### Scenario: A repeat while the leader stalls
- **WHEN** the leader does not write a request's event for half a second, and the request comes again with the same id
- **THEN** weir looks at the thing's state no more often than its waits allow, and answers with the event once the leader holds it

#### Scenario: A leader that never holds the event
- **WHEN** the leader never writes a request's event of a thing whose events stand at their commit, the store's session lives, the request comes again, and another message of the thing follows
- **THEN** after 30 seconds the repeat fails and says that the leader did not hold the commit, and the other message has its turn

#### Scenario: A repeat while the order is open
- **WHEN** the object holds the push of a request's event, and the request comes again with the same id
- **THEN** both callers are answered only after the object takes the push, with the same events

#### Scenario: A repeat of a request that was overtaken
- **WHEN** a request and its repeat wait for the order, and the object orders another host's event before the request's
- **THEN** both callers get the events that the request wrote when it was decided again, and the store's tables hold them once

### Requirement: A request that wrote nothing is decided anew

Where a request was refused, failed, or was answered with no event, the thing's own store holds nothing under its id. weir SHALL hand a later request with that id to the function, on the state of that time.

#### Scenario: A refused request that comes again
- **WHEN** a request is refused, the state changes so that the function would take it, and the request comes again with the same id
- **THEN** the function gets it again, and the caller gets its events

#### Scenario: A request that the second store did not take
- **WHEN** the host's store takes a request's event, the thing's own store is busy, so that the caller gets its words, and the request comes again with the same id once the store is free
- **THEN** the function gets it again, the thing's store holds its event once, and a third ask gets the events of the last write

### Requirement: A request waits for the host's leader only for its own thing

Where a request's id has no event in the thing's own store, and the leader of the host's own store may lack an event that the queues wrote there for that thing, or one that waited there as the queues opened, weir SHALL decide the request only once the leader holds that event. No request SHALL wait for an event that these queues wrote there for another thing.

#### Scenario: A repeat before the host's leader holds the event
- **WHEN** a request that writes to the host's own store alone fails since the host's leader did not write its event in time, and comes again with the same id
- **THEN** the repeat is answered only once the leader holds the event, and is told of the stop where the queues stop first

#### Scenario: Queues that open while an event waits
- **WHEN** queues stop while the host's leader lacks such an event, others open on the same open stores, and the request comes to them with the same id
- **THEN** it is answered only once the leader holds the event

#### Scenario: An event of another thing waits
- **WHEN** the host's leader lacks an event of the thing `a`, and a request of the thing `b` comes
- **THEN** the request of `b` is answered while the event of `a` still waits

### Requirement: A wait for the host's leader ends

Where the leader for which a request waits so has stopped, LiveStore has shut that store by itself (resident-ends), or the leader still may lack the event after 30 seconds, the request SHALL fail with words that say so.

#### Scenario: A repeat after the host's leader stopped
- **WHEN** the host's leader stops while it lacks such an event, the request comes again, and the end of an act of the thing comes after it, in a tool that does not read the host's store for a thing's state
- **THEN** the caller gets a failure with the words of the stop, and the end is recorded

#### Scenario: A repeat after LiveStore shut the host's store
- **WHEN** LiveStore shuts the session of the host's store while such an event waits, and the request comes again
- **THEN** the caller gets a failure with the words of the closed store at once, and not after 30 seconds

#### Scenario: A leader of the host's store that never holds the event
- **WHEN** the leader of the host's store never writes such an event, that store's session lives, and the request comes again
- **THEN** after 30 seconds the caller gets a failure that says that the leader did not hold the commit in that time

### Requirement: A wait for whole tables ends

A turn waits until the tables follow the store's leader, and until they are not torn: LiveStore takes back no event that waits and, for a thing whose events stand on sync, the leader holds each event that the tables hold. Each of the two waits SHALL end after 30 seconds. A request SHALL then fail with words that say so, and weir SHALL try any other message again as it does a turn that failed.

#### Scenario: A leader that takes no event for long
- **WHEN** the leader takes no event of the host's, as while a long history comes from the cloud, the tables hold one of the thing `a`, whose events stand on sync, and a request of `a` comes
- **THEN** after 30 seconds the request fails and says that the leader did not hold the commit in that time, the look for the unfinished acts of `a` says that it waits with the same words, and both have their turn once the leader holds the event

### Requirement: The refusal of a second begin is true of the act

Where a decision begins an act that began already, the refusal's words SHALL be true both where no end of the act is recorded and where its end is recorded and waits for the order.

#### Scenario: A second begin while the act's end waits
- **WHEN** the end of `push-1` is written, the object holds its push, and a request begins `push-1` again
- **THEN** the caller's failure names `push-1` and says that its end did not stand when the request was decided, and does not say that the act has no recorded end

### Requirement: Any order of repeats does each request once

Whatever the order of requests, repeats and kills, the store SHALL hold the events of each id once, each caller that got events for one id SHALL have got the same ones, and each act SHALL have begun once.

#### Scenario: Any order of repeats and kills
- **WHEN** a property test draws requests, how often and when each comes again, and where the queues are killed, and then makes each request once more
- **THEN** each of these holds, and a failure gives the case that it drew
