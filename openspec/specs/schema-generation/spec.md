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

Each event SHALL be a public struct named `<Name>` in its version's module, which derives LiveStore's `Event` under the event's name and serializes with serde. Its fields SHALL be the event's properties, each under its name in the schema. It SHALL ignore a field that the schema does not name, in the event and in each object beneath it.

#### Scenario: An event's definition
- **WHEN** weir's test builds the generated Rust of the event `v1.NoteWritten` with LiveStore's Rust client
- **THEN** it builds, and the struct `v1::NoteWritten` defines the event `v1.NoteWritten`

#### Scenario: An unknown field
- **WHEN** LiveStore's definition of `v1.NoteWritten` decodes an example of it that also holds a property its schema does not name, in the event, in its `author` and in its `body`
- **THEN** it reads the event, which writes itself as the example

### Requirement: The Rust types carry each value's shape

A text SHALL be `String`, an integer `i64`, a number `f64` and a boolean `bool`. A value or null, and a property that is not required, SHALL be an `Option`, and a property not required SHALL be left out of the JSON when it is `None`. An array SHALL be a `Vec`, a map a `BTreeMap` keyed by text, an `enum` an enum of its values, and a `oneOf` an enum tagged by its tag, whose objects may hold the tag alone. A shared definition SHALL be a type of its own.

#### Scenario: Each shape, both ways
- **WHEN** weir's test reads each example instance of the test schema through the Rust type of its event and writes it back
- **THEN** each instance comes back as the same JSON value

#### Scenario: An object of a union that holds its tag alone
- **WHEN** the generator writes the Rust of an event whose `by` is `{"is": "cloud"}` or `{"is": "host", "host": <text>}`
- **THEN** the Rust gives LiveStore a union of an object that holds `is` alone and an object that holds `is` and `host`

#### Scenario: A property not required, left out
- **WHEN** the Rust type of an event writes a value whose property that is not required is `None`
- **THEN** the JSON holds no such property

### Requirement: Each inline shape has a type of its own in Rust

An inline shape SHALL be named by the shape that holds it and its property. Where another shape would take that name too, each that stands in a case of a `oneOf` SHALL be named by its case as well, though their words are the same. A shared definition SHALL keep its name, and each reference to it SHALL give its one type. The generator SHALL refuse a version where two shapes that differ would still take one name, naming both.

#### Scenario: Two lists of one field in two cases
- **WHEN** a shared definition `answer` is a `oneOf` whose cases `refused` and `not_kept` each hold a `reason` with an `enum` of its own
- **THEN** the Rust has `AnswerRefusedReason` with the words of the first and `AnswerNotKeptReason` with the words of the second

#### Scenario: A list in one case alone
- **WHEN** the case `refused` alone holds a `reason` with an `enum`
- **THEN** the Rust names the list `AnswerReason`

#### Scenario: One list that two cases refer to
- **WHEN** the `reason` of both cases refers to the shared definition `why`
- **THEN** both cases hold the type `Why`

#### Scenario: Two lists that no case tells apart
- **WHEN** the shared definition `answer` is an object whose `reason` has an `enum`, and the shared definition `answer_reason` has another
- **THEN** the generator refuses the version, naming both

### Requirement: Each end's check of its version holds a value's limits

The Rust types SHALL carry no limit on a value: no `pattern`, `format`, length or bound. A value's limits SHALL be held by each end's check of the event against its version. At the Rust end, that check SHALL be the `check` that the generated Rust gives. The TypeScript SHALL carry the limits that its Effect Schema can carry.

#### Scenario: A text past its pattern, in Rust
- **WHEN** the Rust type of an event reads a text that its schema's `pattern` refuses
- **THEN** it reads the text as given

#### Scenario: A text past its pattern, checked
- **WHEN** the generated `check` holds to `v1.NoteWritten` a value whose `id` fails its pattern
- **THEN** it refuses the value, with one failure at `/id` of the keyword `pattern`

### Requirement: The TypeScript holds each event as LiveStore's synced event

The TypeScript output SHALL be one folder that holds `v<N>.ts` for each version. Each file SHALL import `Events` and `Schema` from `@livestore/livestore`, export each event as a constant named `<Name>`, made by `Events.synced` with the event's name and its Effect Schema, and export `events`, which holds each of them by `<Name>`.

#### Scenario: An event in TypeScript
- **WHEN** the generator writes the TypeScript of a schema whose version 1 holds `NoteWritten`
- **THEN** `v1.ts` exports `NoteWritten`, made by `Events.synced` with the name `v1.NoteWritten`, and `events` holds it as `NoteWritten`

#### Scenario: The generated TypeScript is typed
- **WHEN** weir's test type-checks the generated TypeScript of the test schema against `@livestore/livestore`
- **THEN** it passes with no error

### Requirement: The Effect Schema reads what the JSON Schema reads

Each event's Effect Schema SHALL decode each instance that the event's JSON Schema accepts with its formats checked, and refuse each instance that it refuses, for the shapes and the limits that a store's schema may use.

#### Scenario: The test schema's instances
- **WHEN** weir's tests hold each example instance of the test schema, and each instance it holds as refused, a text that is no date-time and an integer past 9007199254740991 among them, to its event's JSON Schema with its formats checked, and decode each with its event's Effect Schema
- **THEN** each example passes both, and each refused instance is refused by both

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

`Event` SHALL read an event from a name and its arguments as JSON. It SHALL leave out each property of the arguments that the event's version lacks, at any depth, and hold the rest to the event's file. It SHALL refuse a name of no event, and arguments whose rest the event's check refuses, as the check refuses it, before it reads them into the event's type.

#### Scenario: An example read
- **WHEN** weir's test reads `v1.NoteWritten` with an example of its file
- **THEN** it gives the variant `NoteWritten`, whose arguments are the example

#### Scenario: A property that the version lacks
- **WHEN** weir's test reads each event of the test schema with each instance that the check refuses for a property that the event's version lacks, and for nothing else
- **THEN** it gives the event, whose arguments are the instance without that property

#### Scenario: A refused instance not read
- **WHEN** weir's test reads each event of the test schema with each instance that the test schema holds as refused for more than a property that its version lacks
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

`Event` SHALL write itself as a JSON object of exactly `name` and `args`, and SHALL read that form through its read, so a form whose arguments the read refuses is not read. It SHALL refuse a form that holds another field beside the two.

#### Scenario: Written and read back
- **WHEN** weir's test writes the `Event` of an example of `v1.NoteArchived` and reads the form back
- **THEN** it gives an equal `Event`

#### Scenario: A written form of refused arguments
- **WHEN** weir's test reads the form whose `name` is `v1.NoteArchived` and whose `args` the event's read refuses
- **THEN** it refuses the form

#### Scenario: A written form with a third field
- **WHEN** weir's test reads the form of an example of `v1.NoteArchived` with a field `by` beside `name` and `args`
- **THEN** it refuses the form

### Requirement: The TypeScript checks each date-time

Each text whose `format` is `date-time` SHALL carry a check in the TypeScript that reads it as each end's check of an event reads it with its formats checked: RFC 3339's form, a day that its month holds, and a second of 60 only at 23:59 in UTC.

#### Scenario: The date-times read alike
- **WHEN** weir's tests put each text of the test schema's table of date-times in `written_at` of an example of `v1.NoteWritten`, and hold it to the event's JSON Schema with its formats checked and to its Effect Schema
- **THEN** both take each text that the table takes, and both refuse each text that it refuses

### Requirement: The emitter refuses what its TypeScript cannot check alike

The TypeScript emitter SHALL refuse a version that gives a `format` other than `date-time`, naming the field and the format, and a version with an integer whose `maximum` is missing or past 9007199254740991, naming the field. It names a field by its event's, its body's or its shared definition's name and its JSON Pointer, and writes no file.

#### Scenario: A format the emitter does not check
- **WHEN** the emitter writes the test schema with `{"type": "string", "format": "email"}` at `/properties/author/properties/email` of `v1.NoteWritten`
- **THEN** it fails, naming `v1.NoteWritten`, `/properties/author/properties/email` and `email`

#### Scenario: An integer with no maximum, in the emitter
- **WHEN** the emitter writes the test schema with `{"type": "integer", "minimum": 0}` at `/properties/words` of `v1.NoteWritten`, or with a shared definition `count` of `{"type": "integer"}`
- **THEN** it fails, naming `v1.NoteWritten` and `/properties/words`, or the shared definition `count`

#### Scenario: An integer past what JavaScript holds, in the emitter
- **WHEN** the emitter writes the test schema with `{"type": ["integer", "null"], "maximum": 9007199254740992}` at `/properties/words` of `v1.NoteWritten`
- **THEN** it fails, naming `v1.NoteWritten` and `/properties/words`

### Requirement: The Rust lists the events marked skippable

The `mod.rs` of a store's schema SHALL give the name `v<N>.<Name>` of each event that its file marks skippable, ordered by version and then by name, and no other name. Where no event is marked, it SHALL give an empty list.

#### Scenario: The test schema's marked events
- **WHEN** the generator writes the Rust of the test schema, whose `v1.NoteArchived` alone is marked skippable
- **THEN** `mod.rs` gives the one name `v1.NoteArchived` as marked skippable

#### Scenario: No event marked
- **WHEN** the generator writes the Rust of a store's schema that marks no event
- **THEN** `mod.rs` gives an empty list of the events marked skippable

#### Scenario: A mark put on alone
- **WHEN** `"x-skippable": true` is put on `v1/NoteWritten.schema.json`, the generated Rust is left as it was, and the check runs
- **THEN** it fails, naming `mod.rs` and `v1.rs`

### Requirement: The TypeScript holds each event's mark

Each `v<N>.ts` of a store's schema SHALL export `skippable`, which maps the name of each event of its version to `true` where its file marks it skippable, and to `false` where it does not.

#### Scenario: The map of marks
- **WHEN** the generator writes the TypeScript of the test schema, whose `v1.NoteArchived` alone is marked skippable
- **THEN** `v1.ts` exports `skippable`, which maps `v1.NoteArchived` to `true` and `v1.NoteWritten` to `false`, and nothing else, and `v2.ts` exports one that maps `v2.NoteWritten` to `false`, and nothing else

### Requirement: A writer makes an event only from fields that its version has

`Event` SHALL give a writer a way to make an event from a name and its arguments as JSON that leaves nothing out. It SHALL refuse arguments that hold a property that the event's version lacks, at any depth, naming the event and the place of each such property, and SHALL then refuse what the event's check refuses. Its refusal SHALL hold no value. The read that leaves such a property out SHALL stay as it is.

#### Scenario: A misspelt field
- **WHEN** weir's test makes `v1.NoteWritten` from an example of its file with a property `titel` beside the others
- **THEN** it refuses the arguments, naming `v1.NoteWritten` and the field `/titel`

#### Scenario: An example made
- **WHEN** weir's test makes each event of the test schema from an example of its file
- **THEN** it gives the event, whose arguments are the example

#### Scenario: The read beside it
- **WHEN** weir's test reads the arguments with the property `titel` that the writer's way refused
- **THEN** the read gives the event without the property

### Requirement: A store's Rust builds the checker of each event

The `mod.rs` of a store's schema SHALL give a call that builds the checker of a name `v<N>.<Name>` from the files that the version modules hold, as weir's one checker builds it. The generated Rust SHALL hold no static and keep no checker.

#### Scenario: The test schema's instances, by built checkers
- **WHEN** weir's test builds the checker of each event of the test schema with the generated call, and holds to it each example and each instance that the test schema holds as refused
- **THEN** each answer is the one that the generated `check` gives

#### Scenario: A checker of a name of no event
- **WHEN** weir's test asks the generated call for the checker of `v1.NoteDeleted`
- **THEN** it is refused, saying that the schema holds no `v1.NoteDeleted`

### Requirement: An event is read and written by held checkers

`Event` SHALL read an event, make a writer's event, check an event and give an event's LiveStore input by checkers that its caller holds. Each SHALL ask them for the checker of the event's own name, SHALL build none itself, and SHALL give the answer that its call without held checkers gives, a refusal's words among it. The calls without held checkers SHALL stay as they are.

#### Scenario: Both ways alike
- **WHEN** weir's test reads, writes, checks and gives the input of each event of the test schema, from each example and each refused instance, by held checkers and without them
- **THEN** each pair of answers is equal

#### Scenario: No checker built by the event
- **WHEN** weir's test reads the example of `v1.NoteWritten` 100 times by held checkers that count each checker they build
- **THEN** one checker is built
