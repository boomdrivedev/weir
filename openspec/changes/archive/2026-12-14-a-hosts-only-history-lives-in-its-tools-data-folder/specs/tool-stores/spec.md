## RENAMED Requirements

- FROM: `### Requirement: A store lies in its own folder of its tool's state`
- TO: `### Requirement: A store lies in its own folder of its tool's data or state folder`

## MODIFIED Requirements

### Requirement: A store lies in its own folder of its tool's data or state folder

A tool SHALL give weir both its data folder and its state folder at each opening of a store. weir SHALL keep the store in the folder `stores/<store id>/` of one of them, and SHALL make that folder and its parents where they are missing. LiveStore's leader SHALL keep the store's event log and state in that folder alone, and the opening SHALL answer the folder.

#### Scenario: The folder of a store
- **WHEN** a tool with the data folder `<data>` and the state folder `<state>` opens the store `notes` for the drive `local`
- **THEN** the opening answers the folder `<data>/stores/notes_local/`, which holds the store's event log after the first commit, and `<state>/stores/notes_local/` is not there

### Requirement: One leader holds a store

An open store SHALL hold the lock `leader.lock` in its folder for as long as it is open. weir SHALL refuse at once, with no wait, to open a store whose lock another opening holds, naming the folder.

#### Scenario: A second opening of a store
- **WHEN** a tool opens `notes_local` with the folders where it is already open
- **THEN** weir refuses the second opening at once, saying that another leader holds the store and naming its folder, and the first stays open

#### Scenario: A store opened again after its end
- **WHEN** a tool shuts `notes_local` and then opens it again with the same folders
- **THEN** the second opening takes the lock

### Requirement: A store shuts once and then lets its lock go

An open store SHALL shut when its tool shuts it, or when the stop token that its tool gave is cancelled, whichever comes first, and SHALL shut once. Its session SHALL drain, its leader SHALL stop, and only then SHALL its lock go.

#### Scenario: A stop token cancelled
- **WHEN** the stop token that a tool gave at the opening of `notes_local` is cancelled
- **THEN** the store shuts, its lock goes, and a later opening of `notes_local` with the same folders takes it

#### Scenario: A store shut, then its stop token cancelled
- **WHEN** a tool shuts `notes_local` and then cancels the stop token it gave
- **THEN** the store shuts once, and the cancel does nothing more

## ADDED Requirements

### Requirement: A new store lies in the data folder unless the cloud is its backend

Where neither of its tool's folders holds `stores/<store id>/`, weir SHALL make the store in the data folder where it opens with no backend, and in the state folder where its backend is the cloud's object, whether through `host.toml` or through a sync that its tool gives.

#### Scenario: A drive that host.toml names
- **WHEN** a tool opens `notes_<drive>`, which neither of its folders holds, with the path of a `host.toml` that names `<drive>`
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

### Requirement: A store opens where it lies

Where the data folder holds `stores/<store id>/`, weir SHALL open the store there, whatever its backend. Otherwise, where the state folder holds it, weir SHALL open it there, whatever its backend. weir SHALL move, copy and remove no store's folder.

#### Scenario: A drive that joins the cloud
- **WHEN** a tool opens `notes_<drive>` with a path where no `host.toml` is, commits a note, shuts the store, and opens it again with the path of a `host.toml` that names `<drive>`
- **THEN** the second opening opens `<data>/stores/notes_<drive>/` with the note and with the cloud's object as its backend, and `<state>/stores/notes_<drive>/` is not there

#### Scenario: A store that lies in the state folder
- **WHEN** `<state>/stores/notes_local/` holds a store with a note, `<data>/stores/notes_local/` is not there, and a tool opens `notes_local`
- **THEN** the store opens in `<state>/stores/notes_local/` with the note, and `<data>/stores/notes_local/` is not there

#### Scenario: A store that lies in both folders
- **WHEN** `<data>/stores/notes_local/` holds a store with the note `n1`, `<state>/stores/notes_local/` holds a store with the note `n2`, and a tool opens `notes_local`
- **THEN** the store opens in `<data>/stores/notes_local/` with `n1` and not `n2`, and no file of `<state>/stores/notes_local/` changes

### Requirement: An opening that cannot look for a store's folder is refused

Where weir cannot tell whether the data folder or the state folder holds `stores/<store id>/`, weir SHALL refuse the opening, naming the folder it could not look for, and SHALL make no folder and take no lock.

#### Scenario: A data folder whose stores is a file
- **WHEN** the data folder holds a file named `stores`, and a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>`
- **THEN** weir refuses the opening, naming `<data>/stores/notes_<drive>`, and `<state>/stores/notes_<drive>/` is not there
