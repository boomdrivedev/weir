# tool-stores Specification

## Purpose
A tool's store for a drive on its host, opened the one way that every tool of the family takes: the store's id, its folder in the tool's state, its one leader, its client id, a commit, and the store's end.

## Requirements

### Requirement: A store of a drive is named by its store and its drive

weir SHALL name a tool's store for a drive `<store>_<drive>`. The store's name SHALL be 1 to 32 lowercase letters and digits, starting with a letter. The drive's id SHALL be letters, digits, `-` and `_`, and not empty. weir SHALL refuse any other name or drive before it makes a folder, naming what it refused.

#### Scenario: A store of the drive local
- **WHEN** a tool opens the store `notes` for the drive `local`
- **THEN** the store's id is `notes_local`

#### Scenario: A store of a drive of the cloud
- **WHEN** a tool opens the store `notes` for the drive `7c9e6679-7425-40de-944b-e07fc1f90ae7`
- **THEN** the store's id is `notes_7c9e6679-7425-40de-944b-e07fc1f90ae7`

#### Scenario: A name the cloud does not take
- **WHEN** a tool opens the store `Notes`, `notes-old`, `notes_old`, `7notes` or a name of 33 letters for the drive `local`
- **THEN** weir refuses the store's name, naming it, and makes no folder

#### Scenario: A drive that is not an id
- **WHEN** a tool opens the store `notes` for the drive `` or `a/b`
- **THEN** weir refuses the drive, naming it, and makes no folder

### Requirement: A store lies in its own folder of its tool's state

weir SHALL keep a store in the folder `stores/<store id>/` of the state folder that its tool gives, and SHALL make the folder and its parents where they are missing. LiveStore's leader SHALL keep the store's event log and state in that folder alone.

#### Scenario: The folder of a store
- **WHEN** a tool with the state folder `<state>` opens the store `notes` for the drive `local`
- **THEN** the folder `<state>/stores/notes_local/` exists, and it holds the store's event log after the first commit

### Requirement: One leader holds a store

An open store SHALL hold the lock `leader.lock` in its folder for as long as it is open. weir SHALL refuse at once, with no wait, to open a store whose lock another opening holds, naming the folder.

#### Scenario: A second opening of a store
- **WHEN** a tool opens `notes_local` in a state folder where it is already open
- **THEN** weir refuses the second opening at once, saying that another leader holds the store and naming its folder, and the first stays open

#### Scenario: A store opened again after its end
- **WHEN** a tool shuts `notes_local` and then opens it again in the same state folder
- **THEN** the second opening takes the lock

### Requirement: A store keeps its client id in its folder

weir SHALL read the store's client id from `client-id` in its folder. Where the folder holds none, weir SHALL write the first client id that the tool gives, or else 32 random lowercase hex digits, whole, and use it from then on.

#### Scenario: A client id made at the first opening
- **WHEN** a tool opens `notes_local` for the first time and gives no first client id
- **THEN** the folder's `client-id` holds 32 lowercase hex digits, and the store's client id is the same

#### Scenario: A client id kept
- **WHEN** a tool opens `notes_local` again, giving another first client id
- **THEN** the store's client id is the one its folder already kept

#### Scenario: A first client id given
- **WHEN** a tool opens a store whose folder holds no `client-id`, giving the first client id `atlas`
- **THEN** the folder's `client-id` holds `atlas`, and the store's client id is `atlas`

### Requirement: A commit returns once the leader holds its events on disk

A commit SHALL take a tool's events in order, all or none, and SHALL return only once the store's leader holds them in its event log in the store's folder. A commit that the leader does not hold within 30 seconds, or that a stopped leader cannot hold, SHALL fail, naming the store and why.

#### Scenario: Events held across an end
- **WHEN** a tool commits two events to `notes_local`, shuts the store, and opens it again
- **THEN** the store holds the two events in the order of the commit

#### Scenario: A commit to a stopped leader
- **WHEN** a tool commits to a store whose leader has stopped
- **THEN** the commit fails, naming the store and the leader's cause

### Requirement: A store shuts once and then lets its lock go

An open store SHALL shut when its tool shuts it, or when the stop token that its tool gave is cancelled, whichever comes first, and SHALL shut once. Its session SHALL drain, its leader SHALL stop, and only then SHALL its lock go.

#### Scenario: A stop token cancelled
- **WHEN** the stop token that a tool gave at the opening of `notes_local` is cancelled
- **THEN** the store shuts, its lock goes, and a later opening of `notes_local` in the same state folder takes it

#### Scenario: A store shut, then its stop token cancelled
- **WHEN** a tool shuts `notes_local` and then cancels the stop token it gave
- **THEN** the store shuts once, and the cancel does nothing more

### Requirement: A store that a tool wrote before keeps its events

weir SHALL open a store whose folder an earlier opening of LiveStore's leader wrote, under another session or with no `client-id`, and SHALL give its events as written.

#### Scenario: A store that a tool opened on its own
- **WHEN** a store's folder holds events that LiveStore's in-process adapter committed under another session, and holds no `client-id`, and a tool opens it giving that client id as the first
- **THEN** the store holds those events, and a new commit follows them
