## MODIFIED Requirements

### Requirement: A store's backend follows host.toml

weir SHALL give a store the cloud's object as its backend only where the `host.toml` at the path the tool gives names the store's drive. The drive `local`, a drive that `host.toml` does not name, a tool that gives no path, and a path where no `host.toml` is SHALL each give the store no backend. The opening SHALL answer which backend it took, and for the cloud's object, the host that `host.toml` attaches, as which the store syncs.

#### Scenario: A drive that host.toml names
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>`, with the cloud origin `https://cloud.example` and the host `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** the store's backend is the cloud's object at `https://cloud.example`, as the host `hst-21fe31dfa154a261626bf854046fd227`

#### Scenario: The drive local on an attached host
- **WHEN** a tool opens `notes_local` with the path of a `host.toml` that names a drive
- **THEN** the store has no backend

#### Scenario: A drive that host.toml does not name
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names only another drive
- **THEN** the store has no backend

#### Scenario: A host that is not attached
- **WHEN** a tool opens `notes_<drive>` with a path where no `host.toml` is
- **THEN** the store has no backend, and weir reads no key
