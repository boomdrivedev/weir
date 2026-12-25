# Spec Delta

## ADDED Requirements

### Requirement: A tool reads a store's log with no way to write

An open store SHALL give a tool its log to read alone: the events between two numbers, by name where the tool asks, each with its number and the client that wrote it, the rows that a statement of SQL reads, and the state of its sync as it changes. A statement that would write SHALL be refused before it runs. A store whose shut has begun SHALL give no log.

#### Scenario: Events between two numbers
- **WHEN** `notes_local` holds four events, and a tool reads its log after 1 and up to 3
- **THEN** it gets the events 2 and 3

#### Scenario: A count by SQL
- **WHEN** `notes_local` holds three events, and a tool asks the log for the count of its events by SQL
- **THEN** it gets 3

#### Scenario: A statement that writes
- **WHEN** a tool gives the log a statement that inserts an event, and one that deletes the events
- **THEN** each is refused, and the log holds the events that it held

#### Scenario: The sync's state
- **WHEN** a store's object takes an event that waits to go
- **THEN** the sync's state that the tool follows moves, and holds no event that waits

#### Scenario: A store that is shut
- **WHEN** a tool shuts `notes_local` and then asks for its log
- **THEN** it gets none
