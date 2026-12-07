## MODIFIED Requirements

### Requirement: A commit returns once the leader holds its events on disk

A commit SHALL take a tool's events in order, all or none, and SHALL return only once the store's leader holds them in its event log in the store's folder. A commit that the leader does not hold within 30 seconds SHALL fail, naming the store. Where the leader stops, each commit that waits on it and each later commit SHALL fail, naming the store and the leader's cause, without waiting out the 30 seconds, whether or not the store syncs.

#### Scenario: Events held across an end
- **WHEN** a tool commits two events to `notes_local`, shuts the store, and opens it again
- **THEN** the store holds the two events in the order of the commit

#### Scenario: A commit to a stopped leader
- **WHEN** a tool commits to a store whose leader has stopped
- **THEN** the commit fails, naming the store and the leader's cause

#### Scenario: A commit to a synced store whose leader stops
- **WHEN** a tool commits twice to `notes_<drive>`, whose backend is the cloud's object, and whose leader's materializer fails
- **THEN** each commit fails within 5 seconds, naming `notes_<drive>` and the materializer's failure
