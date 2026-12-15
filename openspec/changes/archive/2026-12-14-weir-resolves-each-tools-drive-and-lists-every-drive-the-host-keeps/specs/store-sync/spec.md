# Spec Delta

## MODIFIED Requirements

### Requirement: A store's backend follows host.toml

Where a tool gives the path of a `host.toml`, weir SHALL give a store the cloud's object as its backend only where that file names the store's drive and the drive holds the store. A drive that `host.toml` does not name, a drive that does not hold the store, a path where no `host.toml` is, and an opening that gives neither a path nor a sync of the tool's own SHALL each give no backend. The opening SHALL answer which backend it took, and for the cloud's object, the host as which it syncs.

#### Scenario: A drive that host.toml names
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>`, with the cloud origin `https://cloud.example` and the host `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** the store's backend is the cloud's object at `https://cloud.example`, as the host `hst-21fe31dfa154a261626bf854046fd227`

#### Scenario: The drive local on an attached host
- **WHEN** a tool opens `notes_local` with the path of a `host.toml` that names the drive `local`
- **THEN** the store's backend is the cloud's object at the file's cloud origin, as the host that the file attaches

#### Scenario: A drive that holds the store
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` with `stores = ["ledger", "notes"]`
- **THEN** the store's backend is the cloud's object at the file's cloud origin

#### Scenario: A drive that does not hold the store
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` with `stores = ["ledger"]`
- **THEN** the store has no backend, and weir asks for no token

#### Scenario: A drive that host.toml does not name
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names only another drive
- **THEN** the store has no backend

#### Scenario: A host that is not attached
- **WHEN** a tool opens `notes_<drive>` with a path where no `host.toml` is
- **THEN** the store has no backend, and weir reads no key

### Requirement: A host.toml that does not read refuses the opening

Where a `host.toml` is at the path the tool gives and weir cannot read it as an attachment, weir SHALL refuse to open the store, whatever its drive, naming the file and each refusal, and SHALL make no folder and take no lock.

#### Scenario: A host.toml of a later format
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names the format `weir-attachment/2`
- **THEN** weir refuses the opening, naming the file and its `format`

#### Scenario: The drive local beside a host.toml that does not read
- **WHEN** a tool opens `notes_local` with the path of a `host.toml` that names the format `weir-attachment/2`
- **THEN** weir refuses the opening, naming the file and its `format`, and the store's folder is not made

### Requirement: A store syncs as its tool gives

Where a tool opens a store with a sync of its own, a cloud origin, a principal and a source of sync tokens, weir SHALL give the store, whatever its drive, the cloud's object at that origin as its backend, synced as that principal, and SHALL read no `host.toml` and no key for it. The opening SHALL answer that backend.

#### Scenario: A drive given a sync
- **WHEN** a tool opens `notes_<drive>` with a sync of its own, with the cloud origin `https://cloud.example` and the principal `principal-1`
- **THEN** the store's backend is the cloud's object at `https://cloud.example` that the tool gives, as the principal `principal-1`

#### Scenario: The drive local given a sync
- **WHEN** a tool opens `notes_local` with a sync of its own, with the cloud origin `https://cloud.example` and the principal `principal-1`
- **THEN** the store's backend is the cloud's object at `https://cloud.example` that the tool gives, as the principal `principal-1`
