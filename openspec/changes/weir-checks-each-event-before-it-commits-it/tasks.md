# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name; a
test that reads a table of cases holds each scenario that one of its
cases names. Each check runs as written, through the shell. The
project `resident`'s `test-files` task passes what follows `--` to its
`cargo test -p weir-resident --all-features`, so `-- <name>` runs the
tests whose path holds `<name>`, and it builds every test target of the
crate first. Each doc that rests on a claim names it. No doc, test or
fixture names a tool (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The check of an event against the store as the cloud speaks it

- [x] 1.1 `crates/weir-resident/Cargo.toml` takes `weir-instance` by path and `serde_json.workspace` as dependencies, out of its dev-dependencies, each with a comment that says what the crate takes it for, and the comment at the top of `crates/weir-resident/moon.yml` says that the crate checks each event through weir-instance. A new `src/check.rs` holds `Spoken`, `Unfit` and `check` as design decisions 2 and 4 give them: the size of the pull answer that carries the event alone, through livestore-sync-cf's `transport` types and `MAX_TRANSPORT_PAYLOAD_BYTES`, then the version, then the maker. `Unfit` derives `Debug`, `Clone` and `PartialEq`, and its `Display` gives the reason with no argument's value. `src/lib.rs` declares `pub mod check`, and its doc's list of parts names the check with `a-refused-push-waits-on-its-copy-and-is-shown`. `src/tests/mod.rs` gives `spoken()` and `test_store_spoken()` as design decision 6 gives them, and declares a new `src/tests/check.rs` under the feature `kit`, as the test store's module is, which holds `the_events_refused`, one test that reads a table of cases, each case of design decision 6 with its expected `Unfit` compared whole. True when `devenv shell -- moon run resident:test-files -- tests::check::the_events_refused` passes.
- [ ] 1.2 `src/tests/check.rs` adds `an_event_at_the_cap` and `one_event_checked_twice`, each the commit-checks scenario of its name, as design decision 6 gives them. True when `devenv shell -- moon run resident:test-files -- tests::check` passes.

## 2. A store's backend names the host it syncs as

- [ ] 2.1 `Backend::Cloud` in `src/sync.rs` holds `host`, the `host_id` of the `host.toml` that names the store's drive, as design decision 3 gives it, and its doc says that the host is the principal the store's sync token acts as, naming `an-agent-acts-as-a-principal-of-its-own`. `backend_of` fills it. `a_drive_that_host_toml_names` in `src/tests/backend.rs` compares the backend with the host `hst-21fe31dfa154a261626bf854046fd227` of its `host.toml`, the store-sync scenario of its name, and each other test that writes `Backend::Cloud`, in `src/tests/sync.rs` and `tests/cloud.rs`, gives its host. True when `devenv shell -- moon run resident:test-files -- tests::backend` passes.

## 3. The commit checks each event before LiveStore takes any

- [ ] 3.1 `Opening` in `src/store.rs` holds `spoken: Spoken`, and `Opening::new` takes it after the schema; `OpenStore` keeps it with its principal, the host of its backend in the cloud or none. `OpenStore::commit` checks each event through `check::check` before LiveStore takes any, after the refusal of a shut store, and refuses the commit with `CommitError::Unfit` at the first event that fails, as design decisions 1 and 5 give them; the docs of `commit` and of `Opening` say so and name `a-refused-push-waits-on-its-copy-and-is-shown`. `Kit::store` in `src/kit/mod.rs` takes the `Spoken` after the schema, and its doc says so. Each opening in the crate's tests gives its `Spoken`: `spoken()` for the tests' own schema, `test_store_spoken()` for the test store's, and in `tests/cloud.rs`, the test store's generated `VERSIONS` and `check`. True when `devenv shell -- moon run resident:test-files -- tests::commit` and `devenv shell -- moon run resident:test-files -- tests::kit` pass.
- [ ] 3.2 `src/tests/commit.rs` adds, under the feature `kit`, `a_commit_refused_whole`, `a_commit_that_passes`, `the_place_and_the_name_of_the_event` and `the_test_store_as_the_cloud_speaks_it`, each the commit-checks or tool-stores scenario of its name, on the test store opened as `notes_local` with `test_store_spoken()`. True when `devenv shell -- moon run resident:test-files -- tests::commit` passes.
- [ ] 3.3 `src/tests/backend.rs` adds `an_event_made_by_its_host`, `an_event_made_by_another` and `a_store_with_no_backend_checks_no_maker`, and `src/tests/check.rs` adds `the_value_kept_out`, each the commit-checks scenario of its name, as design decision 6 gives them. True when `devenv shell -- moon run resident:test-files -- tests::backend` and `devenv shell -- moon run resident:test-files -- tests::check::the_value_kept_out` pass.
- [ ] 3.4 README's row of `weir-resident` and the `description` in `crates/weir-resident/Cargo.toml` say that the crate checks each event of a commit against the store as the cloud speaks it before LiveStore takes it. True when `devenv shell -- moon run root:lint-toml` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that commit-checks,
  tool-stores, store-sync and resident-test-kit hold its requirements.
