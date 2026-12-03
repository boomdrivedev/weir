## ADDED Requirements

### Requirement: A store's end returns once its folder's locks are free

The store's end SHALL wait until LiveStore's lock `eventlog.db.lock` in the store's folder is free, while `leader.lock` keeps a second leader out. It SHALL then unlock `leader.lock` for each copy of its descriptor before it closes it. So the store SHALL open again at once after its end, though a child that the process forked holds a copy of either lock.

#### Scenario: A store opened again right after its end
- **WHEN** a tool commits a note to `notes_local`, shuts the store, and opens it again at once
- **THEN** the shut succeeds, and the second opening opens the store with the note

#### Scenario: A forked child holds the store's locks across its end
- **WHEN** a child forked while `notes_local` is open holds a copy of each of the store's locks, the tool shuts the store, a second child forks while the end waits, and the first child then starts its program
- **THEN** the end does not return while the first child holds LiveStore's lock, the shut succeeds once the first child starts its program, and a new opening of `notes_local` opens the store though the second child still holds a copy of `leader.lock`

### Requirement: A store's end waits at most 5 seconds for LiveStore

The store's end SHALL wait at most 5 seconds for LiveStore to let the store's databases and its lock on the event log go. Where LiveStore's lock is still held at that bound, the end SHALL let `leader.lock` go all the same and return, and the tool's shut SHALL fail, naming the store's folder.

#### Scenario: LiveStore's lock still held at the bound
- **WHEN** a child forked while `notes_local` is open holds a copy of LiveStore's lock for more than 5 seconds after the tool shuts the store
- **THEN** the shut fails at 5 seconds, saying that LiveStore's lock `eventlog.db.lock` is still held and naming the store's folder, and `leader.lock` is free
