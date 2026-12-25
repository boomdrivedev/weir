# Spec Delta

## Purpose

The queue that a resident has for each thing that it decides on, such as a place or a branch, and the acts, the calls to the outside, that run beside it. A tool gives the function that decides and the calls. weir takes the messages, writes the events, runs each act to its limit, brings each end back, and hands back after a restart each act that has none.

## ADDED Requirements

### Requirement: Each thing has one queue that takes one message at a time

weir SHALL decide the messages of one thing one at a time, in the order that they came. Each decision SHALL read the thing's state from the store, with every event that the decisions before it wrote. weir SHALL run the queues of different things side by side, with no limit on their number.

#### Scenario: Many asks of one thing at once
- **WHEN** four tasks each make 5 asks of the thing `a`, and each ask's decision writes one more than the count in the state
- **THEN** the count in the store is 20, and no two decisions of `a` ran at one time

#### Scenario: Two things side by side
- **WHEN** the decision of the thing `a` ends only once the decision of the thing `b` has run
- **THEN** both asks are answered

### Requirement: A turn writes its events before it answers

weir SHALL write the events that a decision gives as one commit, all or none, and only then answer the asker, with those events. Where the tool refuses an ask, weir SHALL write nothing and give the asker the refusal. Where the commit fails, weir SHALL start none of the decision's acts and give the asker the store's words.

#### Scenario: An ask that is answered
- **WHEN** a decision gives two events
- **THEN** the asker gets the two events, and the store holds both when it gets them

#### Scenario: An ask that the tool refuses
- **WHEN** the tool's function refuses an ask
- **THEN** the asker gets the refusal, and the store holds no new event

#### Scenario: A commit that fails
- **WHEN** a decision gives an act and an event that does not fit the store
- **THEN** the asker gets the store's words, the store holds no new event, and the act's call is not made

### Requirement: No ask ends its thing's queue

A panic of the tool's function, or a state that does not read, SHALL fail that ask alone, with the panic's words or the store's, and the queue SHALL take its next message. An ask whose asker leaves SHALL be decided all the same.

#### Scenario: A decision that panics
- **WHEN** a decision panics with the words `no such door`, and another ask of the thing follows
- **THEN** the first asker gets `no such door`, and the second ask is decided

#### Scenario: A state that does not read
- **WHEN** the tool cannot read a thing's state for one ask, and another ask follows
- **THEN** the first asker gets the words of why, and the second ask is decided

#### Scenario: An asker that leaves
- **WHEN** an asker drops its ask before the ask's turn comes
- **THEN** the ask is decided, and its events are in the store

### Requirement: An act runs beside its queue

weir SHALL run each act of a decision in a task of its own, and SHALL start it only once the event that begins it is in the store. The queue SHALL take its next message while the act runs.

#### Scenario: A slow act
- **WHEN** an act of the thing `a` takes a minute, and an ask of `a` comes after a second
- **THEN** the ask is answered with none of the rest of the minute passed

#### Scenario: An act and its event
- **WHEN** an act's call begins
- **THEN** the store's log holds the event that begins the act

### Requirement: An act that changes nothing needs no event

A decision SHALL be able to start an act that only reads, with no event that begins it. Its end SHALL come back as any act's does. weir SHALL NOT hand it back after a restart.

#### Scenario: A read
- **WHEN** a decision starts a read with no event, and the read answers
- **THEN** its outcome comes to the queue, and the store holds no event of its start

#### Scenario: A restart during a read
- **WHEN** a tool restarts while a read runs
- **THEN** nothing of the read is handed back

### Requirement: Each act ends at its limit

Each act SHALL carry a limit, on tokio's clock, that counts from the start of its call. At the limit weir SHALL set the act's halt, wait at most 7 seconds more for the call to return, and then give the act's end. That end SHALL say that the limit was reached and name it, SHALL hold what the call answered in those seconds, where it answered, and SHALL say whether a part of the call still runs.

#### Scenario: A call that heeds its halt
- **WHEN** an act with a limit of 30 seconds waits on its halt, and answers `stopped` once it is set
- **THEN** its end comes at 30 seconds, names `30s`, and holds `stopped`

#### Scenario: A call that took effect as its limit came
- **WHEN** an act reaches its limit, and its call answers 2 seconds later that the change was made
- **THEN** its end says that the limit was reached, and holds the answer that the change was made

#### Scenario: A call that ignores its halt
- **WHEN** a core call of an act with a limit of 30 seconds never reads its halt
- **THEN** the act's end comes at 37 seconds, holds no answer, and says that a part of the call still runs

### Requirement: Each end of an act comes back to its queue

weir SHALL bring the end of each act to its thing's queue as a message: the tool's outcome, a failure included, the limit reached, or the words of a panic. The tool's function SHALL decide it on the thing's state as it is when the end's turn comes. weir SHALL give each end to the function whatever was decided since the act began.

#### Scenario: A call that fails
- **WHEN** an act's call answers the tool's outcome `refused`
- **THEN** the function gets the act's end with `refused`

#### Scenario: A call that panics
- **WHEN** an act's call panics with the words `no route`
- **THEN** the function gets the act's end with `no route`, and the next ask of the thing is decided

#### Scenario: A withdrawal that comes before the end
- **WHEN** a push runs for a submission, an ask to withdraw the submission is decided, and the push then answers that the branch moved
- **THEN** the function gets that end with a state that holds the withdrawal, and the event that it gives for the landing is in the store

### Requirement: An end is tried until it is recorded

Where an end's decision fails or its commit fails, weir SHALL decide the end again on the state of that time, after 1 second at first, then twice as long each time, at most 60 seconds, until its events are written or the resident stops. The queue SHALL take other messages in between. Where the store took the events though the commit failed, weir SHALL NOT decide the end again.

#### Scenario: A store that is busy as an act ends
- **WHEN** an act ends while the store refuses each commit, and the store takes commits again after a minute
- **THEN** the end's event is written once, with no act of the tool and no second call

#### Scenario: A write that stood though it failed
- **WHEN** the commit of an end fails as not held in time, and the store then holds the end's event
- **THEN** the function does not get the end again, and the store holds one such event

### Requirement: Queues hand back each act that has no end

When a tool's queues open, weir SHALL give the tool's function each act that the store says began and has no end, one message for each, in its thing's queue, and SHALL NOT make its call. It SHALL do the same for one thing when the tool asks, and where a commit that begins an act fails with its write unknown. An act that runs in this process SHALL NOT be handed back.

#### Scenario: A restart during an act
- **WHEN** a tool ends while an act of `a` and an act of `b` run, and its queues open again
- **THEN** the function gets both acts as left with no end, each in its thing's queue, and neither call is made before the function asks for it

#### Scenario: A tool takes up one thing
- **WHEN** the store gets an event of another host that begins an act of `a`, an act of this process runs on `a`, and the tool takes up `a`
- **THEN** the function gets the other host's act alone

#### Scenario: A commit whose write is unknown
- **WHEN** the commit that begins an act fails as not held in time, and the store then holds its event
- **THEN** the asker gets the store's words, no call is made, and the function gets the act as left with no end

### Requirement: A repeat of an act looks first

Where the function asks for an act again, weir SHALL first ask the tool whether the act happened, within the act's limit. Where it happened, weir SHALL give its outcome as the act's end and make no call. Where it did not, weir SHALL make the call. Where the tool cannot tell, or the limit comes first, the act's end SHALL say so with the words of why, and weir SHALL make no call.

#### Scenario: An act that happened
- **WHEN** a push moved its branch, the tool restarted before the push's end was written, and the function asks for the push again
- **THEN** no second push is made, and the function gets the push's outcome as its end

#### Scenario: An act that did not happen
- **WHEN** a tool restarted before its push reached the remote, and the function asks for the push again
- **THEN** the push is made once

#### Scenario: An act that cannot be read
- **WHEN** the function asks for an act again, and the tool's look answers that the service does not say
- **THEN** no call is made, and the function gets an end that holds those words

### Requirement: No act runs twice at one time

Each act SHALL have an id, by which its event names it. A decision that begins an act whose id runs, or has begun with no end, SHALL be refused, with nothing written and the id named. A repeat of an act SHALL wait until no part of the act's earlier call runs, and a repeat of an act that runs SHALL start nothing.

#### Scenario: A second begin of one act
- **WHEN** the act `push-1` runs, and a decision begins an act `push-1`
- **THEN** the asker gets a failure that names `push-1`, the store holds no new event, and one call is made

#### Scenario: A repeat after a call that ignored its halt
- **WHEN** an act ended at its limit while a part of its call still ran, and the function asks for the act again
- **THEN** weir looks only once that part has ended

### Requirement: An act counts against a limit only where it names a room

A tool SHALL make a room with a name and a limit, and an act that names the room SHALL wait until fewer than the limit hold a place in it. The act's limit SHALL count only from then. An act that names no room SHALL wait for none. The queue SHALL go on while an act waits.

#### Scenario: A room of two
- **WHEN** three acts of one thing name a room of 2, and an ask comes while the third waits
- **THEN** two calls run, the ask is answered, and the third call begins as one of the two ends

#### Scenario: Acts with no room
- **WHEN** 200 acts that name no room begin
- **THEN** all 200 calls run at one time

### Requirement: A place in a room can outlast its act

An act SHALL give its place back as it ends, unless its call kept the place, as for an agent that the call started. A kept place SHALL count until the tool drops it. A tool SHALL be able to take a place, with no wait and past the limit, for what already runs when the tool starts.

#### Scenario: A place kept for an agent
- **WHEN** an act in a room of 1 keeps its place and ends, and another act that names the room begins
- **THEN** the second call begins only once the tool drops the kept place

#### Scenario: Agents that outlived a restart
- **WHEN** a tool takes 2 places in a room of 1 as it starts, and an act that names the room begins
- **THEN** the act's call begins only once both places are dropped

### Requirement: An act starts only where its beginning stands

Before the call of an act that an event begins, weir SHALL read whether the thing's state holds the act as begun with no end. An act that asks for it SHALL first wait until the event is settled. Where the state does not hold the act, weir SHALL make no call and SHALL give the function an end that says that the act did not begin.

#### Scenario: An act that waits for the cloud's order
- **WHEN** an act that waits for its event to settle begins on a store whose object does not answer the push, and the object then takes the push
- **THEN** no call is made before the object takes the push, the queue answers an ask in the meantime, and the call is made after

#### Scenario: Another host's event comes first
- **WHEN** the object orders another host's event before the event that begins an act, and with it the tool's tables pass over the act's event
- **THEN** no call is made, and the function gets an end that says that the act did not begin

#### Scenario: A store with no backend
- **WHEN** an act that waits for its event to settle begins on a store with no backend
- **THEN** its call is made with no wait

### Requirement: Queues say what waits and why

Queues SHALL give, when the tool asks, each act that waits, with its thing, its id and why it waits: a place in the room that is named, its event to settle, its earlier call to end, or an end or a handed-back act whose write failed, with the words of the last failure.

#### Scenario: What waits
- **WHEN** one act waits for a place in the room `agents`, and the end of another cannot be written
- **THEN** the tool is given both, the first with `agents` and the second with the store's words, and neither once the place is free and the store takes the end

### Requirement: A stop ends the queues and leaves each act to be looked at

A stop of the resident SHALL let each turn that has begun finish, begin no other, and fail each ask that waits, saying that the resident stops. It SHALL set the halt of each act and wait for its call to return, within the stop's bound. An act that a stop ends SHALL get no end, so that the queues hand it back when they next open.

#### Scenario: A stop with an act and an ask
- **WHEN** a resident stops while an act runs and an ask waits for its turn
- **THEN** the ask fails with the words of a stop, the act's halt is set, the stop returns once the call has returned, and the store holds no end of the act

#### Scenario: A turn that has begun
- **WHEN** a resident stops while a turn writes its events
- **THEN** the turn's asker gets its events, and none of the turn's acts is called

### Requirement: Any restart leaves each act with one end

Whatever the order of asks, slow, failed and late calls and restarts, each act that began SHALL come to have one end in the store, and SHALL take effect at most once.

#### Scenario: Any order of calls and restarts
- **WHEN** a property test draws the asks, how each call goes and where the tool restarts, and then lets every call end
- **THEN** the store holds one end for each act that began, and the fake of the outside holds each act as done at most once
