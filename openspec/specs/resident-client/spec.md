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

A client that saw its resident end SHALL wait for the next one, for the time that its tool gives, and for that resident to serve the store that the ask names. A client that finds no resident at its first ask SHALL say so at once. weir's client SHALL start no resident.

#### Scenario: A next resident that comes later
- **WHEN** a resident ends in the middle of a read, and the next one listens a moment later and opens its store after that
- **THEN** the client gets the next one's answer

#### Scenario: No resident
- **WHEN** a client asks, and no resident answers on the socket
- **THEN** it says at once that none answers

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

### Requirement: A commit that cannot be known is said so

Where a commit's resident ended or did not answer in time, and no look tells whether the store holds its events, weir's client SHALL say that this is not known. A tool SHALL be able to look for a commit's events later. weir's client SHALL send no commit of which an event holds no id, or the id of another of its events.

#### Scenario: No next resident
- **WHEN** a resident ends before it answers a commit, and no next one comes in time
- **THEN** the client says that it is not known whether the events are written

#### Scenario: An event with no id
- **WHEN** a tool commits two events, and the second holds no id
- **THEN** the client refuses the commit, naming the event 2, and asks nothing

### Requirement: A tool's own change is asked one time

A tool SHALL be able to ask an ask of its own that can change something through weir's client, which SHALL ask it one time and say where the resident ended before it had answered.

#### Scenario: A change whose resident ends
- **WHEN** a tool asks for a change of its own, and the resident ends before it answers
- **THEN** the client says that the resident ended, and has asked one time
