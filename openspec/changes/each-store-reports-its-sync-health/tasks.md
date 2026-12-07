# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name.
Each check runs as written, through the shell. `resident:test-files`
passes what follows `--` to `cargo test -p weir-resident
--all-features`, so `-- <path>` runs the tests whose path holds
`<path>`. Each doc that rests on a claim names it by its name
(`a-code-comment-says-its-point-or-names-a-claim`). No doc or test
names a tool (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The health's types and the token refusal

- [x] 1.1 A new `src/health.rs` holds `SyncHealth`, `CloudSync` and `SyncFailure` as the design's decision 2 gives them, each public, documented and deriving `Debug`, `Clone`, `PartialEq` and `Eq`, and the crate-private memory of the design's decisions 1 and 3: the last error and the token refusal behind one mutex, and the store's `tasks::Clock`. `src/lib.rs` declares `pub mod health`, and its doc of the store names the health. The header provider of `src/sync.rs` takes the memory in place of its own refusal: it reads the refusal before each ask, keeps each failed ask as the last error, with words that name the store, and keeps the refusal where `CallError::is_tried_again` refuses the failure. `three_connections` of `src/tests/sync.rs` gives the provider a memory. True when `devenv shell -- moon run resident:test-files -- tests::sync::a_cloud` passes.

## 2. A store answers its health

- [x] 2.1 `store::open`'s body moves into the crate-private `open_with` of the design's decision 4, and `open` gives it `make_ws_sync`. A store with the cloud as its backend makes the memory and its clock at its opening, gives the memory to the header provider, and keeps the leader's `sync_state` and `is_connected` receivers. `OpenStore::health` answers `SyncHealth::NoBackend` for a store with no backend; otherwise `CloudSync` with `connected` from the connection, false once the shut began, `waiting` as the length of `SyncState::pending`, and the last error and the token refusal from the memory. `Cargo.toml` takes `livestore-sync` with its feature `testing` in the dev-dependencies alone, with a comment that says why. A new `src/tests/health.rs`, declared in `src/tests/mod.rs`, holds a maker that answers a `MockSyncBackend`'s constructor, a store opened through it with a `host.toml` that names the store's drive, and the tests `a_store_of_the_drive_local` and `a_store_whose_backend_takes_each_event`, each waiting at most 10 seconds for what it looks for. True when `devenv shell -- moon run resident:test-files -- tests::health::a_store` passes.
- [x] 2.2 `src/tests/health.rs` holds `a_backend_that_falls_and_comes_back`, the mock disconnected and connected again by the test. True when `devenv shell -- moon run resident:test-files -- tests::health::a_backend_that_falls_and_comes_back` passes.
- [ ] 2.3 `src/tests/health.rs` holds `two_notes_the_backend_does_not_take`, the mock failing each push until the test lets pushes through. True when `devenv shell -- moon run resident:test-files -- tests::health::two_notes_the_backend_does_not_take` passes.

## 3. The watch keeps the last error

- [ ] 3.1 `src/sync.rs` gains the crate-private `SyncBackend` of the design's decision 1. It passes each call to the backend it wraps and keeps each failure of `connect`, of each item of `pull`, of `push` but `PushError::ServerAhead`, and of `ping` in the memory, with the error's own words and the store's clock's time. `open_with` wraps the backend that its maker gives. The module's doc says what the watch keeps and names `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`. `src/tests/health.rs` holds `a_push_that_fails`. True when `devenv shell -- moon run resident:test-files -- tests::health::a_push_that_fails` passes.
- [ ] 3.2 `src/tests/health.rs` holds `a_pull_that_fails`, the mock failing its next pull. True when `devenv shell -- moon run resident:test-files -- tests::health::a_pull_that_fails` passes.
- [ ] 3.3 `src/tests/health.rs` holds `a_server_that_is_ahead`: the mock answers the store's first push with `ServerAheadError` and then holds an event of another client, so the store pulls, rebases and pushes. True when `devenv shell -- moon run resident:test-files -- tests::health::a_server_that_is_ahead` passes.
- [ ] 3.4 `src/tests/health.rs` holds `a_failure_that_the_sync_gets_past`, the mock failing one push and taking each push after it. True when `devenv shell -- moon run resident:test-files -- tests::health::a_failure_that_the_sync_gets_past` passes.
- [ ] 3.5 `src/tests/health.rs` holds `a_store_shut_with_an_event_that_waits`. True when `devenv shell -- moon run resident:test-files -- tests::health::a_store_shut_with_an_event_that_waits` passes.

## 4. The token in the health

- [ ] 4.1 The fake sync server of `src/tests/sync.rs` gains a mode that refuses each upgrade with 401, and the file holds `a_token_given_and_its_upgrade_refused`, which looks for the token in the last error, the token refusal and the health's debug form. True when `devenv shell -- moon run resident:test-files -- tests::sync::a_token_given_and_its_upgrade_refused` passes.
- [ ] 4.2 `src/tests/sync.rs` holds `a_cloud_that_refuses_the_hosts_key`, over a token source that refuses each ask naming `key`. True when `devenv shell -- moon run resident:test-files -- tests::sync::a_cloud_that_refuses_the_hosts_key` passes.
- [ ] 4.3 `src/tests/sync.rs` holds `a_token_ask_that_reaches_no_cloud`, over a token source that fails each ask as unreached. True when `devenv shell -- moon run resident:test-files -- tests::sync::a_token_ask_that_reaches_no_cloud` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that
  `store-sync-health` holds its requirements.
