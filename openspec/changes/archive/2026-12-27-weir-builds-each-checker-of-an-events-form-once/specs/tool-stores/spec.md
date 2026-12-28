# Spec Delta

## MODIFIED Requirements

### Requirement: A tool opens its store with the store as the cloud speaks it

A tool SHALL give, with its store's schema, the store as the cloud speaks it: the name `v<N>.<Name>` of each event that the cloud speaks, the store's builder of the checker of an event's version, and the field of each event that names its maker. weir SHALL check each commit to the store against it, and SHALL open no store without it.

#### Scenario: The test store as the cloud speaks it
- **WHEN** a tool opens the test store with each event name of its generated Rust as spoken and the test store's generated builder of checkers, and commits `v1.NoteWritten` with the id `note-0a1b2c3d` and the text `Milk.`
- **THEN** the store holds the note

## ADDED Requirements

### Requirement: An open store builds each event kind's checker once

An open store SHALL build the checker of an event kind at the first use of the kind, and SHALL hold it for each later use while the store is open. It SHALL build none for an event. It SHALL give its checkers to its tool, so that the tool's reads and the store's commits use the same ones. It SHALL hold nothing for a name whose checker is refused.

#### Scenario: A thousand events of three kinds, read twice
- **WHEN** a tool commits 1,000 events of three kinds to an open store in one commit, and reads each of them from the store's log twice by the store's checkers
- **THEN** three checkers were built

#### Scenario: Two open stores
- **WHEN** a tool opens two stores with one builder and commits an event of one kind to each
- **THEN** two checkers were built, one for each store

#### Scenario: A first use by many threads
- **WHEN** eight threads ask one store's checkers for one kind at the same time
- **THEN** one checker was built, and each thread has it

#### Scenario: A name of no event
- **WHEN** a tool asks a store's checkers for `v9.NoteWritten`, which the store's schema lacks
- **THEN** it is refused, saying that the schema holds no `v9.NoteWritten`, and the store holds no checker more

#### Scenario: A refusal at the commit
- **WHEN** a tool commits to an open store an event that its schema refuses, and then the same event again
- **THEN** both commits are refused with the same words, those of the check of one value
