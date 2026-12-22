## MODIFIED Requirements

### Requirement: The ledger's events are the published schema's

The ledger's events SHALL be the Rust that weir's generator writes from `stores/ledger` of the copy of the published schemas that weir's shell pins, every version that it holds, committed in weir, and weir's check SHALL find them alike.

#### Scenario: The committed Rust
- **WHEN** weir's check compares the Rust that the generator writes from `stores/ledger` of the pinned copy with the committed files
- **THEN** it finds no difference

#### Scenario: The team events
- **WHEN** weir reads `stores/ledger` of the pinned copy
- **THEN** it holds versions 1, 2 and 3, and version 3 holds the team events `TeamMade`, `TeamRenamed`, `TeamMemberAdded`, `TeamMemberRemoved` and `TeamRemoved`, and the events `DriveAccessGranted`, `DriveAccessRemoved`, `HostKeyRegistered` and `LocalDomainJoined`, and no other

### Requirement: weir gives the opening of an account's ledger copy

weir SHALL give the opening of an account's ledger copy: the store `ledger` with the account's id in place of a drive's, the ledger's schema with each of its events and no table of its own, the ledger as the cloud speaks it, with each version that the pinned copy marks stable, the generated check, and each event's maker as the cloud's definition of the ledger names it, and the build that the tool gives.

#### Scenario: The copy of an account
- **WHEN** a tool opens weir's opening of the copy of `acct-1` in scratch folders, with no `host.toml`
- **THEN** the store's id is `ledger_acct-1`, and it has no backend

#### Scenario: The versions the cloud speaks
- **WHEN** the opening's versions are compared with the pinned copy's marks of `stores/ledger`
- **THEN** they are versions 1, 2 and 3, each version that the marks call stable, and no other

#### Scenario: The makers the cloud names
- **WHEN** the opening's makers are read
- **THEN** they are `host` of `v1.HeadWritten`; `member` of `v1.DriveStarted`, `v1.FirstKeyRegistered`, `v1.FirstRoleRegistered`, `v1.MemberKeyRegistered` and `v3.LocalDomainJoined`; and `by` of `v1.MemberKeyRevoked`, `v1.RoleGranted`, `v1.RoleRemoved`, `v2.MachineKeyRegistered`, `v2.MachineKeyRevoked`, `v3.DriveAccessGranted`, `v3.DriveAccessRemoved`, `v3.TeamMade`, `v3.TeamMemberAdded`, `v3.TeamMemberRemoved`, `v3.TeamRemoved` and `v3.TeamRenamed`; no other event; and each field is one that its event's schema in the pinned copy requires

#### Scenario: A host writes no team event
- **WHEN** a tool commits a `v3.TeamMade` that a member signed to a copy opened through weir's opening with a `host.toml` that attaches the host to the account, so that the copy syncs as the host
- **THEN** the commit is refused, naming the field `by`, which names the event's maker and does not name the host, and the copy's log holds no event

#### Scenario: The copy names the tool's build
- **WHEN** a tool opens weir's opening of the copy of `acct-1` with the revision `a1` built by `b1`
- **THEN** the copy's tables hold `build` with no row, whose column `name` has the default `revision a1, built by b1`, and no table of the ledger's

### Requirement: weir names each ledger event by the generated definition

weir SHALL take the name of each ledger event that it reads from the Rust that weir's generator writes from `stores/ledger`, never from a name that it spells. weir SHALL class each event of that Rust as a team event that it reads or as an event that carries nothing for the teams, and SHALL read the copy's log for the team events alone.

#### Scenario: The reader's classes of events
- **WHEN** weir's classes of the ledger's events are held to the generated list of the ledger's event names, and to the events of version 3 of the pinned copy's `stores/ledger`
- **THEN** each name of the list is in exactly one class, no class holds a name that the list lacks, the team events are version 3's `TeamMade`, `TeamRenamed`, `TeamMemberAdded`, `TeamMemberRemoved` and `TeamRemoved`, and version 3's `DriveAccessGranted`, `DriveAccessRemoved`, `HostKeyRegistered` and `LocalDomainJoined` carry nothing for the teams
