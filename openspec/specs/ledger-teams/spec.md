# ledger-teams Specification

## Purpose
weir reads each team of an account's ledger, and the members of each team at a moment, from the host's copy of the ledger, so that every tool that counts approvals reads teams the same way and none parses the ledger's form.

## Requirements

### Requirement: The ledger's events are the published schema's

The ledger's events SHALL be the Rust that weir's generator writes from `stores/ledger` of the copy of the published schemas that weir's shell pins, every version that it holds, committed in weir, and weir's check SHALL find them alike.

#### Scenario: The committed Rust
- **WHEN** weir's check compares the Rust that the generator writes from `stores/ledger` of the pinned copy with the committed files
- **THEN** it finds no difference

#### Scenario: The team events
- **WHEN** weir reads `stores/ledger` of the pinned copy
- **THEN** it holds versions 1 to 4, and version 3 holds the team events `TeamMade`, `TeamRenamed`, `TeamMemberAdded`, `TeamMemberRemoved` and `TeamRemoved`, and the events `DriveAccessGranted`, `DriveAccessRemoved`, `DriveRetired`, `DriveRetirementAsked`, `HostKeyRegistered` and `LocalDomainJoined`, and no other

#### Scenario: Version 4's events
- **WHEN** weir reads `stores/ledger` of the pinned copy
- **THEN** version 4 holds `FirstKeySigned`, `LocalDomainMade`, `LocalOwnerKeyRegistered`, `LocalOwnerKeyRevoked`, `MemberKeyRegistered`, `MemberKeyRevoked`, `PlainKeyPolicyChanged` and `RoleGranted`, and no other

#### Scenario: Each version is stable
- **WHEN** weir reads the marks of `stores/ledger` of the pinned copy
- **THEN** each version that it holds is marked stable, and weir's check names each one that is not

### Requirement: weir gives the opening of an account's ledger copy

weir SHALL give the opening of an account's ledger copy: the store `ledger` with the account's id in place of a drive's, the ledger's schema with each of its events and no table of its own, the ledger as the cloud speaks it, with the name of each event of the pinned copy, the generated check, and each event's maker as the cloud's definition of the ledger names it, and the build that the tool gives.

#### Scenario: The copy of an account
- **WHEN** a tool opens weir's opening of the copy of `acct-1` in scratch folders, with no `host.toml`
- **THEN** the store's id is `ledger_acct-1`, and it has no backend

#### Scenario: The versions the cloud speaks
- **WHEN** the opening's spoken event names are compared with the pinned copy's `stores/ledger`
- **THEN** they are the names of each event of each version that the copy holds, version 4's eight among them, and no other

#### Scenario: The makers the cloud names
- **WHEN** the opening's makers are read
- **THEN** they are `host` of `v1.HeadWritten`; `member` of `v1.DriveStarted`, `v1.FirstKeyRegistered`, `v1.FirstRoleRegistered`, `v1.MemberKeyRegistered`, `v3.LocalDomainJoined`, `v4.FirstKeySigned` and `v4.MemberKeyRegistered`; and `by` of `v1.MemberKeyRevoked`, `v1.RoleGranted`, `v1.RoleRemoved`, `v2.MachineKeyRegistered`, `v2.MachineKeyRevoked`, `v3.DriveAccessGranted`, `v3.DriveAccessRemoved`, `v3.DriveRetired`, `v3.DriveRetirementAsked`, `v3.TeamMade`, `v3.TeamMemberAdded`, `v3.TeamMemberRemoved`, `v3.TeamRemoved`, `v3.TeamRenamed`, `v4.MemberKeyRevoked`, `v4.PlainKeyPolicyChanged` and `v4.RoleGranted`; no other event; and each field is one that its event's schema in the pinned copy requires

#### Scenario: A host writes no team event
- **WHEN** a tool commits a `v3.TeamMade` that a member signed to a copy opened through weir's opening with a `host.toml` that attaches the host to the account, so that the copy syncs as the host
- **THEN** the commit is refused, naming the field `by`, which names the event's maker and does not name the host, and the copy's log holds no event

#### Scenario: The copy names the tool's build
- **WHEN** a tool opens weir's opening of the copy of `acct-1` with the revision `a1` built by `b1`
- **THEN** the copy's tables hold `build` with no row, whose column `name` has the default `revision a1, built by b1`, and no table of the ledger's

#### Scenario: A published example of each event
- **WHEN** a tool commits each example that the pinned copy's `stores/ledger` holds to a copy opened through weir's opening with no `host.toml`
- **THEN** the copy takes each, and the events with no example are `v4.MemberKeyRegistered`, `v4.MemberKeyRevoked` and `v4.PlainKeyPolicyChanged` alone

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

### Requirement: The teams that stand at a moment

The teams that stand at a moment SHALL be those that the copy's team events make, rename and fill, read in the log's order up to the first event written after the moment. An event written at the moment SHALL count. With no moment, every team event SHALL count.

#### Scenario: A member added after the moment
- **WHEN** the team `release` is made at 09:00, `m1` is added at 10:00 and `m2` at 11:00
- **THEN** at 10:30 its members are `m1`; at 11:00 and with no moment they are `m1` and `m2`

#### Scenario: A member removed after the moment
- **WHEN** the team `release` is made at 09:00, `m1` is added at 10:00 and removed at 12:00
- **THEN** at 11:00 its members are `m1`, and at 12:00 it holds no member

#### Scenario: A team made after the moment
- **WHEN** the team `release` is made at 09:00
- **THEN** at 08:00 no team stands

### Requirement: A member is on a team while their last change on it adds them

A member SHALL be on a team at a moment where the team stands at it and the last event up to the moment that adds the member to the team or removes them from it adds them, for every sequence of team events that weir reads.

#### Scenario: Any sequence of team events
- **WHEN** weir reads any sequence of team events that it does not refuse, at any moment
- **THEN** each standing team's members are exactly the members whose last addition or removal on that team up to the moment is an addition

### Requirement: A team is found by its name at the moment

weir SHALL find a team by its name among the teams that stand at a moment, the name that a file writes after `@`. A renamed team SHALL be found by its new name alone from its rename on, and a removed team by no name, its name free for another team.

#### Scenario: A renamed team
- **WHEN** the team `release` is renamed `shipping` at 11:00
- **THEN** at 10:30 `release` finds it; at 11:00 `shipping` finds it, with the same id and members, and `release` finds no team

#### Scenario: A removed team and a new team of its name
- **WHEN** the team `release` is removed at 12:00, and another team named `release` is made at 13:00
- **THEN** at 12:30 `release` finds no team; at 13:00 it finds the new team, with its own id and no member

### Requirement: A team's members tell an empty team from no team

weir SHALL answer a team's members at a moment by the team's name: the member ids of the team, or that the team holds no member, naming it, or that no team that stands has the name, naming the name.

#### Scenario: A team with members
- **WHEN** the team `release` holds `m1` and `m2` at the moment, and its members are asked by the name `release`
- **THEN** the answer is the member ids of `m1` and `m2`

#### Scenario: A team that holds no member
- **WHEN** the team `release` stands with no member at the moment, and its members are asked by the name `release`
- **THEN** the answer is that the team `release` holds no member

#### Scenario: A name that no team holds
- **WHEN** no team that stands at the moment is named `design`, and its members are asked by the name `design`
- **THEN** the answer is that no team is named `design`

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

weir SHALL take the name of each ledger event that it reads from the Rust that weir's generator writes from `stores/ledger`, never from a name that it spells. weir SHALL class each event of that Rust as a team event, a key event, a local domain's event, a head event or an event that carries nothing for the teams, the keys or the heads, and SHALL read every event of the copy's log under the last head taken.

#### Scenario: The reader's classes of events
- **WHEN** weir's classes of the ledger's events are held to the generated list of the ledger's event names, and to the events of version 3 of the pinned copy's `stores/ledger`
- **THEN** each name of the list is in exactly one class, and no class holds a name that the list lacks
- **AND** the team events are version 3's `TeamMade`, `TeamRenamed`, `TeamMemberAdded`, `TeamMemberRemoved` and `TeamRemoved`
- **AND** the key events are `v1.FirstKeyRegistered`, `v1.MemberKeyRegistered`, `v1.MemberKeyRevoked`, `v1.HostKeyRegistered`, `v1.HostKeyRevoked`, `v2.MachineKeyRegistered`, `v2.MachineKeyRevoked`, `v3.HostKeyRegistered`, `v4.FirstKeySigned`, `v4.MemberKeyRegistered`, `v4.MemberKeyRevoked` and `v4.PlainKeyPolicyChanged`
- **AND** the head events are `v1.HeadWritten` and `v1.HourlyHeadWritten`, and the local domain's events are `LocalDomainMade`, `LocalOwnerKeyRegistered` and `LocalOwnerKeyRevoked` of versions 2 and 4, and every other event carries nothing, `v4.RoleGranted` among them

### Requirement: weir reads a ledger event past a property its definition lacks

Where an event under the last head that the copy took holds a property that weir's pinned definition lacks, weir SHALL hold the copy's events to the head with the property in place, and SHALL read the event without it. The read SHALL not refuse the copy, stop or mark an answer stale for the property.

#### Scenario: A team event with a property that weir's definition lacks
- **WHEN** the fake cloud writes a `v3.TeamMade` of the team `release` with a property `colour` that weir's definition lacks and a `v3.TeamMemberAdded` of `m1` to it, and the copy takes the head over both
- **THEN** weir reads one team, `release`, whose members are `m1`, and the read is not stale
