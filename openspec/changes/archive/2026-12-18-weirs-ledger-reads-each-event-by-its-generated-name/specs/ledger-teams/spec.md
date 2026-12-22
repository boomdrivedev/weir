## ADDED Requirements

### Requirement: weir names each ledger event by the generated definition

weir SHALL take the name of each ledger event that it reads from the Rust that weir's generator writes from `stores/ledger`, never from a name that it spells. weir SHALL class each event of that Rust as a team event that it reads or as an event that carries nothing for the teams, and SHALL read the copy's log for the team events alone.

#### Scenario: The reader's classes of events
- **WHEN** weir's classes of the ledger's events are held to the generated list of the ledger's event names, and to the events of version 3 of the pinned copy's `stores/ledger`
- **THEN** each name of the list is in exactly one class, no class holds a name that the list lacks, and the team events are the events of version 3
