## MODIFIED Requirements

### Requirement: A store's backend follows host.toml

Where a tool gives the path of a `host.toml`, weir SHALL give a store of a drive the cloud's object as its backend only where that file names the drive and lists the store among the drive's stores, and no backend otherwise. An opening that gives neither a path nor a sync of the tool's own SHALL give no backend. The opening SHALL answer which backend it took, and for the cloud's object, the host as which it syncs.

#### Scenario: A drive that host.toml names
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` with `stores = ["notes"]`, with the cloud origin `https://cloud.example` and the host `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** the store's backend is the cloud's object at `https://cloud.example`, as the host `hst-21fe31dfa154a261626bf854046fd227`

#### Scenario: The drive local on an attached host
- **WHEN** a tool opens `notes_local` with the path of a `host.toml` that names the drive `local` with `stores = ["notes"]`
- **THEN** the store's backend is the cloud's object at the file's cloud origin, as the host that the file attaches

#### Scenario: A drive that holds the store
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` with `stores = ["files", "notes"]`
- **THEN** the store's backend is the cloud's object at the file's cloud origin

#### Scenario: A drive that does not hold the store
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` with `stores = ["files"]`
- **THEN** the store has no backend, and weir asks for no token

#### Scenario: A drive that lists no stores
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` and gives it no `stores`
- **THEN** the store has no backend, and weir asks for no token

#### Scenario: A drive that host.toml does not name
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names only another drive
- **THEN** the store has no backend

#### Scenario: A host that is not attached
- **WHEN** a tool opens `notes_<drive>` with a path where no `host.toml` is
- **THEN** the store has no backend, and weir reads no key

### Requirement: An opening waits on no network

weir SHALL open a store with the cloud as its backend without waiting on its first connection or its first pull, and SHALL pull from the store's object live once it connects.

#### Scenario: An object that cannot be reached
- **WHEN** a tool opens `notes_<drive>` whose `host.toml` names `<drive>` with `stores = ["notes"]` and whose cloud origin no server answers
- **THEN** the opening returns with the cloud as the store's backend, and a commit returns once its leader holds it on disk

### Requirement: A note reaches a second host through the store's object

Against the cloud's Worker, run locally in its local stage from a checkout of boomdrive-cloud, two hosts attached to the Account of one drive SHALL each open the test store of that drive through weir, each with the test store listed among the drive's stores of its `host.toml`, and an event that the first commits SHALL reach the second's store through the store's object.

#### Scenario: Two hosts of one drive
- **WHEN** the stage's member makes a drive and two attach codes, two hosts attach by them, each writes its `host.toml` with `test` added to the drive's stores, each opens `test_<drive>` in its own state folder, and the first commits `v1.NoteWritten`
- **THEN** the second's store holds that note within 30 seconds, and no file of either store's folder holds a sync token that either host was given

## ADDED Requirements

### Requirement: The ledger's copy follows the account that host.toml names

Where a tool gives the path of a `host.toml`, weir SHALL give the ledger's copy of an account, the store `ledger` opened with the account's id in place of a drive's, the cloud's object as its backend where that file's account is that account, whatever drives the file names, and no backend otherwise. The stores that a drive lists SHALL never give the ledger's copy a backend.

#### Scenario: The ledger's copy of the file's account
- **WHEN** a tool opens `ledger_acct-1` with the path of a `host.toml` whose account is `acct-1`, which names no drive, with the cloud origin `https://cloud.example` and the host `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** the store's backend is the cloud's object at `https://cloud.example`, as the host `hst-21fe31dfa154a261626bf854046fd227`

#### Scenario: The ledger's copy of another account
- **WHEN** a tool opens `ledger_acct-2` with the path of a `host.toml` whose account is `acct-1`
- **THEN** the store has no backend, and weir asks for no token

#### Scenario: A drive that lists the ledger
- **WHEN** a tool opens `ledger_<drive>` with the path of a `host.toml` whose account is `acct-1` and which names `<drive>` with `stores = ["ledger"]`
- **THEN** the store has no backend, and weir asks for no token

#### Scenario: The ledger's copy's first connection
- **WHEN** the ledger's copy `ledger_acct-1` has the cloud as its backend and opens its first connection
- **THEN** weir asks for a token of `ledger_acct-1` holding none, and the upgrade asks `/sync` with the store's id `ledger_acct-1` and carries `Authorization: Bearer` and the token given
