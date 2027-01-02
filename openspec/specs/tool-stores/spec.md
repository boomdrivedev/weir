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

### Requirement: A store's id gives back its store and its drive

The first `_` of a store's id SHALL end the store's name, and the drive's id SHALL stand whole after it, each `-` and `_` of its own in it. A tool's store of the host itself SHALL take `host` in the drive's place, and the ledger's copy of an account the account's id, each opened as any store is (`a-store-of-a-drive-is-named-by-its-store-and-its-drive`).

#### Scenario: A drive whose id holds an underscore
- **WHEN** a tool opens the store `notes` for the drive `field_work-2`
- **THEN** the store's id is `notes_field_work-2`

#### Scenario: A tool's store of the host
- **WHEN** a tool opens the store `notes` with `host` in the drive's place
- **THEN** the store's id is `notes_host`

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

### Requirement: A commit returns once the leader holds its events on disk

A commit SHALL take a tool's events in order, all or none, once each passes its checks (commit-checks), and SHALL return only once the store's leader holds them in its event log in the store's folder. A commit that the leader does not hold within 30 seconds SHALL fail, naming the store. Where the leader stops, each commit that waits on it and each later commit SHALL fail, naming the store and the leader's cause, without waiting out the 30 seconds, whether or not the store syncs.

#### Scenario: Events held across an end
- **WHEN** a tool commits two events to `notes_local`, shuts the store, and opens it again
- **THEN** the store holds the two events in the order of the commit

#### Scenario: A commit to a stopped leader
- **WHEN** a tool commits to a store whose leader has stopped
- **THEN** the commit fails, naming the store and the leader's cause

#### Scenario: A commit to a synced store whose leader stops
- **WHEN** a tool commits twice to `notes_<drive>`, whose backend is the cloud's object, and whose leader's materializer fails
- **THEN** each commit fails within 5 seconds, naming `notes_<drive>` and the materializer's failure

### Requirement: A store shuts once and then lets its lock go

An open store SHALL shut when its tool shuts it, or when the stop token that its tool gave is cancelled, whichever comes first, and SHALL shut once. Its session SHALL drain, its leader SHALL stop, and only then SHALL its lock go.

#### Scenario: A stop token cancelled
- **WHEN** the stop token that a tool gave at the opening of `notes_local` is cancelled
- **THEN** the store shuts, its lock goes, and a later opening of `notes_local` with the same folders takes it

#### Scenario: A store shut, then its stop token cancelled
- **WHEN** a tool shuts `notes_local` and then cancels the stop token it gave
- **THEN** the store shuts once, and the cancel does nothing more

### Requirement: A store's client id is the one its folder keeps

weir SHALL read the store's client id from `client-id` in its folder. Where the folder holds none, weir SHALL write 32 random lowercase hex digits, whole, and use them from then on. weir SHALL take no client id from its tool.

#### Scenario: A client id made at the first opening
- **WHEN** a tool opens `notes_local` for the first time
- **THEN** the folder's `client-id` holds 32 lowercase hex digits, and the store's client id is the same

#### Scenario: A client id kept
- **WHEN** a tool opens `notes_local`, shuts it, and opens it again
- **THEN** the store's client id is the one its folder kept at the first opening

#### Scenario: A client id that the folder holds before the first opening
- **WHEN** a tool opens `notes_local` whose folder already holds `client-id` with `atlas`
- **THEN** the store's client id is `atlas`, and the folder's `client-id` still holds `atlas`

### Requirement: A store's end returns once its folder's locks are free

The store's end SHALL wait until LiveStore's lock `eventlog.db.lock` in the store's folder is free, while `leader.lock` keeps a second leader out. It SHALL then unlock `leader.lock` for each copy of its descriptor before it closes it. So the store SHALL open again at once after its end, though a child that the process forked holds a copy of either lock.

#### Scenario: A store opened again right after its end
- **WHEN** a tool commits a note to `notes_local`, shuts the store, and opens it again at once
- **THEN** the shut succeeds, and the second opening opens the store with the note

#### Scenario: A forked child holds the store's locks across its end
- **WHEN** a child forked while `notes_local` is open holds a copy of each of the store's locks, the tool shuts the store, a second child forks while the end waits, and the first child then starts its program
- **THEN** the end does not return while the first child holds LiveStore's lock, the shut succeeds once the first child starts its program, and a new opening of `notes_local` opens the store though the second child still holds a copy of `leader.lock`

### Requirement: A store's end waits at most 5 seconds for LiveStore

The store's end SHALL wait at most 5 seconds for LiveStore to let the store's databases and its lock on the event log go. Where LiveStore's lock is still held at that bound, the end SHALL let `leader.lock` go all the same and return, and the tool's shut SHALL fail, naming the store's folder.

#### Scenario: LiveStore's lock still held at the bound
- **WHEN** a child forked while `notes_local` is open holds a copy of LiveStore's lock for more than 5 seconds after the tool shuts the store, and then starts its program and ends
- **THEN** the shut fails at 5 seconds, saying that LiveStore's lock `eventlog.db.lock` is still held and naming the store's folder, `leader.lock` is free, and a new opening of `notes_local` right after the child has ended opens the store with its note

### Requirement: A tool opens its store with the store as the cloud speaks it

A tool SHALL give, with its store's schema, the store as the cloud speaks it: the name `v<N>.<Name>` of each event that the cloud speaks, the store's builder of the checker of an event's version, and the field of each event that names its maker, a field within a field by both names with a dot between. weir SHALL check each commit to the store against it, and SHALL open no store without it.

#### Scenario: The test store as the cloud speaks it
- **WHEN** a tool opens the test store with each event name of its generated Rust as spoken and the test store's generated builder of checkers, and commits `v1.NoteWritten` with the id `note-0a1b2c3d` and the text `Milk.`
- **THEN** the store holds the note

### Requirement: A store's open waits at most 5 seconds for LiveStore's lock

Where LiveStore's lock `eventlog.db.lock` in the store's folder is held when a store opens, the opening SHALL wait until it is free, while `leader.lock` keeps a second leader out, at most 5 seconds, as the store's end does. Where the lock is still held at that bound, the opening SHALL let `leader.lock` go and fail, naming LiveStore's lock, how long it waited and the store's folder.

#### Scenario: A store opened while a child holds LiveStore's lock
- **WHEN** the end of `notes_local` let `leader.lock` go at its bound while a child forked while the store was open holds a copy of LiveStore's lock, the tool opens `notes_local` again, and the child then starts its program
- **THEN** the opening does not return while the child holds LiveStore's lock, and it opens the store with its note once the child has started its program

#### Scenario: LiveStore's lock still held at the open's bound
- **WHEN** a child holds a copy of LiveStore's lock in `notes_local` for more than 5 seconds after the tool opens the store
- **THEN** the opening fails at 5 seconds, saying that LiveStore's lock `eventlog.db.lock` is still held after 5 seconds and naming the store's folder, and `leader.lock` is free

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

### Requirement: An opening that cannot look for a store's folder is refused

Where weir cannot tell whether the data folder or the state folder holds `stores/<store id>/`, weir SHALL refuse the opening, naming the folder it could not look for, and SHALL make no folder and take no lock.

#### Scenario: A data folder whose stores is a file
- **WHEN** the data folder holds a file named `stores`, and a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>`
- **THEN** weir refuses the opening, naming `<data>/stores/notes_<drive>`, and `<state>/stores/notes_<drive>/` is not there

### Requirement: A tool reads the events of its store's log by name

An open store SHALL give each event of its log whose name is one that its tool asks for, in the log's order, with the event's number, name and arguments, and every such event however long the log is. A store that is shut SHALL refuse the read, naming the store.

#### Scenario: Events read by name
- **WHEN** a tool commits `v1.NoteWritten` of `note-1`, `v1.NoteArchived` of `note-1` and `v1.NoteWritten` of `note-2` to `notes_local`, and asks for `v1.NoteWritten`
- **THEN** it reads the two `v1.NoteWritten`, of `note-1` and then of `note-2`, each with its number in the log, the first's lower

#### Scenario: A long log
- **WHEN** a tool commits 250 `v1.NoteWritten` to `notes_local` and asks for `v1.NoteWritten`
- **THEN** it reads all 250, in the order it committed them

#### Scenario: A name that no event holds
- **WHEN** a tool commits `v1.NoteWritten` of `note-1` to `notes_local` and asks for `v1.NoteArchived`
- **THEN** it reads no event

#### Scenario: A store that is shut
- **WHEN** a tool shuts `notes_local` and then asks it for `v1.NoteWritten`
- **THEN** the read is refused, naming `notes_local`

### Requirement: A tool reads its store's whole history

An open store SHALL give its history, the events that its head counts, in the log's order, each with its number, its parent's, its name, its arguments, and the client and session that wrote it. A store with no backend SHALL give every event of its log. A store that is shut SHALL refuse the read, naming the store.

#### Scenario: The history of a store with no backend
- **WHEN** a tool commits `v1.NoteWritten` of `note-1` and of `note-2` to `notes_local`, and asks for its history
- **THEN** it reads the two events, numbered 1 and 2, whose parents are 0 and 1

### Requirement: A tool gives its build at each opening of a store

A tool SHALL give weir its build at each opening of a store: its revision and what built it, the two parts of its `--version` line. The build's name SHALL be `revision <revision>, built by <built by>`. weir SHALL refuse a build whose revision or whose built by is empty, or holds a `'` or a control character, naming the build, before it makes a folder or takes a lock.

#### Scenario: A build's name
- **WHEN** a tool opens `notes_local` with the revision `47799db3` built by `rustc 1.91.0 (f8297e351 2025-10-28) for aarch64-apple-darwin`
- **THEN** the build's name is `revision 47799db3, built by rustc 1.91.0 (f8297e351 2025-10-28) for aarch64-apple-darwin`

#### Scenario: Every revision and every built by
- **WHEN** a tool gives any revision and any built by
- **THEN** weir takes the build exactly where neither is empty and neither holds a `'` or a control character, and the build's name is `revision <revision>, built by <built by>`

#### Scenario: A build that does not fit
- **WHEN** a tool opens `notes_local` with an empty revision, or built by `it's`
- **THEN** weir refuses the build, naming it, and makes no folder

### Requirement: Each store holds the table build

weir SHALL add to the schema of each store that a tool opens one table, `build`, with one text column, `name`, whose default is the build's name. No event SHALL write a row of the table, so it SHALL hold no row.

#### Scenario: The table of a store
- **WHEN** a tool opens `notes_local` with the revision `a1` built by `b1`, and commits the note `n1`
- **THEN** the store's tables hold `notes` with `n1`, and `build` with no row, whose column `name` has the default `revision a1, built by b1`

### Requirement: A schema that holds the table build itself is refused

weir SHALL refuse an opening whose schema already holds a table named `build`, naming the table, before it makes a folder or takes a lock.

#### Scenario: A tool's schema with a table build
- **WHEN** a tool opens `notes_local` with a schema that holds a table `build` of its own
- **THEN** weir refuses the opening, naming the table `build`, and makes no folder

### Requirement: A new build builds a store's tables again from its own log

A store's folder SHALL hold one tables file, whose name changes with the build's name. Where a tool opens a store with a build other than the one that last opened it, the opening SHALL build the store's tables again from the events of the store's own log on the host, before any read, and SHALL delete the other build's tables file. Where the same build opens it again, the opening SHALL keep its tables file.

#### Scenario: The same build again
- **WHEN** a tool opens `notes_local` with the revision `a1`, commits the note `n1`, shuts the store, and opens it again with the same build
- **THEN** the store's folder holds one `state*.db` file, the one that the first opening made, and the store's tables hold `n1`

#### Scenario: A new build of a store with no backend
- **WHEN** a tool opens `notes_local`, which has no backend, with the revision `a1`, commits the note `n1`, shuts the store, and opens it again with the revision `a2`
- **THEN** the store's folder holds one `state*.db` file, not the one that the first opening made, and the store's tables hold `n1`

### Requirement: A host keeps every event of its store and takes no snapshot's tables

weir SHALL open each store with no snapshot of tables, and SHALL delete no event of a store's log. A store's tables on a host SHALL come only from the events of its own log, by the code of the tool that opens it.

#### Scenario: Builds that open a store in turn
- **WHEN** a tool commits the notes `n1` and `n2` to `notes_local` with the revision `a1`, opens it with the revision `a2` and commits `n3`, and opens it again with the revision `a1`
- **THEN** the store's log holds the three events in the order committed, and the store's tables hold `n1`, `n2` and `n3`

### Requirement: A store takes an event that holds a property its schema lacks

Where a store's object gives an event that holds a property that the tool's schema lacks, the store SHALL take the event, write its tables from the rest of it, and keep the event in its log as the object gave it. The store's sync SHALL go on past the event.

#### Scenario: A property that the tool's schema lacks
- **WHEN** the fake cloud writes `v1.NoteWritten` with a property `mood` that the test store's schema lacks and then a second `v1.NoteWritten` without it, and a tool opens a copy of the store
- **THEN** the copy's tables hold both notes, and its log holds the first event with its `mood`

### Requirement: An event that its type does not read shuts no store

Where a tool registers an event by weir's `materialize!` and the store's log holds one whose arguments the event's type does not read, since a field is missing or of another type, the store SHALL write no row for it, keep it in its log as it came, and go on with the next event and with its sync. The event SHALL keep its name and its schema's hash in LiveStore. A materializer that fails on an event that its type reads SHALL still shut the store.

#### Scenario: Events with a missing and a mistyped field
- **WHEN** the fake cloud writes a `v1.NoteWritten` with no `text`, one whose `text` is a number and then a good one, and a tool opens a copy of the store
- **THEN** the copy stays open, its tables hold the good note alone, and its log holds the three events as the cloud wrote them

#### Scenario: A new build over such a log
- **WHEN** a tool opens that copy again with a new build, and the cloud answers no pull
- **THEN** the copy opens, and its tables hold the good note alone

### Requirement: A store names each event that its version does not take

An open store SHALL give each event of its log whose name the cloud speaks and whose arguments its version refuses, in the log's order, with its number, its name, and each place and keyword that fails, and no value of it. A property that the version lacks SHALL be no fault. A store that is shut SHALL refuse the read, naming the store.

#### Scenario: The two that do not read
- **WHEN** a copy's log holds a `v1.NoteWritten` with no `text`, one whose `text` is a number, and a good one with a property that its version lacks
- **THEN** the store names the first with the keyword `required` and the second with `/text` and the keyword `type`, and not the third

#### Scenario: A store that is shut
- **WHEN** a tool shuts the copy and then asks which events its version does not take
- **THEN** the read is refused, naming the copy

### Requirement: A tool that takes a new set reads what its older set lacked

Where a tool opens a store with a new build whose schema gives an event a property that the build before lacked, the opening SHALL build the store's tables again from its log, so that they hold the property of each event that the log holds with it, those taken before the new build among them.

#### Scenario: A set that gains a property
- **WHEN** a tool with the revision `a1` holds a copy whose log has `v1.NoteWritten` with a property `mood` that its schema lacks, shuts it, and opens it with the revision `a2`, whose schema gives `v1.NoteWritten` an optional `mood` that its tables keep
- **THEN** the copy's tables hold the note with its `mood`

### Requirement: A tool reads a store's log with no way to write

An open store SHALL give a tool its log to read alone: the events between two numbers, by name where the tool asks, each with its number and the client that wrote it, the rows that a statement of SQL reads, and the state of its sync as it changes. A statement that would write SHALL be refused before it runs. A store whose shut has begun SHALL give no log.

#### Scenario: Events between two numbers
- **WHEN** `notes_local` holds four events, and a tool reads its log after 1 and up to 3
- **THEN** it gets the events 2 and 3

#### Scenario: A count by SQL
- **WHEN** `notes_local` holds three events, and a tool asks the log for the count of its events by SQL
- **THEN** it gets 3

#### Scenario: A statement that writes
- **WHEN** a tool gives the log a statement that inserts an event, and one that deletes the events
- **THEN** each is refused, and the log holds the events that it held

#### Scenario: The sync's state
- **WHEN** a store's object takes an event that waits to go
- **THEN** the sync's state that the tool follows moves, and holds no event that waits

#### Scenario: A store that is shut
- **WHEN** a tool shuts `notes_local` and then asks for its log
- **THEN** it gets none

### Requirement: An open store builds each event kind's checker once

An open store SHALL build the checker of an event kind at the first use of the kind, and SHALL hold it for each later use while the store is open. It SHALL build none for an event. It SHALL give its checkers to its tool, so that the tool's reads and the store's commits use the same ones. It SHALL hold nothing for a name whose checker is refused.

#### Scenario: A thousand events of three kinds, read twice
- **WHEN** a tool commits 1,000 events of three kinds to an open store in one commit, and reads each of them from the store's log twice by the store's checkers
- **THEN** three checkers were built

#### Scenario: Two open stores
- **WHEN** a tool opens two stores with one builder and commits an event of one kind to each
- **THEN** two checkers were built, one for each store

#### Scenario: A first use by many threads
- **WHEN** eight threads ask one store's checkers for one kind at the same time
- **THEN** one checker was built, and each thread has it

#### Scenario: A name of no event
- **WHEN** a tool asks a store's checkers for `v9.NoteWritten`, which the store's schema lacks
- **THEN** it is refused, saying that the schema holds no `v9.NoteWritten`, and the store holds no checker more

#### Scenario: A refusal at the commit
- **WHEN** a tool commits to an open store an event that its schema refuses, and then the same event again
- **THEN** both commits are refused with the same words, those of the check of one value
