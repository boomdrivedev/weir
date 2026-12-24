# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. A test holds the scenario whose name it takes in
snake case. A project's `test-files` task passes what follows `--` to
`cargo test -p <crate>`, so `-- <path>` runs the tests whose path holds it.
Each command runs as written, one at a time, and each task leaves its crate
and that crate's tests building. `cargo fmt` runs by itself. Each doc
comment that rests on a claim names it, by design.md's names. No code, doc
or test names a tool of the family, outside a claim's name. No test reads
or writes a real `host.toml` or the user's own credential store. No file
under `crates/weir-attach/src/bodies/` changes.

## 1. The sync token keeps the registry

- [ ] 1.1 `crates/weir-attach/src/tokens.rs` holds `DriveRegistry`, and `SyncToken` holds one or none, with `registry` and `with_registry`; `of_answer` keeps the answer's, and `lib.rs` exports the type (design 1). The docs of `tokens.rs` and `lib.rs`, and the crate's `description` in `Cargo.toml`, say that a sync token keeps the registry its answer names. `src/tests/tokens.rs` holds the six scenarios of the delta `specs/host-sync-tokens/spec.md`. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::tokens` passes.
- [ ] 1.2 The Rust of weir-attach is lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:lint` passes.

## 2. The open store gives it

- [ ] 2.1 One function of `crates/weir-resident/src/sync.rs` asks for a store's token by the rules of the refusal kept, the last error and the token held, and `headers_from` calls it, with the words and the order of today (design 3). No test of `src/tests/sync.rs` changes. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run resident:test-files -- tests::sync` passes.
- [ ] 2.2 `crates/weir-resident/src/registry.rs` holds `RegistryError` and the bounded ask, and `OpenStore::registry` in `store.rs` calls it (design 2 and 4). The docs of `lib.rs` name the part among the crate's parts and say that the tool's socket stays the tool's, and the crate's `description` in `Cargo.toml` names it. `src/tests/registry.rs` holds the ten scenarios of the delta `specs/store-sync/spec.md`, "A token source that never answers" on a paused clock through the inner function, and one that checks that no failure's words or debug form hold a part of the token. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run resident:test-files -- tests::registry` passes.
- [ ] 2.3 The Rust of weir-resident is lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run resident:lint` passes.
- [ ] 2.4 Each `Cargo.toml` that the change touches is lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run root:lint-toml` passes.

## Workflow follow-up

- Archive the change with `openspec archive`.
- The bolt's last chore holds weir's pin to the stable branch of the published schemas before the bolt goes to main.
- The fix `main--an-attached-host-binds-its-drives-registry`, in the repository of the tool that publishes, moves its weir pin and binds the registry that its open store gives.
