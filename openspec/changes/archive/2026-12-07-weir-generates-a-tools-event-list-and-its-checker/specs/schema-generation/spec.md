# Spec Delta

## MODIFIED Requirements

### Requirement: Each end's check of its version holds a value's limits

The Rust types SHALL carry no limit on a value: no `pattern`, `format`, length or bound. A value's limits SHALL be held by each end's check of the event against its version. At the Rust end, that check SHALL be the `check` that the generated Rust gives. The TypeScript SHALL carry the limits that its Effect Schema can carry.

#### Scenario: A text past its pattern, in Rust
- **WHEN** the Rust type of an event reads a text that its schema's `pattern` refuses
- **THEN** it reads the text as given

#### Scenario: A text past its pattern, checked
- **WHEN** the generated `check` holds to `v1.NoteWritten` a value whose `id` fails its pattern
- **THEN** it refuses the value, with one failure at `/id` of the keyword `pattern`

## ADDED Requirements

### Requirement: Each version's module holds its files

Each `v<N>.rs` SHALL hold the text of each file of its version, each event's file and `shared.schema.json`, as the schema's folder holds it. A change to any file of a version, a limit's alone among them, SHALL change what the generator writes for `v<N>.rs`.

#### Scenario: A limit changed alone
- **WHEN** the `maxLength` of `title` in `v1/NoteWritten.schema.json` changes, the generated folder is left as it was, and the check runs
- **THEN** it fails, naming `v1.rs`

### Requirement: The Rust lists the schema's versions and its events

`mod.rs` SHALL give the number of each version of the schema, in order, and the name `v<N>.<Name>` of each event, ordered by version and then by name.

#### Scenario: The test schema's lists
- **WHEN** the generator writes the Rust of the test schema, whose version 1 holds `NoteArchived` and `NoteWritten` and whose version 2 holds `NoteWritten`
- **THEN** `mod.rs` gives the versions 1 and 2, and the names `v1.NoteArchived`, `v1.NoteWritten` and `v2.NoteWritten`, in that order

### Requirement: The Rust checks a value against its version

`mod.rs` SHALL give `check`, which holds a name `v<N>.<Name>` and a JSON value to that version's file as weir's one checker does, with the files that the version modules hold, and gives the checker's answer.

#### Scenario: The test schema's instances, in Rust
- **WHEN** weir's test holds each example of the test schema, and each instance it holds as refused, to its event with the generated `check`
- **THEN** each example passes, and each refused instance is refused

### Requirement: A store's Rust holds each event in one enum

The `mod.rs` of a store's schema SHALL declare `Event`, with one variant for each event of each version, which holds the event's type. The variant SHALL be named `<Name>` for the lowest version that holds an event `<Name>`, and `V<N><Name>` for each later version `<N>` that holds it, so a version added renames no variant.

#### Scenario: The test schema's variants
- **WHEN** the generator writes the Rust of the test schema
- **THEN** `Event` has the variants `NoteArchived` of `v1::NoteArchived`, `NoteWritten` of `v1::NoteWritten` and `V2NoteWritten` of `v2::NoteWritten`

#### Scenario: A version added
- **WHEN** the test schema gains a version 3 that holds `NoteWritten`, and the generator writes its Rust
- **THEN** `Event` has the variants `NoteArchived`, `NoteWritten`, `V2NoteWritten` and `V3NoteWritten`

### Requirement: An event gives its name, its version and its arguments

`Event` SHALL be made from each event's type. An `Event` SHALL give its name `v<N>.<Name>`, its version's number, and its arguments as the JSON that its type writes. Two `Event`s SHALL be equal where their names and their arguments are equal.

#### Scenario: An event's parts
- **WHEN** weir's test makes an `Event` from a `v2::NoteWritten` of the test schema's example
- **THEN** it gives the name `v2.NoteWritten`, the version 2 and the example as its arguments

### Requirement: An event is read only once it passes its check

`Event` SHALL read an event from a name and its arguments as JSON. It SHALL refuse a name of no event, and arguments that the event's check refuses, as the check refuses them, before it reads them into the event's type.

#### Scenario: An example read
- **WHEN** weir's test reads `v1.NoteWritten` with an example of its file
- **THEN** it gives the variant `NoteWritten`, whose arguments are the example

#### Scenario: A refused instance not read
- **WHEN** weir's test reads `v1.NoteArchived` with an instance that the test schema holds as refused
- **THEN** it refuses the instance, with each failure that the check gives

#### Scenario: A name of no event
- **WHEN** weir's test reads `v1.NoteDeleted`
- **THEN** it refuses the name, saying that the schema holds no `v1.NoteDeleted`

### Requirement: An event's LiveStore input is given only once it passes its check

`Event` SHALL give LiveStore's input of an event, its name and its arguments, only once the event passes its check, and SHALL otherwise refuse the event as the check refuses it.

#### Scenario: An event made past its limit
- **WHEN** weir's test makes a `v1::NoteWritten` in Rust whose `title` is longer than the file's `maxLength`, and asks the `Event` of it for LiveStore's input
- **THEN** it refuses the event, with one failure at `/title` of the keyword `maxLength`

#### Scenario: An event that passes
- **WHEN** weir's test asks for LiveStore's input of the `Event` of an example of `v1.NoteWritten`
- **THEN** it gives the name `v1.NoteWritten` and the example as its arguments

### Requirement: An event's written form is its name and its arguments

`Event` SHALL write itself as a JSON object of exactly `name` and `args`, and SHALL read that form through its read, so a form whose arguments the check refuses is not read.

#### Scenario: Written and read back
- **WHEN** weir's test writes the `Event` of an example of `v1.NoteArchived` and reads the form back
- **THEN** it gives an equal `Event`

#### Scenario: A written form of refused arguments
- **WHEN** weir's test reads the form whose `name` is `v1.NoteArchived` and whose `args` the test schema holds as refused
- **THEN** it refuses the form
