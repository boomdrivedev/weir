## ADDED Requirements

### Requirement: A tool opens its store with the store as the cloud speaks it

A tool SHALL give, with its store's schema, the store as the cloud speaks it: each version of the store's schema that the cloud speaks, the store's check of an event against its version, and the field of each event that names its maker. weir SHALL check each commit to the store against it, and SHALL open no store without it.

#### Scenario: The test store as the cloud speaks it
- **WHEN** a tool opens the test store with version 1 as spoken and the test store's generated check, and commits `v1.NoteWritten` with the id `note-0a1b2c3d` and the text `Milk.`
- **THEN** the store holds the note

## MODIFIED Requirements

### Requirement: A commit returns once the leader holds its events on disk

A commit SHALL take a tool's events in order, all or none, once each passes its checks (commit-checks), and SHALL return only once the store's leader holds them in its event log in the store's folder. A commit that the leader does not hold within 30 seconds, or that a stopped leader cannot hold, SHALL fail, naming the store and why.

#### Scenario: Events held across an end
- **WHEN** a tool commits two events to `notes_local`, shuts the store, and opens it again
- **THEN** the store holds the two events in the order of the commit

#### Scenario: A commit to a stopped leader
- **WHEN** a tool commits to a store whose leader has stopped
- **THEN** the commit fails, naming the store and the leader's cause
