# Proposal

## Why

A store's tables come from its events by its tool's code. A release of
a tool can change that code and keep each table's columns, and a copy
that keeps its old rows then holds the answers of two builds in one
table. Every copy of a store's tables must name the build of the code
that filled them, and a copy that another build opens is built again
from the store's events before anything reads it
(`every-copy-of-a-stores-tables-names-the-build-that-filled-them@f82965193f80`).
LiveStore names a copy's tables file by a fingerprint of its tables'
columns, and of no code. So each store's schema holds one table more,
`build`, with no rows and one column whose default is the build's name
(`a-copy-names-its-build-by-the-default-of-an-empty-build-table@b6f5af0b5944`).
On a host, the build's name is the tool's revision and build
(`a-stores-build-is-a-digest-of-the-code-that-fills-its-tables@379cfc7db403`,
`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
`weir-resident` opens every tool's store on a host, and it adds no such
table today.

## What Changes

- `weir-resident` adds the table `build` to the schema of each store
  that a tool opens through it: no rows, and one text column, `name`,
  whose default is the build's name that the tool gives. No materializer
  writes the table, and no tool writes it itself.
- A tool gives its build at each opening of a store: its revision and
  what built it, the two parts of its `--version` line. The build's name
  is `revision <revision>, built by <built by>`. weir refuses a build
  whose revision or whose "built by" is empty, or holds a `'` or a
  control character, before it makes a folder.
- weir refuses a tool's schema that holds a table named `build` itself,
  before it makes a folder.
- A tool's new build opens a new tables file in the store's folder.
  LiveStore builds the tables again from the store's own log, on the
  host, and deletes the old file. The same build opens the same file.
- A host keeps every event of each store that it holds and never takes
  a snapshot's tables
  (`compaction-moves-old-events-to-the-archive@46ad0b89d2b1`, point 5):
  weir gives LiveStore no snapshot, and deletes no event.
- **BREAKING** `Opening::new` and `Opening::ledger` take the tool's
  build, and the store's schema as LiveStore's `SchemaBuilder` in place
  of a built `Arc<Schema>`, since a built schema takes no table more.
- **BREAKING** `weir_ledger::schema` gives a `SchemaBuilder`, and
  `weir_ledger::opening` takes the tool's build.
- **BREAKING** The kit's store takes its schema as a `SchemaBuilder`,
  and the kit gives a build of its own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tool-stores`: a tool gives its build at each opening; weir adds the
  table `build` with the build's name as its column's default; a build
  that does not fit, and a schema that holds `build` itself, are
  refused; a new build's tables are built again from the store's own
  log, and the same build keeps its tables file.
- `resident-test-kit`: the kit's store takes the test's schema and the
  kit's own build.
- `ledger-teams`: weir's opening of an account's ledger copy takes the
  tool's build.

## Impact

- `crates/weir-resident`: `src/store.rs` (the build, the opening, its
  refusals and the table), `src/kit/mod.rs` (the kit's build and
  store), `src/lib.rs` (the crate's docs), its `Cargo.toml`
  `description`; the tests in `src/tests/`, a new `src/tests/build.rs`
  among them, and `tests/cloud.rs`.
- `crates/weir-ledger`: `src/opening.rs` and `src/tests/read.rs`.
- `README.md`, the line of `weir-resident`.
- No dependency changes, and `Cargo.lock` is unchanged.
- Each tool that takes `weir-resident` gives its build at each opening,
  from its own build script's revision and build, in a change of its
  own when it next moves its pin of weir. The cloud adds the same table
  to its stores in `@boomdrive-cloud/store-tables`, in the cloud's own
  change.
