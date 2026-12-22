# Spec Delta

## MODIFIED Requirements

### Requirement: weir gives the opening of an account's ledger copy

weir SHALL give the opening of an account's ledger copy: the store `ledger` with the account's id in place of a drive's, the ledger's schema with each of its events and no table of its own, the ledger as the cloud speaks it, with the name of each event of the pinned copy, the generated check, and each event's maker as the cloud's definition of the ledger names it, and the build that the tool gives.

#### Scenario: The copy of an account
- **WHEN** a tool opens weir's opening of the copy of `acct-1` in scratch folders, with no `host.toml`
- **THEN** the store's id is `ledger_acct-1`, and it has no backend

#### Scenario: The versions the cloud speaks
- **WHEN** the opening's spoken event names are compared with the pinned copy's `stores/ledger` and its marks
- **THEN** they are the names of each event of each version that the marks call stable, and no other

#### Scenario: The makers the cloud names
- **WHEN** the opening's makers are read
- **THEN** they are `host` of `v1.HeadWritten`; `member` of `v1.DriveStarted`, `v1.FirstKeyRegistered`, `v1.FirstRoleRegistered`, `v1.MemberKeyRegistered` and `v3.LocalDomainJoined`; and `by` of `v1.MemberKeyRevoked`, `v1.RoleGranted`, `v1.RoleRemoved`, `v2.MachineKeyRegistered`, `v2.MachineKeyRevoked`, `v3.DriveAccessGranted`, `v3.DriveAccessRemoved`, `v3.TeamMade`, `v3.TeamMemberAdded`, `v3.TeamMemberRemoved`, `v3.TeamRemoved` and `v3.TeamRenamed`; no other event; and each field is one that its event's schema in the pinned copy requires

#### Scenario: A host writes no team event
- **WHEN** a tool commits a `v3.TeamMade` that a member signed to a copy opened through weir's opening with a `host.toml` that attaches the host to the account, so that the copy syncs as the host
- **THEN** the commit is refused, naming the field `by`, which names the event's maker and does not name the host, and the copy's log holds no event

#### Scenario: The copy names the tool's build
- **WHEN** a tool opens weir's opening of the copy of `acct-1` with the revision `a1` built by `b1`
- **THEN** the copy's tables hold `build` with no row, whose column `name` has the default `revision a1, built by b1`, and no table of the ledger's

## ADDED Requirements

### Requirement: weir reads a ledger event past a property its definition lacks

Where an event under the last head that the copy took holds a property that weir's pinned definition lacks, weir SHALL hold the copy's events to the head with the property in place, and SHALL read the event without it. The read SHALL not refuse the copy, stop or mark an answer stale for the property.

#### Scenario: A team event with a property that weir's definition lacks
- **WHEN** the fake cloud writes a `v3.TeamMade` of the team `release` with a property `colour` that weir's definition lacks and a `v3.TeamMemberAdded` of `m1` to it, and the copy takes the head over both
- **THEN** weir reads one team, `release`, whose members are `m1`, and the read is not stale
