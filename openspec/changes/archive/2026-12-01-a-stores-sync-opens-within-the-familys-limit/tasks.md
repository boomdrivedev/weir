# Tasks

One agent works these in order, reading this change (proposal, design,
specs). The crate's tests are in `crates/weir-resident/src/tests/`. A
test named for a scenario holds the store-sync spec's scenario of that
name. Each check runs one test by name through the resident project's
moon task, which passes what follows `--` to
`cargo test -p weir-resident`. No doc or test names a tool
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. LiveStore's crates at the fork's new revision

- [x] 1.1 Move `livestore`, `livestore-schema`, `livestore-sync` and `livestore-sync-cf` in the workspace's `Cargo.toml` to `fc59ceea48433714d97ba23bd27273d40aac11a2` of `https://github.com/afterthought/livestore-contrib`, all four in one commit, and let `Cargo.lock` follow. The comment above them names the fork's three branches and the branch that merges them. True when `Cargo.lock` holds each LiveStore crate once, at that revision, and `devenv shell -- moon run resident:typecheck schema:typecheck` passes.

## 2. The open of a connection stops at the limit

- [x] 2.1 In `crates/weir-resident/src/sync.rs`, `leader_sync` sets `connect_timeout: Some(TRY_FOR)` in the sync's `ClientOptions`, and its doc says so, naming the claim and the scenario. True when `devenv shell -- moon run resident:lint` passes.
- [x] 2.2 Add `a_server_that_never_answers_the_upgrade` to `src/tests/sync.rs`, on a runtime of one thread whose clock is paused. A silent server on 127.0.0.1 takes each TCP connection and never answers its upgrade, and records when it took each connection and when the client ended it. A source of tokens records the time of each ask. The test asserts that the first connection reached the server within its limit, ended `TRY_FOR` after the first ask and within a second more, that the second ask came no sooner than `TRY_FOR` after the first and within five seconds more, and that a commit returns and the store stays open. The test fails with `connect_timeout` unset. True when `devenv shell -- moon run resident:test -- a_server_that_never_answers_the_upgrade` passes.

## 3. The checks of the projects the change touches

- [x] 3.1 Run the checks of the resident and schema projects and of root's specs and changes. True when `devenv shell -- moon run resident:format resident:lint resident:typecheck resident:test schema:format schema:lint schema:typecheck schema:test root:specs root:changes root:changes-cases` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that store-sync holds the added requirement, and `devenv shell -- moon run root:specs` passes on the archived result.
