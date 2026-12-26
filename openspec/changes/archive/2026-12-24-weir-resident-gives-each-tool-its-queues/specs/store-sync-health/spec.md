# Spec Delta

## ADDED Requirements

### Requirement: A tool waits until its store's events are settled

An open store SHALL give its tool a wait that returns once each event that the store held at the call has its place in the order of the store's object, whatever number it has by then. On a store with no backend it SHALL return at once. A later event with another name or other arguments SHALL NOT hold the wait. Where the store shuts first, the wait SHALL end, saying so.

#### Scenario: Events that the object has not taken
- **WHEN** the object does not answer the push of a store's event, a tool waits until its events are settled, and the object then takes the push
- **THEN** the wait returns only once the object has given the event back

#### Scenario: An event that gets a later number
- **WHEN** a tool waits for an event to settle, and the object orders another host's event before it
- **THEN** the wait returns once the event has its place at its later number

#### Scenario: An event that comes during the wait
- **WHEN** a tool waits for one event to settle and commits another, and the object takes the first alone
- **THEN** the wait returns

#### Scenario: A store with no backend settles at once
- **WHEN** a tool commits to `notes_local` and waits until its events are settled
- **THEN** the wait returns at once

#### Scenario: A store that shuts during the wait
- **WHEN** a tool waits for an event that the object does not take, and shuts the store
- **THEN** the wait ends, saying that the store is shut
