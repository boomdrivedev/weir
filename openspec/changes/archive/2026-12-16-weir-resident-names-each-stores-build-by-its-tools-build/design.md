# Design

## Context

See proposal.md, Why. `weir-resident` today:

- `src/store.rs`: `Opening { folders, name, drive, schema: Arc<Schema>, spoken, attached, given }`,
  made by `Opening::new(folders, name, drive, schema, spoken)` and
  `Opening::ledger(folders, account, schema, spoken)`. `open_with`
  checks the name and the drive, works out the backend, finds and makes
  the folder, takes `leader.lock`, waits for LiveStore's lock, reads the
  client id, and boots LiveStore through `InMemoryAdapter` with
  `Storage::Folder` and `..InMemoryAdapter::default()`, so with no
  `import_snapshot`, and `create_store(StoreOptions::new(opening.schema, …))`.
- `src/kit/mod.rs`: `Kit::store(schema: Arc<Schema>, spoken)` opens
  `kit_local` through `Opening::new`.
- `crates/weir-ledger/src/opening.rs`: `schema() -> Arc<Schema>`, each
  ledger event with a materializer that writes nothing and no table, and
  `opening(folders, account) -> Opening`.

LiveStore's Rust crates, at the revision that weir's workspace pins
(`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`),
already do the rest of the work:

- `livestore-sqlite`'s `LeaderDb::open_folder` names the tables file
  `state<state hash>.db`, where the hash covers each table's name and
  each column's name, type, key, nullability and default, through
  `livestore_schema::fingerprint`. A default given as a value enters the
  hash with its value; a default given as a thunk enters it as
  `runtime-default`, with no value.
- A new name opens an empty file. `boot_with` finds no completed state
  and rebuilds the tables from `eventlog.db`, and `open_folder` then
  deletes each other `state*.db` of the folder.
- `livestore_schema::Schema` keeps its tables private and takes no table
  once built. `SchemaBuilder::table` is the one way to add a table, and
  `Schema::tables()` reads them back.
- `Column::spec` writes a text default into the table's DDL as
  `default '<value>'`, with no escape of a `'`.

Each tool of the family prints `revision <revision>, built by <rustc -V> for <target>`
after its name for `--version`, from its build script
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`;
weir's own `VERSION_LINE` in `crates/weir/src/main.rs`).

Claims in Boom that this design relies on, as `boom query --path`
gives them for `crates/weir-resident/src/store.rs` and the files beside
it:

- `every-copy-of-a-stores-tables-names-the-build-that-filled-them@f82965193f80`:
  each host's copy names its build, and a copy that another build opens
  is built again from the store's events before a read.
- `a-copy-names-its-build-by-the-default-of-an-empty-build-table@b6f5af0b5944`:
  the table `build`, its one column `name` and its default; point 4,
  `weir-resident` adds it to the schema that each tool gives, and no
  tool writes it itself.
- `a-stores-build-is-a-digest-of-the-code-that-fills-its-tables@379cfc7db403`:
  on a host, the build's name is the tool's revision and build, taken
  in the binary.
- `compaction-moves-old-events-to-the-archive@46ad0b89d2b1`, point 5: a
  host keeps every event of each store that it holds and never takes a
  snapshot's tables. `no-event-is-deleted@e4331a325d5f`.
- `read-tables-change-only-with-their-events@e627dd14db11`: no
  materializer writes `build`, so it holds no row and changes with no
  event.
- `tables-are-livestores-wherever-they-are-read@d591d82419d0`: a host's
  tables are LiveStore's, made by weir's LiveStore crates.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`:
  every tool's store on a host opens through `weir-resident`, so one
  place adds the table for every tool.
- `a-reader-ignores-properties-its-pinned-set-lacks@6ccaf246650b`: a
  tool that takes a new set builds its tables again from its log. A new
  pin of a set is a new revision, so the new build gives it.
- `weir-residents-kit-makes-a-unit-test-the-easy-test@370ebe06a494`:
  the kit opens a store for a test through the same opening.
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`: the fit
  of a build is one property test.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f`: the build's code,
  its tests and its examples name no tool.

## Goals / Non-Goals

**Goals:**

- Every store that a tool opens on a host through `weir-resident`, the
  ledger's copy and a kit's store among them, holds the table `build`
  with the tool's build's name, so LiveStore keeps one tables file for
  each build and builds a new build's tables from the host's own log.
- One place forms the build's name and adds the table, for every tool.

**Non-Goals:**

- The cloud's stores, the page's copy, a store's object and its
  snapshots: `@boomdrive-cloud/store-tables` adds the same table there,
  in the cloud's change.
- Each tool's own build script and its call of the new opening: each
  tool gives its build in its own change when it next moves its pin of
  weir.
- Compaction, the archive and snapshots: the host never takes them, and
  `weir-resident` adds no code for them.

## Decisions

### 1. weir-resident adds the table at the opening

`open_with` adds `build` to the tool's schema before it boots LiveStore,
for every store, the ledger's copy and a kit's store among them. The
tool gives its build, and never the table.

- Not taken: each tool adds a `build` table that weir gives it. A tool
  can then forget it or write it, and the claim's point 4 says weir adds
  it and no tool writes it.
- Not taken: a check of weir's own beside LiveStore at each open, or a
  patch of LiveStore that puts the build into its file name. The claim
  rejects both, and LiveStore's own rebuild already does the work.

### 2. The opening takes a SchemaBuilder

`Opening.schema` becomes `livestore_schema::SchemaBuilder`, and
`Opening::new` and `Opening::ledger` take one. `open_with` calls
`.table(build_table(&build)).build()` and passes the `Arc<Schema>` to
`create_store` as it does today.

- Not taken: keep `Arc<Schema>` and rebuild a schema from it. LiveStore
  gives no builder method that takes a built schema's events and their
  materializers back.
- Not taken: a closure that builds the schema. It gives weir nothing
  that a builder does not, and it is one more type for each tool.

### 3. A build is a revision and what built it

`store::Build { revision, built_by }`, made by
`Build::new(revision, built_by)`, the two values that a tool's build
script gives its `--version` line. Its name is
`revision <revision>, built by <built by>`, the same words that each
tool prints after its own name. `Opening::new` and `Opening::ledger`
take a `Build`, as they take the spoken store: no store opens without
one.

```rust
let build = Build::new(env!("TOOL_REVISION"), env!("TOOL_BUILD"));
let opening = Opening::new(&folders, "notes", drive, schema, spoken, build);
// build.name() == "revision 47799db3…, built by rustc 1.91.0 (…) for aarch64-apple-darwin"
```

- Not taken: one free text that each tool forms. Each tool would form
  it in its own words, and a reader of a tables file could not say what
  named it.
- Not taken: a digest of the tool's binary. The host's row of
  `a-stores-build-is-a-digest-of-the-code-that-fills-its-tables` names
  the revision and the build, and reading a binary's bytes at each open
  costs time that the revision does not.

### 4. The table and its default

```rust
Table::new("build").column(Column::text("name").default(build.name()))
```

The default is a value, never a thunk, so that the build's name enters
LiveStore's fingerprint. The table has no key and no index, and no
materializer writes it.

### 5. What weir refuses, and when

`open_with` checks the build after the name and the drive, and before
it reads `host.toml`, makes a folder or takes a lock, as it checks the
name and the drive:

- `OpenError::Build { name, why }`: an empty revision or built by,
  which names no code, or one that holds a `'`, which LiveStore would
  write unescaped into the table's DDL, or a control character, which
  would break the one line of the name in the DDL and in a refusal.
- `OpenError::BuildTable`: the built schema holds two tables named
  `build`, so the tool's schema held one of its own. It is read from
  `Schema::tables()` once the builder has built.

The rule over every revision and built by is one property test of the
check that `open_with` calls.

### 6. LiveStore builds the tables again

weir adds no code for the rebuild. A new build's name gives a new
fingerprint, so a new `state*.db`, which `boot_with` builds from the
store's own `eventlog.db` before `create_store` returns, and the old
file is deleted. The same build opens the same file and builds nothing.
weir's opening keeps `import_snapshot` at `None`, and deletes no event,
so a host's tables come from its own log alone.

### 7. The kit's build and the ledger's opening

- The kit gives `Build::new("kit", "the kit")` to its one store. A
  kit's store lies in a scratch folder of its own test, so no two
  builds open it. A tool's test that opens a store with two builds
  opens it through `store::open`, as the crate's own tests do.
  `Kit::store` takes a `SchemaBuilder`.
- `weir_ledger::schema()` gives a `SchemaBuilder`, and
  `weir_ledger::opening(folders, account, build)` takes the tool's
  build. The copy's tables hold `build` and no table of the ledger's.

## Risks / Trade-offs

- [A build from a checkout with changes not committed names its HEAD's
  revision, so a materializer changed and not committed keeps the old
  build's tables.] → A release builds from a commit, and its build names
  that commit. A person who runs such a build on a real store removes
  its `state*.db`, and LiveStore builds it again at the next open.
- [A build with no checkout and no revision given names `unknown`, and
  two such builds share one tables file.] → Each tool's package build
  gives its revision; `unknown` is a build by hand outside a checkout.
- [A new build of a long store builds its tables again at its first
  open, which holds the opening for as long as the fold takes.] → The
  host keeps every event on its own disk, and pulls none again. The
  cost comes once for each release, as the claim accepts.
- [The opening's API changes, so each tool's next pin of weir fails to
  build until it gives its build and a `SchemaBuilder`.] → The change is
  two arguments at each opening; the compiler names each call.

## Migration Plan

A tool takes the change when it moves its pin of weir: it passes its
`SchemaBuilder` in place of its `Arc<Schema>` and its build from its
build script. At the tool's first open of each store after that, the
new tables file holds a new fingerprint, so LiveStore builds the tables
from the store's log and deletes the old file. Nothing else moves, and
no event changes. A tool that goes back to an older pin of weir opens a
tables file with no `build`, which is another fingerprint again, so its
tables are built once more from the log.
