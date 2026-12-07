## ADDED Requirements

### Requirement: A store's ask for its token ends at the store's shut

Each ask for a store's sync token SHALL run on the store's runtime as a future, not as a blocking task, and SHALL be given the store's halt, so that the store's shut ends an ask in flight at once.

#### Scenario: A store shut during its token's ask
- **WHEN** a store's token source holds each ask until the halt it is given is set, and the store shuts during its first ask
- **THEN** the ask ends within a second of the shut, and no upgrade reaches the server
