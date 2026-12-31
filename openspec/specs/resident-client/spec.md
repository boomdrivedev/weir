# resident-client Specification

## Purpose
How a command of a tool asks the tool's resident over the resident's socket, and what it does where the resident ends before it has answered.

## Requirements

### Requirement: A read whose resident ends is asked once more

Where a resident ends before its answer to a read does, weir's client SHALL ask the read once more, from its start, and SHALL give the lines of the second answer alone. Where that answer is cut short too, the client SHALL say that the resident ended, and ask no third time. A resident that does not answer in time SHALL NOT be asked again.

#### Scenario: A resident that ends in the middle
- **WHEN** a client reads the events after 0, its resident ends after the first of two, and the next resident answers
- **THEN** the client gets each of the two events once

#### Scenario: Two residents that end
- **WHEN** the resident ends in the middle of a read, and the next one does too
- **THEN** the read fails, saying that the resident ended, and no third ask is made

### Requirement: A client waits for the next resident and starts none

A client that saw its resident end, or that is told that its store is not served, SHALL wait for the next one, for the time that its tool gives, and for that resident to serve the store that the ask names. A client that finds no resident at its first ask SHALL say so at once. weir's client SHALL start no resident.

#### Scenario: A next resident that comes later
- **WHEN** a resident ends in the middle of a read, and the next one listens a moment later and opens its store after that
- **THEN** the client gets the next one's answer

#### Scenario: A store that an ending resident has shut
- **WHEN** a client's first read is refused as `unserved`, and the next resident serves the store a moment later
- **THEN** the client gets the next one's answer

#### Scenario: No resident
- **WHEN** a client asks, and no resident answers on the socket
- **THEN** it says at once that none answers

### Requirement: A next resident of another version is asked only where it can be

Where the next resident's hello gives an older version than that of the one that ended, weir's client SHALL ask nothing of it, and SHALL name both versions and say to update the service. Where it gives another version of the tool's protocol or of weir's asks, the client SHALL ask nothing of it and name both versions. It SHALL ask any other.

#### Scenario: An older next resident
- **WHEN** a resident of `1.3.0` ends in the middle of a read, and the next one is of `1.2.0`
- **THEN** the client fails, naming both versions, and has not asked the read again

#### Scenario: A newer next resident
- **WHEN** a resident of `1.3.0` ends in the middle of a read, and the next one is of `1.4.0` and speaks the same lines
- **THEN** the client gets the next one's answer

### Requirement: A commit is never asked as a read

weir's client SHALL refuse a `commit` that a tool asks as a read, and ask nothing, since a read can be asked twice.

#### Scenario: A commit given as a read
- **WHEN** a tool reads with an ask whose `op` is `commit`
- **THEN** the client refuses it, and no resident gets it

### Requirement: A commit whose resident ended is looked for by its events' ids

Where a resident ends before it answers a commit, weir's client SHALL look in the store for the ids that the commit's events hold. Where the store holds them, the client SHALL give their numbers and send nothing. Where it holds none, the client SHALL send the commit onto the last event of that look, or onto the one that the caller named. Where the store has moved since, the client SHALL look again first.

#### Scenario: Events that the store took
- **WHEN** a resident writes a commit's two events and ends before it answers
- **THEN** the client gives the two numbers, and has sent the commit once

#### Scenario: Events that the store did not take
- **WHEN** a resident ends before it writes a commit, and the store's last event is 1
- **THEN** the client sends the commit once more, with `last` 1

#### Scenario: A store that moved after the look
- **WHEN** the look finds none of the events, and the store refuses the commit as `moved`
- **THEN** the client looks again before it sends anything

### Requirement: An event of the commit is known by all of it

weir's client SHALL take an event of the store for the commit's only where its id, its name and its arguments are the commit's. Where another event holds one of the ids, the client SHALL send nothing and say that it is not known whether the events are written.

#### Scenario: Another event with the id
- **WHEN** a resident ends before it answers a commit of the note `n2`, and the store holds another event with the id `n2`
- **THEN** the client gives no number and sends nothing more

### Requirement: A commit that cannot be known is said so

Where the store may hold a commit's events or take them still, weir's client SHALL say that this is not known, and never that the commit is refused: where its resident ended or was late, where it is refused as `unheld` or `stopped`, or as `unserved` with no next resident that serves the store, or where its answer does not read. On any other failure the store SHALL hold none of them. A tool SHALL be able to look for a commit's events later.

#### Scenario: A leader that did not say in time
- **WHEN** a resident refuses a commit as `unheld`, at the first send or at one after a look
- **THEN** the client says that it is not known whether the events are written, and sends nothing more

#### Scenario: No next resident
- **WHEN** a resident ends before it answers a commit, and no next one comes in time
- **THEN** the client says that it is not known whether the events are written

### Requirement: Each event of a commit holds an id of its own

weir's client SHALL send no commit of which an event holds no id, or the id of another of its events.

#### Scenario: An event with no id
- **WHEN** a tool commits two events, and the second holds no id
- **THEN** the client refuses the commit, naming the event 2, and asks nothing

### Requirement: A tool's own change is asked one time

A tool SHALL be able to ask an ask of its own that can change something through weir's client, which SHALL ask it one time and say where the resident ended before it had answered.

#### Scenario: A change whose resident ends
- **WHEN** a tool asks for a change of its own, and the resident ends before it answers
- **THEN** the client says that the resident ended, and has asked one time
