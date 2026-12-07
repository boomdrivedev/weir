# Proposal

## Why

weir's generator writes a store's Rust event types, but the rest of a
tool's events is still written by hand. Each tool lists its events and
the files of its schema by hand, and checks an event against its
version with a checker of its own. A new version means about six edits
in each tool, and the hand-written checkers already differ: one checks
`date-time` and another does not. Finding 11 of the cloud's review of
flume's store
(`boomdrive-cloud design/research/2026-12-07-flume-store-pattern-review.html`)
asks that weir's generator write the event list and give the checker,
before a second store copies the pattern. One generator owns what a
store's schema gives each side
(`each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`).

## What Changes

- A new crate, `weir-instance`, holds the one checker of a value
  against its version: an event against its store's schema, or a body
  against its schema of calls. It checks the limits that the Rust types
  do not carry, `date-time` among them. It fetches nothing, and its
  refusal gives the place and the keyword of each failure, and none of
  the value's text.
- The Rust that `weir schema gen` writes holds each version's files,
  the list of the schema's versions and of its events or bodies by
  name, and `check`, which holds a value to its version through
  `weir-instance`.
- For a store's schema, the Rust also holds `Event`: one enum with a
  variant for each event of each version. It reads an event from its
  name and its arguments only once the event passes its check, and it
  gives LiveStore's input of an event only once the event passes its
  check.
- weir refuses a store's schema in which two events would take one
  variant of `Event`.
- `weir-attach` checks each body through its generated `check`, and
  holds no schema file and no checker of its own. weir-schema's tests
  hold the test schemas' instances through `weir-instance`.
- **BREAKING** for a crate that builds the generated Rust: the Rust of
  a store's schema needs `serde_json` and `weir-instance` beside
  LiveStore and serde, and the Rust of a schema of calls needs them
  beside serde.

## Capabilities

### New Capabilities

- `instance-check`: the one checker of an event or a body against its
  version, in `weir-instance`: what it passes and refuses, how it reads
  a version's shared definitions, and the form of a refusal.

### Modified Capabilities

- `schema-generation`: the Rust holds each version's files, the lists
  of versions and events, `check` and `Event`; the Rust end's check of
  a value's limits is now written by the generator.
- `store-schema`: a schema in which two events would take one variant
  of `Event` is refused.
- `call-schema`: the Rust of calls lists its bodies and checks a body
  against its version, and needs `serde_json` and `weir-instance`
  beside serde.

## Impact

- New `crates/weir-instance`, a member of the workspace and a moon
  project of its own.
- `crates/weir-schema`: `src/rust.rs` writes the new parts, `src/check.rs`
  refuses two events of one variant, the fixtures' Rust under
  `tests/fixtures/` is written again, and the tests build and run it.
- `crates/weir-attach`: `src/bodies/` is written again, and
  `src/bodies.rs` checks through it.
- `crates/weir-resident`: its test store's Rust,
  `tests/fixtures/test-store/rust`, is written again.
- No change to the TypeScript, nor to `weir schema gen` and
  `weir schema check`'s options.
- Each tool that commits events moves to the generated `Event` and
  `check`, and deletes its own list and checker, when it takes weir's
  revision. That is each tool's change, in its own repository.
