# Spec Delta

## ADDED Requirements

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
