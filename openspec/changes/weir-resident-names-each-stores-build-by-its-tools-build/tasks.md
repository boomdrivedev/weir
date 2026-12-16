# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The design's decision numbers are in brackets.
Every command runs from the place's root, as written. `weir-resident`'s
unit tests are in `crates/weir-resident/src/tests/`, one module for each
subject, and `weir-ledger`'s in `crates/weir-ledger/src/tests/`. The
projects `resident` and `ledger` each have a `test-files` task that runs
the crate's tests with what follows `--`, so a task's filter runs its
tests alone. Each new test is named for its scenario in snake case, in
the module its task names, and a test's build is the revision `a1` built
by `b1` unless its scenario names another. Each doc comment says its
point in plain words or names the claims it rests on, by the names
design.md gives (`a-code-comment-says-its-point-or-names-a-claim`), and
no code, doc or test names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`). Each commit
that changes a public item of a crate is marked breaking, as
`feat(weir-resident)!:`.

## 1. A tool's build

- [x] 1.1 `crates/weir-resident/src/store.rs` gives `Build`, public,
  deriving `Debug`, `Clone`, `PartialEq` and `Eq`, made by
  `Build::new(revision: &str, built_by: &str)`, and `Build::name`, which
  gives `revision <revision>, built by <built by>` [3]. A crate-private
  check of a build refuses an empty revision or built by, and one that
  holds a `'` or a control character, with `OpenError::Build`, which
  names the build's name and why, and whose words say the build is not
  one that names a store's tables [5]. The docs of `Build`, its
  functions and the variant name
  `a-stores-build-is-a-digest-of-the-code-that-fills-its-tables` and
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.
  A new `src/tests/build.rs`, declared in `src/tests/mod.rs`, holds
  `a_builds_name`, as the spec's scenario of the revision `47799db3`
  gives it, and the property test `every_revision_and_every_built_by`
  (`a-rule-over-every-input-is-one-property-test`), whose strategy
  generates empty texts, texts with a `'` and texts with a control
  character among others, and which holds that the check takes a build
  exactly where neither part is empty and neither holds a `'` or a
  control character, and that its name joins the parts. True when
  `devenv shell -- moon run resident:test-files -- tests::build` passes.

## 2. The opening adds the table build

- [x] 2.1 `Opening`'s `schema` becomes LiveStore's `SchemaBuilder`, and
  `Opening` holds a `build: Build`; `Opening::new` and `Opening::ledger`
  take the builder and, last, the build, and their docs say that weir
  adds the table `build` to the schema [2]. `open_with` checks the build
  after the name and the drive and before the backend, then adds
  `Table::new("build")` with the one column `Column::text("name")`,
  whose default is the build's name as a value, never a thunk, and
  builds the schema [4]. Where the built schema holds two tables named
  `build`, it refuses with `OpenError::BuildTable`, whose words name the
  table `build` and say that weir adds it to every store; both checks
  run before `host.toml` is read, a folder is made or a lock is taken
  [5]. The crate's own callers move with it: `src/tests/mod.rs`'s
  `schema` and `test_store`, and the schema of `src/tests/commit.rs`,
  give a `SchemaBuilder`; `src/tests/mod.rs` gives `build()`, the
  revision `a1` built by `b1`; each opening in `src/tests/` and in
  `tests/cloud.rs` gives `build()` or a build of its own; `Kit::store`
  takes a `SchemaBuilder` and gives the kit's build, `Build::new("kit",
  "the kit")`, its doc saying so [7]. True when
  `devenv shell -- moon run resident:typecheck` and
  `devenv shell -- moon run resident:test-files -- tests::folder` pass.
- [x] 2.2 `src/tests/build.rs` holds `a_build_that_does_not_fit`, an
  opening of `notes_local` with an empty revision and one with built by
  `it's`, each refused with `OpenError::Build` naming the build, and no
  `stores/notes_local/` in either folder; `the_table_of_a_store`, which
  commits `n1` and reads from the open store, with `query_raw`, `notes`
  with `n1`, no row of `build`, and the default of `build`'s column
  `name` as SQLite's `pragma_table_info('build')` gives it,
  `'revision a1, built by b1'`; and
  `a_tools_schema_with_a_table_build`, an opening whose schema holds a
  table `build` of its own, refused with `OpenError::BuildTable` and no
  `stores/notes_local/` in either folder. True when
  `devenv shell -- moon run resident:test-files -- tests::build` passes.
- [x] 2.3 `src/tests/build.rs` holds `the_same_build_again`,
  `a_new_build_of_a_store_with_no_backend` and
  `builds_that_open_a_store_in_turn`, as the spec's scenarios give them,
  each with no `host.toml` and no sync of its own, so that a store's
  tables come from its own log alone [6]. A helper of the module gives
  the `state*.db` files of a store's folder once the store has shut,
  leaving out the `-wal`, `-shm` and `-journal` files beside them. The
  log of `builds_that_open_a_store_in_turn` is read with
  `OpenStore::events`, and its tables with `query_raw`. True when
  `devenv shell -- moon run resident:test-files -- tests::build` passes.
- [x] 2.4 `src/tests/kit.rs` holds `the_kits_store_names_the_kits_build`
  beside `the_kits_store_lies_in_its_data_folder`: a kit's test opens a
  store, and the store's tables hold no row of `build`, whose column
  `name` has the default `'revision kit, built by the kit'` as
  `pragma_table_info('build')` gives it. True when
  `devenv shell -- moon run resident:test-files -- the_kits_store_names_the_kits_build`
  passes.
- [x] 2.5 `crates/weir-resident/src/lib.rs`'s doc of the store says that
  each store holds the table `build` with its tool's build's name, so
  LiveStore keeps one tables file for each build and builds a new
  build's tables from the store's own log, naming
  `every-copy-of-a-stores-tables-names-the-build-that-filled-them` and
  `a-copy-names-its-build-by-the-default-of-an-empty-build-table`, and
  its last paragraph lists the tool's build among what the tool gives.
  `src/store.rs`'s module doc says the same in one paragraph, and that
  weir gives LiveStore no snapshot and deletes no event, naming
  `compaction-moves-old-events-to-the-archive`. The crate's
  `description` in its `Cargo.toml` and its line in `README.md` say
  that a store's tables are named by its tool's build. True when
  `devenv shell -- moon run resident:lint`,
  `devenv shell -- moon run resident:test-files -- tests::names`,
  `devenv shell -- moon run root:lint-toml` and
  `devenv shell -- moon run root:format` pass.

## 3. The ledger's copy

- [x] 3.1 `crates/weir-ledger/src/opening.rs`'s `schema` gives a
  `SchemaBuilder`, and `opening(folders, account, build)` takes the
  tool's build and passes it to `Opening::ledger`; their docs say that
  the copy holds the table `build` with the tool's build's name and no
  table of the ledger's, naming
  `a-copy-names-its-build-by-the-default-of-an-empty-build-table` [7].
  `src/tests/read.rs`'s `copy_with` and `the_tools_own` take and give a
  `SchemaBuilder`, and each opening in `src/tests/` gives the revision
  `a1` built by `b1`. `src/tests/opening.rs` holds
  `the_copy_names_the_tools_build`, as the spec's scenario gives it: the
  copy's tables hold no row of `build`, whose column `name` has the
  default `'revision a1, built by b1'`, and `sqlite_master` names no
  table of the copy but `build` and LiveStore's own, whose names start
  with `__livestore`. True when
  `devenv shell -- moon run ledger:typecheck` and
  `devenv shell -- moon run ledger:test-files -- tests::opening` pass.
- [ ] 3.2 `crates/weir-ledger/src/lib.rs`'s paragraph on [`opening`]
  says that the copy's schema holds each event and no table of the
  ledger's, that the tool gives its build, and that `weir-resident` adds
  the table `build` with the build's name, naming
  `a-copy-names-its-build-by-the-default-of-an-empty-build-table`. True
  when `devenv shell -- moon run ledger:lint` and
  `devenv shell -- moon run ledger:test-files -- tests::names` pass.
