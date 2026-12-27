# Spec Delta

## ADDED Requirements

### Requirement: A read of the ledger builds each event kind's checker once

One read of an account's ledger copy, and one fold of team events, SHALL each build the checker of an event kind at most once, from weir's definition of the ledger, and SHALL keep none after it ends. Neither SHALL build a checker for an entry.

#### Scenario: A copy of many entries
- **WHEN** a copy took a head over 40 entries of two event kinds, and weir reads the copy
- **THEN** two checkers were built, and the read gives the teams that the entries make

#### Scenario: A fold that refuses an entry
- **WHEN** a tool folds team events of which one is refused by its event's check
- **THEN** the fold is refused, naming the entry's number and its event, with the check's own refusal
