## MODIFIED Requirements

### Requirement: A store's end waits at most 5 seconds for LiveStore

The store's end SHALL wait at most 5 seconds for LiveStore to let the store's databases and its lock on the event log go. Where LiveStore's lock is still held at that bound, the end SHALL let `leader.lock` go all the same and return, and the tool's shut SHALL fail, naming the store's folder.

#### Scenario: LiveStore's lock still held at the bound
- **WHEN** a child forked while `notes_local` is open holds a copy of LiveStore's lock for more than 5 seconds after the tool shuts the store, and then starts its program and ends
- **THEN** the shut fails at 5 seconds, saying that LiveStore's lock `eventlog.db.lock` is still held and naming the store's folder, `leader.lock` is free, and a new opening of `notes_local` right after the child has ended opens the store with its note

## ADDED Requirements

### Requirement: A store's open waits at most 5 seconds for LiveStore's lock

Where LiveStore's lock `eventlog.db.lock` in the store's folder is held when a store opens, the opening SHALL wait until it is free, while `leader.lock` keeps a second leader out, at most 5 seconds, as the store's end does. Where the lock is still held at that bound, the opening SHALL let `leader.lock` go and fail, naming LiveStore's lock, how long it waited and the store's folder.

#### Scenario: A store opened while a child holds LiveStore's lock
- **WHEN** the end of `notes_local` let `leader.lock` go at its bound while a child forked while the store was open holds a copy of LiveStore's lock, the tool opens `notes_local` again, and the child then starts its program
- **THEN** the opening does not return while the child holds LiveStore's lock, and it opens the store with its note once the child has started its program

#### Scenario: LiveStore's lock still held at the open's bound
- **WHEN** a child holds a copy of LiveStore's lock in `notes_local` for more than 5 seconds after the tool opens the store
- **THEN** the opening fails at 5 seconds, saying that LiveStore's lock `eventlog.db.lock` is still held after 5 seconds and naming the store's folder, and `leader.lock` is free
