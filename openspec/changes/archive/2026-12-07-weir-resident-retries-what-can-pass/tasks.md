# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name.
Each check runs as written, through the shell. A project's
`test-files` task passes what follows `--` to `cargo test -p <crate>`,
so `-- <name>` runs the tests whose path holds `<name>`. Each doc that
rests on a claim names it. No doc or test names a tool
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The cloud's refusal is kept for an hour

- [x] 1.1 In `crates/weir-resident/src/sync.rs`, a new `pub const REFUSAL_KEPT_FOR` of an hour. `Asks` keeps a `Refusal`, its words and its time on tokio's clock, in place of a string. A new `refused_by_the_cloud` answers true only for `Failure::Refused` at a status under 500. `headers` keeps a failure only where `refused_by_the_cloud` says so, fails each connection within `REFUSAL_KEPT_FOR` of the refusal with its words and no ask, and drops the refusal and asks again after that. The docs of the module, `Tokens::token` and `headers` say this, naming the claims they rest on (design, decision 1). True when `devenv shell -- moon run resident:lint` passes.
- [x] 1.2 In `src/tests/sync.rs`, `a_cloud_that_refuses_the_ask` and `a_failure_that_is_not_the_clouds_refusal` replace the tests of a refusal kept until the store opens again and of a cloud not reached; the first runs on a paused clock and advances it past the hour. True when `devenv shell -- moon run resident:test-files -- tests::sync::a_` passes.
- [x] 1.3 In `crates/weir-attach/src/error.rs`, the docs of `CallError` and `CallError::is_tried_again` say that a tool that calls again later calls on its own schedule, and that what is not tried again is not tried again within the call. True when `devenv shell -- moon run attach:lint` passes.

## 2. A failed pull is tried again, and a stopped leader names its cause

- [x] 2.1 The workspace's `Cargo.toml` takes `futures` at `0.3` with no default features and `std`, with a comment saying what it is for, and `crates/weir-resident/Cargo.toml` takes it. `Panicked::of` in `src/tasks.rs` is `pub(crate)`. In `src/sync.rs`, `leader_sync` gives the cloud's backend through a new `tried_again`, which wraps it in LiveStore's `BackendOverride`: its pull through `pulled_again`, which gives an unknown error and a caught panic as `PullError::IsOffline`, and its push caught for a panic, given as `PushError::Unknown`. The leader of a synced store runs with `OnSyncError::Shutdown`. The docs of `leader_sync`, `tried_again` and `pulled_again` say this (design, decisions 2 to 4). True when `devenv shell -- moon run resident:lint` passes.
- [x] 2.2 Add `a_pull_the_object_fails` to `src/tests/sync.rs`, with a server on 127.0.0.1 that answers each ping, fails the first pull with LiveStore's unknown error and records each pull's time. True when `devenv shell -- moon run resident:test-files -- a_pull_the_object_fails` passes.
- [x] 2.3 Add `a_commit_to_a_synced_store_whose_leader_stops` to `src/tests/sync.rs`, which opens a synced store with `failing_on_the_leader`, now `pub(crate)` in `src/tests/commit.rs`, and asserts that two commits each fail within 5 seconds with `CommitError::Stopped`, naming the store and the materializer's failure. True when `devenv shell -- moon run resident:test-files -- a_commit_to_a_synced_store_whose_leader_stops` passes.
- [x] 2.4 The crate's whole suite passes. True when `devenv shell -- moon run resident:test attach:test` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that store-sync and
  tool-stores hold its requirements.
