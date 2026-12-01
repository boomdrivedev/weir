# schema-generation Specification

## Purpose
What weir's one generator writes from a store's schema: the tool's Rust event types for LiveStore's Rust client, the TypeScript events in Effect Schema with the permission map for the cloud and the page, and the check that fails where what is committed differs.

## Requirements

### Requirement: The Rust holds one module for each version

The Rust output SHALL be one folder that holds `v<N>.rs` for each version of the schema and `mod.rs`, which declares `pub mod v<N>;` for each version, in the versions' order. `v<N>.rs` SHALL hold the types of that version's events and of its shared definitions.

#### Scenario: Two versions in Rust
- **WHEN** the generator writes the Rust of a schema with versions 1 and 2
- **THEN** the folder holds `mod.rs`, `v1.rs` and `v2.rs`, and `mod.rs` declares `pub mod v1;` and then `pub mod v2;`

### Requirement: Each event is a LiveStore event in Rust

Each event SHALL be a public struct named `<Name>` in its version's module, which derives LiveStore's `Event` under the event's name and serializes with serde. Its fields SHALL be the event's properties, each under its name in the schema. It SHALL refuse a field that the schema does not name.

#### Scenario: An event's definition
- **WHEN** weir's test builds the generated Rust of the event `v1.NoteWritten` with LiveStore's Rust client
- **THEN** it builds, and the struct `v1::NoteWritten` defines the event `v1.NoteWritten`

#### Scenario: An unknown field
- **WHEN** the Rust type of `v1.NoteWritten` reads JSON that holds a property its schema does not name
- **THEN** it refuses the JSON

### Requirement: The Rust types carry each value's shape

A text SHALL be `String`, an integer `i64`, a number `f64` and a boolean `bool`. A value or null, and a property that is not required, SHALL be an `Option`, and a property not required SHALL be left out of the JSON when it is `None`. An array SHALL be a `Vec`, a map a `BTreeMap` keyed by text, an `enum` an enum of its values, and a `oneOf` an enum tagged by its tag. A shared definition SHALL be a type of its own.

#### Scenario: Each shape, both ways
- **WHEN** weir's test reads each example instance of the test schema through the Rust type of its event and writes it back
- **THEN** each instance comes back as the same JSON value

#### Scenario: A property not required, left out
- **WHEN** the Rust type of an event writes a value whose property that is not required is `None`
- **THEN** the JSON holds no such property

### Requirement: Each end's check of its version holds a value's limits

The Rust types SHALL carry no limit on a value: no `pattern`, `format`, length or bound. A value's limits SHALL be held by each end's check of the event against its version, which this capability does not write. The TypeScript SHALL carry the limits that its Effect Schema can carry.

#### Scenario: A text past its pattern, in Rust
- **WHEN** the Rust type of an event reads a text that its schema's `pattern` refuses
- **THEN** it reads the text as given

### Requirement: The TypeScript holds each event as LiveStore's synced event

The TypeScript output SHALL be one folder that holds `v<N>.ts` for each version. Each file SHALL import `Events` and `Schema` from `@livestore/livestore`, export each event as a constant named `<Name>`, made by `Events.synced` with the event's name and its Effect Schema, and export `events`, which holds each of them by `<Name>`.

#### Scenario: An event in TypeScript
- **WHEN** the generator writes the TypeScript of a schema whose version 1 holds `NoteWritten`
- **THEN** `v1.ts` exports `NoteWritten`, made by `Events.synced` with the name `v1.NoteWritten`, and `events` holds it as `NoteWritten`

#### Scenario: The generated TypeScript is typed
- **WHEN** weir's test type-checks the generated TypeScript of the test schema against `@livestore/livestore`
- **THEN** it passes with no error

### Requirement: The Effect Schema reads what the JSON Schema reads

Each event's Effect Schema SHALL decode each instance that the event's JSON Schema accepts and refuse each instance that it refuses, for the shapes and the limits that a store's schema may use.

#### Scenario: The test schema's instances
- **WHEN** weir's test decodes each example instance of the test schema, and each instance it holds as refused, with the Effect Schema of its event
- **THEN** each example decodes, and each refused instance is refused

### Requirement: The TypeScript holds each event's permission

Each `v<N>.ts` SHALL export `permissions`, which maps the name of each event of its version to the permission that its file names, as constant text.

#### Scenario: The permission map
- **WHEN** the generator writes the TypeScript of a version 1 whose `NoteWritten` names `note.write` and whose `NoteArchived` names `note.archive`
- **THEN** `v1.ts` exports `permissions`, which maps `v1.NoteWritten` to `note.write` and `v1.NoteArchived` to `note.archive`, and nothing else

### Requirement: What the generator writes is fixed by the schema

The generator SHALL write the same bytes from the same schema, wherever the schema's folder lies, on any machine and at any time. A file SHALL hold no path, time or host. Each file SHALL begin with a comment that says `weir schema gen` wrote it from its version, and that it is not edited by hand.

#### Scenario: Two folders, one schema
- **WHEN** the generator writes from one schema copied into two folders
- **THEN** each file it writes is the same, byte for byte, from both

#### Scenario: The comment at the top
- **WHEN** the generator writes `v1.rs` and `v1.ts`
- **THEN** each begins with a comment that names `weir schema gen` and version 1

### Requirement: The check fails where what is committed differs

The check SHALL compare what the generator would write with what each output folder holds, and write nothing. It SHALL fail, naming each file that differs, each file it would write that is missing, and each `v<N>` file that names no version of the schema. It SHALL pass where they are alike. It SHALL leave alone each other file of the folder.

#### Scenario: Alike
- **WHEN** the check reads a schema and the folders the generator wrote from it
- **THEN** it passes

#### Scenario: A file changed by hand
- **WHEN** one byte of a generated `v1.rs` is changed, and the check runs
- **THEN** it fails, naming `v1.rs`

#### Scenario: A version added to the schema alone
- **WHEN** the schema gains `v2`, and the output folders are left as they were
- **THEN** the check fails, naming `v2.rs` and `v2.ts` as missing, and `mod.rs` as differing

#### Scenario: A version left behind
- **WHEN** an output folder holds `v3.ts`, and the schema holds no version 3
- **THEN** the check fails, naming `v3.ts`

#### Scenario: A file of the tool's own
- **WHEN** the Rust output folder holds a file `README.txt` beside what the generator wrote
- **THEN** the check passes, and the file is left as it was
