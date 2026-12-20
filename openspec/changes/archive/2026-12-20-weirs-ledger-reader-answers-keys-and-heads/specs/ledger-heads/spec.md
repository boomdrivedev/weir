## ADDED Requirements

### Requirement: A tool reads the last head that its copy took

weir SHALL give a tool the last head that an open ledger copy took, read from the copy's folder as a take reads it: its size, its root and its note as the cloud signed it, or none where the copy has taken no head. A kept head that does not read SHALL fail the read, naming its file, and SHALL never be read as no head. A store that is not a ledger copy whose backend is the cloud's object SHALL be refused, naming it.

#### Scenario: The head that a copy took
- **WHEN** the copy takes the head at size 4 from the fake cloud, and a tool reads its last head
- **THEN** the last head is the head at size 4, with its root and its note as the fake cloud signed it

#### Scenario: A copy that has taken no head
- **WHEN** a copy synced with the fake cloud has taken no head, and a tool reads its last head
- **THEN** the answer is that the copy has taken no head

#### Scenario: A kept head that does not read
- **WHEN** the copy's kept head holds a note that is no checkpoint, and a tool reads its last head
- **THEN** the read fails, naming the file

#### Scenario: A store that is not a ledger copy
- **WHEN** a tool reads the last head of a store of a drive
- **THEN** the read is refused, naming the store

### Requirement: A tool reads the copy's events under the last head that it took

With the last head taken, weir SHALL give each of the copy's synced events up to the head's size, in the log's order, each with its number, its parent's number, its name, its arguments, and the client and session that wrote it. It SHALL leave out each event kept on the client alone and each of the host's own that waits. Where those events do not give the head's root at its size, weir SHALL refuse, naming the head.

#### Scenario: The events under the head
- **WHEN** the fake cloud writes 250 events, and the copy pulls them and takes the head at size 250
- **THEN** the read gives the head at size 250 and all 250 events in the log's order, each with the number, parent, name, arguments, client and session that the fake cloud gave it

#### Scenario: An event of the host's own under no head
- **WHEN** the copy took the head at size 3 over the object's events 1 to 3, and holds an event of its own that waits to go
- **THEN** the read gives the object's three events and not the host's own

#### Scenario: A kept head that the copy's events do not give
- **WHEN** the copy's kept head is a note of the copy's origin at size 2 whose root the copy's first 2 events do not give
- **THEN** the read is refused, naming the head at size 2 and the root that the events do not give
