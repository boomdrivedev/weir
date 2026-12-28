# Spec Delta

## MODIFIED Requirements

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

### Requirement: weir names each ledger event by the generated definition

weir SHALL take the name of each ledger event that it reads from the Rust that weir's generator writes from `stores/ledger`, never from a name that it spells. weir SHALL class each event of that Rust as a team event, a key event, a head event or an event that carries nothing for the teams, the keys or the heads, and SHALL read every event of the copy's log under the last head taken.

#### Scenario: The reader's classes of events
- **WHEN** weir's classes of the ledger's events are held to the generated list of the ledger's event names, and to the events of version 3 of the pinned copy's `stores/ledger`
- **THEN** each name of the list is in exactly one class, and no class holds a name that the list lacks
- **AND** the team events are version 3's `TeamMade`, `TeamRenamed`, `TeamMemberAdded`, `TeamMemberRemoved` and `TeamRemoved`
- **AND** the key events are `v1.FirstKeyRegistered`, `v1.MemberKeyRegistered`, `v1.MemberKeyRevoked`, `v1.HostKeyRegistered`, `v1.HostKeyRevoked`, `v2.MachineKeyRegistered`, `v2.MachineKeyRevoked`, `v3.HostKeyRegistered`, `v4.FirstKeySigned`, `v4.MemberKeyRegistered`, `v4.MemberKeyRevoked` and `v4.PlainKeyPolicyChanged`
- **AND** the head events are `v1.HeadWritten` and `v1.HourlyHeadWritten`, and every other event carries nothing, `v4.RoleGranted` and version 4's three events of a local domain among them
