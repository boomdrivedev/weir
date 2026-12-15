## MODIFIED Requirements

### Requirement: A new store lies in the data folder unless the cloud is its backend

Where neither of its tool's folders holds `stores/<store id>/`, weir SHALL make the store in the data folder where it opens with no backend, and in the state folder where its backend is the cloud's object, whether through `host.toml` or through a sync that its tool gives.

#### Scenario: A drive that host.toml names
- **WHEN** a tool opens `notes_<drive>`, which neither of its folders holds, with the path of a `host.toml` that names `<drive>` with `stores = ["notes"]`
- **THEN** the store is made in `<state>/stores/notes_<drive>/`, and `<data>/stores/notes_<drive>/` is not there

#### Scenario: A drive that host.toml does not name
- **WHEN** a tool opens `notes_<drive>`, which neither of its folders holds, with the path of a `host.toml` that names only another drive
- **THEN** the store is made in `<data>/stores/notes_<drive>/`, and `<state>/stores/notes_<drive>/` is not there

#### Scenario: A host that is not attached
- **WHEN** a tool opens `notes_<drive>`, which neither of its folders holds, with a path where no `host.toml` is
- **THEN** the store is made in `<data>/stores/notes_<drive>/`, and `<state>/stores/notes_<drive>/` is not there

#### Scenario: A drive given a sync
- **WHEN** a tool opens `notes_<drive>`, which neither of its folders holds, with a sync of its own
- **THEN** the store is made in `<state>/stores/notes_<drive>/`, and `<data>/stores/notes_<drive>/` is not there

#### Scenario: The ledger's copy of the account that host.toml names
- **WHEN** a tool opens `ledger_acct-1`, which neither of its folders holds, with the path of a `host.toml` whose account is `acct-1`
- **THEN** the store is made in `<state>/stores/ledger_acct-1/`, and `<data>/stores/ledger_acct-1/` is not there

### Requirement: A store opens where it lies

Where the data folder holds `stores/<store id>/`, weir SHALL open the store there, whatever its backend. Otherwise, where the state folder holds it, weir SHALL open it there, whatever its backend. weir SHALL move, copy and remove no store's folder.

#### Scenario: A drive that joins the cloud
- **WHEN** a tool opens `notes_<drive>` with a path where no `host.toml` is, commits a note, shuts the store, and opens it again with the path of a `host.toml` that names `<drive>` with `stores = ["notes"]`
- **THEN** the second opening opens `<data>/stores/notes_<drive>/` with the note and with the cloud's object as its backend, and `<state>/stores/notes_<drive>/` is not there

#### Scenario: A store that lies in the state folder
- **WHEN** `<state>/stores/notes_local/` holds a store with a note, `<data>/stores/notes_local/` is not there, and a tool opens `notes_local`
- **THEN** the store opens in `<state>/stores/notes_local/` with the note, and `<data>/stores/notes_local/` is not there

#### Scenario: A store that lies in both folders
- **WHEN** `<data>/stores/notes_local/` holds a store with the note `n1`, `<state>/stores/notes_local/` holds a store with the note `n2`, and a tool opens `notes_local`
- **THEN** the store opens in `<data>/stores/notes_local/` with `n1` and not `n2`, and no file of `<state>/stores/notes_local/` changes
