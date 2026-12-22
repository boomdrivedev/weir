## MODIFIED Requirements

### Requirement: weir gives the opening of an account's ledger copy

weir SHALL give the opening of an account's ledger copy: the store `ledger` with the account's id in place of a drive's, the ledger's schema with each of its events and no table of its own, the ledger as the cloud speaks it, with each version that the pinned copy marks stable, the generated check, and no event that names its maker, and the build that the tool gives.

#### Scenario: The copy of an account
- **WHEN** a tool opens weir's opening of the copy of `acct-1` in scratch folders, with no `host.toml`
- **THEN** the store's id is `ledger_acct-1`, and it has no backend

#### Scenario: The versions the cloud speaks
- **WHEN** the opening's versions are compared with the pinned copy's marks of `stores/ledger`
- **THEN** they are each version that the marks call stable, and no other

#### Scenario: A host writes no team event
- **WHEN** a tool commits a `v3.TeamMade` to a copy opened through weir's opening, while the pinned copy marks version 3 beta
- **THEN** the commit is refused as of a version that the cloud does not speak, and the copy's log holds no event

#### Scenario: The copy names the tool's build
- **WHEN** a tool opens weir's opening of the copy of `acct-1` with the revision `a1` built by `b1`
- **THEN** the copy's tables hold `build` with no row, whose column `name` has the default `revision a1, built by b1`, and no table of the ledger's
