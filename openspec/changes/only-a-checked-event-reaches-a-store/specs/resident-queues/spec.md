# Spec Delta

## ADDED Requirements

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

Where a decision of a request runs an act, asks for a retry or a read, or writes to the host's own store, it SHALL also write an event to the thing's own store. Where it does not, the turn SHALL fail with nothing written and nothing started, since a repeat of the request could not be known.

#### Scenario: A read with no event
- **WHEN** the function answers a request with a read alone
- **THEN** the caller gets a failure, and the read does not run

#### Scenario: A decision with nothing in it
- **WHEN** the function answers a request with no event and no act
- **THEN** the caller gets an answer with no event

### Requirement: A read whose write is not known to stand is asked for again

Where a decision writes events and runs a read, and its commit is not known to stand in time, weir SHALL hand the thing's news to the function, since no event begins a read and a repeat of the request starts none.

#### Scenario: A read whose write is unknown
- **WHEN** a request's decision writes an event and runs a read, and the store does not say in time that it holds the event
- **THEN** the caller gets a failure, and the function gets news of the thing

### Requirement: A request that comes again gets the first answer

Where the tool's tables applied events of a thing under a request's id, weir SHALL answer a request of that thing with that id with those events, from both stores, in the order of the first answer. It SHALL NOT hand the request to the function, write an event or start an act. That SHALL hold after a restart too.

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
