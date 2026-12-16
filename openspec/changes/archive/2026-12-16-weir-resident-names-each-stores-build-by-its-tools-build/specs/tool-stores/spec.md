## ADDED Requirements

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
