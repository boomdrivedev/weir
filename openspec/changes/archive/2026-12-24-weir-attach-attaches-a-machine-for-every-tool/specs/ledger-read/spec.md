# Spec Delta

## MODIFIED Requirements

### Requirement: The read stops just before an event that its definition lacks

Where the copy's log holds an event under the last head taken whose name weir's pinned definition lacks, weir SHALL read up to the entry before it and no further. Each answer that depends on that entry or a later one SHALL be given as of the entry before, marked stale, naming the entry and its event. An answer about earlier entries SHALL not be stale.

#### Scenario: An event that weir's definition lacks
- **WHEN** the fake cloud writes a member's first key A at entry 1, an event of no key at entry 2, a `v9.NoteWritten` at entry 3 and a later key B of the member at entry 4, and the copy takes the head at size 4
- **THEN** the member's standing keys at entry 2 are A and are not stale, and at the head they are A, marked stale, naming entry 3 and `v9.NoteWritten`

#### Scenario: Teams past the stop
- **WHEN** the fake cloud writes an event of no team at entry 1, a `v3.TeamMade` of `release` at entry 2, a `v9.NoteWritten` at entry 3 and a `v3.TeamMemberAdded` of `m1` to `release` at entry 4, and the copy takes the head at size 4
- **THEN** the read gives the team `release` with no member, and marks the read stale, naming entry 3 and `v9.NoteWritten`
