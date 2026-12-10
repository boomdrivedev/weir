# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name.
Each check runs as written, through the shell. The project `resident`
is the crate `weir-resident`. Its `test-files` task passes what follows
`--` to `cargo test -p weir-resident --all-features`, so `-- <name>`
runs the tests whose path holds `<name>`. Each doc that rests on a
claim names it. No doc or test names a tool, a forge or a CI service,
and no test holds a real token
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`, `no-credential-in-the-repository`).

A test of a given sync opens `notes_<drive>` with `given` set to a
`Given` of the test's origin, the principal `principal-1` and a source
of the test's own, and with `attached` left `None`.

## 1. A tool gives a sync

- [x] 1.1 In `crates/weir-resident/src/sync.rs`, add the public struct `Given` with `origin: Origin`, `principal: String` and `tokens: Arc<dyn Tokens>`, whose `Debug` shows the origin and the principal and nothing of the source, and the variant `Backend::Given { origin, principal }`. `backend_of` takes the opening's `Attached` and its `Given`: for a `Given` and a drive other than `local` it gives `Backend::Given` and reads no `host.toml`; for the drive `local` it gives `Backend::None`; for both an `Attached` and a `Given` it refuses with `OpenError::AttachedAndGiven` (design, decisions 1 and 2). In `crates/weir-resident/src/store.rs`, add the field `Opening::given`, which `Opening::new` sets to `None`, and the variant `OpenError::AttachedAndGiven`, whose words name the `host.toml` by its path and the given sync by its origin. `open_with` refuses before it makes the folder, and takes the store's principal from `Backend::Cloud`'s host or `Backend::Given`'s principal. The docs of each new item say what it is, naming `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity` and `a-store-syncs-with-its-object-while-host-toml-names-its-drive`. True when `devenv shell -- moon run resident:typecheck` passes.
- [x] 1.2 Add `a_drive_given_a_sync` to `crates/weir-resident/src/tests/backend.rs`. True when `devenv shell -- moon run resident:test-files -- a_drive_given_a_sync` passes.
- [x] 1.3 Add `the_drive_local_given_a_sync` to `src/tests/backend.rs`, whose source counts its asks, as `Refusing` does. True when `devenv shell -- moon run resident:test-files -- the_drive_local_given_a_sync` passes.
- [x] 1.4 Add `an_opening_that_gives_both` to `src/tests/backend.rs`, which looks for the store's folder after the refusal. True when `devenv shell -- moon run resident:test-files -- an_opening_that_gives_both` passes.

## 2. weir asks the tool for a token only when it is due

- [x] 2.1 In `src/sync.rs`, add the crate-private source `GivenTokens`, which wraps the tool's source: it gives back the held token where that token is for the store and not due by `SyncToken::due` at `OffsetDateTime::now_utc()`, and otherwise asks the tool's source with the held token and the store's halt (design, decision 4). `leader_sync` makes the sync of `Backend::Given` as it makes the sync of `Backend::Cloud`, with `GivenTokens` as the header provider's source, and `open_with` passes the given sync's source to it. Its docs name `a-sync-token-is-renewed-five-minutes-before-its-end`. Add `a_given_token_not_due` to `crates/weir-resident/src/tests/sync.rs`, against `FakeSync` with `Answer::Closes(4401)` and a source that gives tokens as `Giving` does. True when `devenv shell -- moon run resident:test-files -- a_given_token_not_due` passes.
- [x] 2.2 Add `a_given_token_due` to `src/tests/sync.rs`, whose source gives a first token that ends four minutes on and a second that ends fifteen minutes on, and records the held token of each ask. True when `devenv shell -- moon run resident:test-files -- a_given_token_due` passes.
- [x] 2.3 In `src/sync.rs`, `GivenTokens` refuses a token that the tool's source gives for another store with `CallError::Given`, whose words name both stores and no part of the token, so the header provider does not hold that token and keeps no refusal. Add `a_given_token_of_another_store` to `src/tests/sync.rs`, which reads the store's health for its last error and looks for the token in it. True when `devenv shell -- moon run resident:test-files -- a_given_token_of_another_store` passes.
- [x] 2.4 Add `a_tools_source_whose_ask_the_cloud_refuses` to `src/tests/sync.rs`: the header provider over `GivenTokens`, as `leader_sync` makes it, whose source refuses each ask with `Failure::Refused` 401 `unregistered`, fails three connections. True when `devenv shell -- moon run resident:test-files -- a_tools_source_whose_ask_the_cloud_refuses` passes.
- [x] 2.5 The docs of the `Tokens` seam and of the module in `src/sync.rs` say that a store syncs through `host.toml` or through the sync that its tool gives, that weir asks the tool's source only where the held token is due, and that a failure of either source is kept by one rule (`a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour`). The crate's docs in `crates/weir-resident/src/lib.rs` name both ways that a store syncs, and the crate holds no code that nothing calls. True when `devenv shell -- moon run resident:lint` passes.

## 3. The maker check takes the principal given

- [ ] 3.1 Add `an_event_made_by_the_principal_given` to `src/tests/backend.rs`, with `spoken_with_maker` and a maker's field that names `principal-1`. True when `devenv shell -- moon run resident:test-files -- an_event_made_by_the_principal_given` passes.
- [ ] 3.2 Add `an_event_made_by_another_than_the_principal_given` to `src/tests/backend.rs`, whose maker's field names the host `hst-21fe31dfa154a261626bf854046fd227`, and which looks for that value in the refusal's words. True when `devenv shell -- moon run resident:test-files -- an_event_made_by_another_than_the_principal_given` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that store-sync and
  commit-checks hold their requirements.
