## RENAMED Requirements

- FROM: `### Requirement: A copy whose team events do not fold is refused whole`
- TO: `### Requirement: A copy whose events do not fold is refused whole`

## MODIFIED Requirements

### Requirement: weir reads the teams from the copy's log

weir SHALL read the teams of an account's ledger from the team events of the copy's log under the last head that the copy took, in the log's order, through the one read that gives the copy's keys and heads, whatever schema the tool opened the copy with.

#### Scenario: A copy opened through weir's opening
- **WHEN** the fake cloud writes a `TeamMade` of the team `release` and a `TeamMemberAdded` of the member `m1` to it, and the copy, opened through weir's opening, takes the head over both
- **THEN** weir reads one team, `release`, whose members are `m1`

#### Scenario: A copy opened with a schema of the tool's own
- **WHEN** a tool opens the copy with a schema of its own that writes each event into a table of its own, and the copy takes the head over the same two events
- **THEN** weir reads the same team with the same members

#### Scenario: A copy with no team event
- **WHEN** the copy's log under the head holds a `v1.DriveStarted` and no team event
- **THEN** weir reads no team

#### Scenario: A team event past the head
- **WHEN** the copy took the head at size 1 over the make of `release`, and then pulls the addition of `m1` to it
- **THEN** weir reads the team `release` with no member

### Requirement: A copy whose events do not fold is refused whole

weir SHALL refuse the whole read of a copy, giving no team, no key and no head, where an event under the last head taken fails its version's check, fails a check of the keys or comes out of order. It SHALL name the entry's number, its event and why. A team event is out of order at a make of a team id already made, an event of a team not made or removed, a name that another standing team holds, an addition of a member on the team, and a removal of one not on it.

#### Scenario: An event that fails its check
- **WHEN** the copy's log holds a `v3.TeamMade` whose team is not of the form `team-<uuid>`
- **THEN** weir reads no team, and its refusal names the entry's number and `v3.TeamMade`

#### Scenario: An event of a team never made
- **WHEN** the copy's log holds a `TeamMemberAdded` to a team that no `TeamMade` made
- **THEN** weir reads no team, and its refusal names the entry and that its team was never made

#### Scenario: A team made twice
- **WHEN** the copy's log holds two `TeamMade` of one team id
- **THEN** weir reads no team, and its refusal names the second and that its team was made already

#### Scenario: A name that another team holds
- **WHEN** the copy's log holds a `TeamMade` or a `TeamRenamed` whose name is the name of another team that stands
- **THEN** weir reads no team, and its refusal names the entry and the name

#### Scenario: An event of a removed team
- **WHEN** the copy's log holds a `TeamMemberAdded` to a team after its `TeamRemoved`
- **THEN** weir reads no team, and its refusal names the entry and that its team was removed

#### Scenario: A member added twice
- **WHEN** the copy's log holds a `TeamMemberAdded` of a member who is on the team
- **THEN** weir reads no team, and its refusal names the entry and the member

#### Scenario: A member removed who is not on the team
- **WHEN** the copy's log holds a `TeamMemberRemoved` of a member who is not on the team
- **THEN** weir reads no team, and its refusal names the entry and the member

#### Scenario: A key event that does not fold refuses the teams
- **WHEN** the copy's log under the head holds the team `release` with `m1`, and a `v1.MemberKeyRevoked` whose signature fails
- **THEN** weir reads no team, no key and no head, and its refusal names the key event's entry and `v1.MemberKeyRevoked`

### Requirement: weir names each ledger event by the generated definition

weir SHALL take the name of each ledger event that it reads from the Rust that weir's generator writes from `stores/ledger`, never from a name that it spells. weir SHALL class each event of that Rust as a team event, a key event, a head event or an event that carries nothing for the teams, the keys or the heads, and SHALL read every event of the copy's log under the last head taken.

#### Scenario: The reader's classes of events
- **WHEN** weir's classes of the ledger's events are held to the generated list of the ledger's event names, and to the events of version 3 of the pinned copy's `stores/ledger`
- **THEN** each name of the list is in exactly one class, and no class holds a name that the list lacks
- **AND** the team events are version 3's `TeamMade`, `TeamRenamed`, `TeamMemberAdded`, `TeamMemberRemoved` and `TeamRemoved`
- **AND** the key events are `v1.FirstKeyRegistered`, `v1.MemberKeyRegistered`, `v1.MemberKeyRevoked`, `v1.HostKeyRegistered`, `v1.HostKeyRevoked`, `v2.MachineKeyRegistered`, `v2.MachineKeyRevoked` and `v3.HostKeyRegistered`
- **AND** the head events are `v1.HeadWritten` and `v1.HourlyHeadWritten`, and every other event carries nothing
