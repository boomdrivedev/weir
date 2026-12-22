# Verify: weir-resident-names-each-stores-build-by-its-tools-build

The work on `change/weir-resident-names-each-stores-build-by-its-tools-build`
at `303cb3dc`, against `bolt/weir-resident-names-each-stores-build` at
`47799db3`. The work holds, and the change is fit to archive.

## The checks

`sluice exec bolt/weir-resident-names-each-stores-build`, run once in the
place at `303cb3dc`, with no command after it: **passed**, 10 tasks
(`root:format`, `root:lint-yaml`, `root:lint-toml`, `root:lint-licenses`,
`resident:format`, `resident:lint`, `resident:typecheck`, `ledger:format`,
`ledger:lint`, `ledger:typecheck`), their results recorded under their
keys for `303cb3d`. The bolt requires `#check-static` alone
(`.config/sluice.toml`): each affected project's format, lint and
typecheck, and no test. `resident:lint` and `resident:typecheck` run with
`--all-targets --all-features`, so every test of the crate, `tests/cloud.rs`
and the kit among them, compiles against the new opening. This stage ran
no other suite or layer, so no test of the change ran here; the scenarios
below are held by reading the code and its tests against the spec.

## OpenSpec

- `openspec instructions apply --change weir-resident-names-each-stores-build-by-its-tools-build --json`:
  state `all_done`, each of the 8 tasks (1.1, 2.1–2.5, 3.1, 3.2) done.
- `openspec validate weir-resident-names-each-stores-build-by-its-tools-build --strict`:
  `Change 'weir-resident-names-each-stores-build-by-its-tools-build' is valid`.

## Requirements and scenarios

### tool-stores

| Requirement | Scenario | Held by |
|---|---|---|
| A tool gives its build at each opening of a store | A build's name | `Build::new` and `Build::name` (`src/store.rs`) give `revision <revision>, built by <built by>`; `tests::build::a_builds_name` holds the revision `47799db3` built by `rustc 1.91.0 (f8297e351 2025-10-28) for aarch64-apple-darwin`, and that it fits |
| | Every revision and every built by | `Build::fits` refuses an empty part, a `'` or a control character, revision first; the property `tests::build::every_revision_and_every_built_by` draws each part from empty texts, texts with a `'`, texts with a control character (`\p{Cc}`), texts with none and any text, and holds that the check takes the build exactly where both parts name code, that the refusal is `OpenError::Build` naming the build, and that the name joins the parts |
| | A build that does not fit | `open_with` calls `fits` after the name and the drive and before `backend_of`, so before `host.toml` is read, a folder is made or a lock is taken; `tests::build::a_build_that_does_not_fit` holds an empty revision and built by `it's`, each refused with `OpenError::Build` naming the build, and no `stores/notes_local/` in the data or the state folder |
| Each store holds the table build | The table of a store | `build_table` adds `Table::new("build")` with `Column::text("name").default(build.name())`; a `String` enters LiveStore's `ColumnDefault::Value`, never a thunk, so the name enters the tables file's fingerprint. No materializer writes it. `tests::build::the_table_of_a_store` commits `n1` and reads `notes` with `n1`, no row of `build`, and `pragma_table_info('build')`'s default `'revision a1, built by b1'` |
| A schema that holds the table build itself is refused | A tool's schema with a table build | `open_with` builds the schema with `build` added and counts the tables named `build` from `Schema::tables()`; LiveStore's `SchemaBuilder::table` pushes and `build` does not dedupe or panic, so a tool's own table gives two and `OpenError::BuildTable` names the table `build`, before `backend_of`. `tests::build::a_tools_schema_with_a_table_build` holds the refusal and no `stores/notes_local/` in either folder |
| A new build builds a store's tables again from its own log | The same build again | LiveStore names the tables file by the schema's fingerprint, so the same build opens the same `state*.db`; `tests::build::the_same_build_again` holds one `state*.db`, the first opening's, and `n1` read at the second, with no `host.toml` and no sync |
| | A new build of a store with no backend | `tests::build::a_new_build_of_a_store_with_no_backend` opens again with the revision `a2` and holds one `state*.db`, not the first, and `n1` read from tables built from the store's own log |
| A host keeps every event of its store and takes no snapshot's tables | Builds that open a store in turn | The opening boots `InMemoryAdapter` with `..InMemoryAdapter::default()`, so no `import_snapshot`, and weir deletes no event; `tests::build::builds_that_open_a_store_in_turn` commits `n1` and `n2` with `a1`, `n3` with `a2`, opens again with `a1`, and holds the log, read with `OpenStore::events`, as `n1`, `n2`, `n3` in order, and the tables as the three notes |

### resident-test-kit

| Requirement | Scenario | Held by |
|---|---|---|
| A kit opens a store for its test | A test store and a wait on it | `Kit::store` opens through `Opening::new` as before, with a `SchemaBuilder` and the kit's build; `tests::kit::store::opens_a_store_that_never_syncs` is unchanged and compiles against the new signature |
| | The kit's store lies in its data folder | Unchanged; `tests::kit::store::the_kits_store_lies_in_its_data_folder` |
| | The kit's store names the kit's build | `Kit::store` gives `Build::new("kit", "the kit")`, its doc saying so; `tests::kit::store::the_kits_store_names_the_kits_build` holds no row of `build` and the default `'revision kit, built by the kit'` |

### ledger-teams

| Requirement | Scenario | Held by |
|---|---|---|
| weir gives the opening of an account's ledger copy | The copy of an account | `weir_ledger::opening(folders, account, build)` passes the build to `Opening::ledger`; `tests::opening::the_copy_of_an_account` holds `ledger_acct-1`, no backend, each event of the set and no table in `schema().build()` |
| | The versions the cloud speaks | Unchanged; `tests::opening::the_versions_the_cloud_speaks` |
| | A host writes no team event | Unchanged; `tests::opening::a_host_writes_no_team_event` |
| | The copy names the tool's build | `tests::opening::the_copy_names_the_tools_build` opens the copy with the revision `a1` built by `b1` and holds no row of `build`, the default `'revision a1, built by b1'`, and `sqlite_master` naming no table but `build` and LiveStore's own `__livestore*` |

## Beside the tasks

- `Build` derives `Debug`, `Clone`, `PartialEq` and `Eq`; `fits` is
  crate-private; `BUILD_TABLE` is public. `OpenError::Build`'s words
  escape a control character of the name, so the refusal stays one line.
- The docs of `src/store.rs`, `src/lib.rs`, `src/kit/mod.rs`,
  `weir-ledger`'s `src/lib.rs` and `src/opening.rs`, the `description`
  of `crates/weir-resident/Cargo.toml` and the crate's line in
  `README.md` say that a store's tables are named by its tool's build;
  they name the claims
  `every-copy-of-a-stores-tables-names-the-build-that-filled-them`,
  `a-copy-names-its-build-by-the-default-of-an-empty-build-table`,
  `a-stores-build-is-a-digest-of-the-code-that-fills-its-tables`,
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
  `compaction-moves-old-events-to-the-archive` and
  `read-tables-change-only-with-their-events`. The `README.md` line is
  read by hand.
- No added line of code, doc or test names a tool of the family.
- Each public change is in a commit marked breaking:
  `feat(weir-resident)!:` (`c652c363`, `cc04f02b`) and
  `feat(weir-ledger)!:` (`6cda1237`).
- `Cargo.lock` is unchanged. Each tool that takes `weir-resident` gives
  its build in a change of its own when it next moves its pin of weir,
  and the cloud adds the table in `@boomdrive-cloud/store-tables` in its
  own change.
