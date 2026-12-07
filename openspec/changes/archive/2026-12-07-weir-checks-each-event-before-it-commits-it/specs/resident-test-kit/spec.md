## MODIFIED Requirements

### Requirement: A kit opens a store for its test

A kit SHALL open a store of the schema that the test gives, with the store as the cloud speaks it that the test gives beside it, in the kit's state folder, for the drive `local`, through the same opening that a tool takes. The store SHALL never sync, and SHALL shut at the kit's end.

#### Scenario: A test store and a wait on it
- **WHEN** a kit's test opens a store, waits until the note `n1` is written, and commits the event that writes it
- **THEN** the wait returns, and no network is reached
