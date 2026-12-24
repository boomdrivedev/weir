# call-schema Specification

## Purpose
The form of a schema of calls, the bodies of a tool's calls to the cloud's Worker in closed JSON Schema with one folder for each version, and what weir's one generator writes from it: plain Rust types for the tool and Effect Schema for the cloud.

## Requirements

### Requirement: A schema of calls has a store's schema's form, with no permission

weir SHALL read a schema of calls by every rule of a store's schema: its version folders, one file `<Name>.schema.json` for each body, at most one `shared.schema.json`, closed JSON Schema of draft 2020-12, the keywords, the types and the references. A body SHALL name no permission and hold no skippable mark: weir SHALL refuse `x-permission` and `x-skippable` in it as keywords outside the set, naming the file and the place.

#### Scenario: A body read
- **WHEN** weir reads the test schema of calls, whose version 1 holds `GreetRequest`, `GreetAnswer` and `shared.schema.json`
- **THEN** it takes the schema, with the bodies `GreetRequest` and `GreetAnswer` in version 1

#### Scenario: A body that names a permission
- **WHEN** weir reads a schema of calls whose body's file holds `"x-permission": "greet.send"` at its root
- **THEN** it refuses the schema, naming the file, its root as the place and `x-permission`

#### Scenario: A store's schema read as a schema of calls
- **WHEN** weir reads the test schema of a store as a schema of calls
- **THEN** it refuses the schema, naming each event's file and `x-permission`

#### Scenario: A body marked skippable
- **WHEN** weir reads a schema of calls whose body's file holds `"x-skippable": true` at its root
- **THEN** it refuses the schema, naming the file, its root as the place and `x-skippable`

### Requirement: Each body is a plain Rust type

The Rust of a schema of calls SHALL be `mod.rs` and `v<N>.rs` for each version, as a store's are. Each body SHALL be a public struct named `<Name>` that serializes with serde, its fields its properties under their names in the schema, and that refuses a field the schema does not name. It SHALL derive no LiveStore event and implement no LiveStore trait, and SHALL need nothing but serde, serde_json and weir's one checker to build.

#### Scenario: A body in Rust
- **WHEN** weir's test builds the Rust of the test schema of calls, with serde, serde_json and weir's one checker alone
- **THEN** it builds, `v1::GreetRequest` reads its example and writes it back as the same JSON value, and the file names no LiveStore item

#### Scenario: An unknown field in a body
- **WHEN** the Rust type of `GreetRequest` reads JSON that holds a property its schema does not name
- **THEN** it refuses the JSON

### Requirement: Each body is an Effect Schema in TypeScript

The TypeScript of a schema of calls SHALL be `v<N>.ts` for each version. Each file SHALL import `Schema` from `effect`, define each shared definition, and export each body as a constant named `<Name>`, its Effect Schema. It SHALL export no event and no permission, and each body's Effect Schema SHALL decode what its JSON Schema takes and refuse what it refuses.

#### Scenario: A body in TypeScript
- **WHEN** the generator writes the TypeScript of the test schema of calls
- **THEN** `v1.ts` imports `Schema` from `effect`, exports `GreetRequest` and `GreetAnswer`, and exports neither `events` nor `permissions`

#### Scenario: The bodies' instances
- **WHEN** weir's test decodes each example of the test schema of calls, and each instance it holds as refused, with the Effect Schema of its body
- **THEN** each example decodes, and each refused instance is refused

#### Scenario: The generated TypeScript of calls is typed
- **WHEN** weir's test type-checks the generated TypeScript of the test schema of calls against `effect`
- **THEN** it passes with no error

### Requirement: A file of calls says what wrote it

Each file that the generator writes from a schema of calls SHALL begin with a comment that says `weir schema gen` wrote it from that version of a schema of calls, and that it is not edited by hand. The same schema SHALL give the same bytes wherever its folder lies.

#### Scenario: The comment of a file of calls
- **WHEN** the generator writes `v1.rs` and `v1.ts` from the test schema of calls
- **THEN** each begins with a comment that names `weir schema gen`, version 1 and a schema of calls

#### Scenario: Two folders, one schema of calls
- **WHEN** the generator writes the Rust of the test schema of calls from two folders that hold it
- **THEN** each file is the same, byte for byte, from both

### Requirement: The check holds a schema of calls as it holds a store's

The generator's check SHALL compare what it would write from a schema of calls with what each output folder holds, by the same rules as for a store's schema.

#### Scenario: The committed Rust of calls
- **WHEN** the check reads the test schema of calls and the Rust committed from it
- **THEN** it passes

### Requirement: The Rust of calls lists its bodies and checks each

The Rust of a schema of calls SHALL hold each version's files, list its versions and the name `v<N>.<Name>` of each body, and give `check`, as a store's Rust does. It SHALL declare no `Event`.

#### Scenario: The test schema of calls' lists
- **WHEN** the generator writes the Rust of the test schema of calls
- **THEN** `mod.rs` gives the version 1 and the names `v1.GreetAnswer` and `v1.GreetRequest`, in that order, and declares no `Event`

#### Scenario: The bodies' instances, in Rust
- **WHEN** weir's test holds each example of the test schema of calls, and each instance it holds as refused, to its body with the generated `check`
- **THEN** each example passes, and each refused instance is refused
