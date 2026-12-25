# Spec Delta

## ADDED Requirements

### Requirement: A tool waits until its store's events are settled

An open store SHALL give its tool a wait that returns once each event that the store held at the wait's start has its place in the order of the store's object, whatever number it has by then. On a store with no backend it SHALL return at once. It SHALL NOT wait for an event with another name or other arguments that the store takes later, and SHALL end, saying so, where the store shuts first.

#### Scenario: Events that the object has not taken
- **WHEN** a store that syncs holds an event whose push the object does not answer, a tool waits until its events are settled, and the object then takes the push
- **THEN** the wait returns only once the object's page has brought the event back

#### Scenario: An event that gets a later number
- **WHEN** a tool waits for an event of its store to settle, and the object orders another host's event before it
- **THEN** the wait returns once the store's event is in the object's order at its later number

#### Scenario: An event that comes during the wait
- **WHEN** a tool waits for one event to settle, commits another whose push the object does not answer, and the object takes the first
- **THEN** the wait returns

#### Scenario: A wait on a store with no backend
- **WHEN** a tool commits to `notes_local` and waits until its events are settled
- **THEN** the wait returns at once

#### Scenario: A wait on a store that shuts
- **WHEN** a tool waits for an event that the object does not take, and shuts the store
- **THEN** the wait ends, saying that the store is shut
