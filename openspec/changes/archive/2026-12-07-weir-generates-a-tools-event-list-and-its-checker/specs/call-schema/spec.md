# Spec Delta

## MODIFIED Requirements

### Requirement: Each body is a plain Rust type

The Rust of a schema of calls SHALL be `mod.rs` and `v<N>.rs` for each version, as a store's are. Each body SHALL be a public struct named `<Name>` that serializes with serde, its fields its properties under their names in the schema, and that refuses a field the schema does not name. It SHALL derive no LiveStore event and implement no LiveStore trait, and SHALL need nothing but serde, serde_json and weir's one checker to build.

#### Scenario: A body in Rust
- **WHEN** weir's test builds the Rust of the test schema of calls, with serde, serde_json and weir's one checker alone
- **THEN** it builds, `v1::GreetRequest` reads its example and writes it back as the same JSON value, and the file names no LiveStore item

#### Scenario: An unknown field in a body
- **WHEN** the Rust type of `GreetRequest` reads JSON that holds a property its schema does not name
- **THEN** it refuses the JSON

## ADDED Requirements

### Requirement: The Rust of calls lists its bodies and checks each

The Rust of a schema of calls SHALL hold each version's files, list its versions and the name `v<N>.<Name>` of each body, and give `check`, as a store's Rust does. It SHALL declare no `Event`.

#### Scenario: The test schema of calls' lists
- **WHEN** the generator writes the Rust of the test schema of calls
- **THEN** `mod.rs` gives the version 1 and the names `v1.GreetAnswer` and `v1.GreetRequest`, in that order, and declares no `Event`

#### Scenario: The bodies' instances, in Rust
- **WHEN** weir's test holds each example of the test schema of calls, and each instance it holds as refused, to its body with the generated `check`
- **THEN** each example passes, and each refused instance is refused
