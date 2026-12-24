# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. A test holds the scenario whose name it takes in
snake case. A project's `test-files` task passes what follows `--` to
`cargo test -p <crate>`, so `-- <path>` runs the tests whose path holds it. Each command runs as
written, one at a time, and each task leaves its crate and that crate's
tests building. `cargo fmt` runs by itself. Each doc comment that rests on
a claim names it, by design.md's names. No code, doc or test names a tool
of the family: the tests' word is `example`
(`weirs-test-code-names-no-tool-either`). No test reads or writes a real
`host.toml` or the user's own credential store: each takes a scratch folder
and a store in memory.

## 1. The statement in weir-attach

- [x] 1.1 `crates/weir-attach/src/statement.rs` holds the constant `REGISTRY` and the function that forms the registry statement's text through `context`, for the labels, the key, the origin and the time (design 1). The module's doc says that this one statement holds no nonce and is no header, and why. `src/tests/statement.rs` holds "A registry statement's bytes" as `a_registry_statements_bytes`, which compares the whole text with the spec's, and "Another origin, time or word" as `another_origin_time_or_word`. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::statement` passes.
- [x] 1.2 `crates/weir-attach/src/registry_statement.rs` holds `RegistryStatement`, with `as_str`, `origin` and `time` and a debug form of the last two alone, and `registry_statement` with design 2's signature. It reads the attachment through `attached` and the key through `key_of`, signs over the origin given, makes no connection and keeps nothing. `src/lib.rs` exports both. `src/tests/registry_statement.rs` holds the six scenarios of the spec's second, third and fourth requirements, "An origin that is not the file's" with the tests' `Worker` and its count of connections. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::registry_statement` passes.
- [x] 1.3 The crate's doc in `src/lib.rs` lists the registry statement beside the socket's upgrade: whose origin it is for, that it holds no nonce, and that the caller sends it. `Cargo.toml`'s `description` names it too. The new code, docs and tests name no tool of the family. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::names` passes.
- [x] 1.4 The Rust of weir-attach is lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:lint` passes.

## 2. The resident's answer in weir-resident

- [x] 2.1 `crates/weir-resident/src/registry_statement.rs`, a public module, holds `RegistryStatements`, made with a shared key store and the calls' labels, and its method `statement`, which takes the path of `host.toml`, an `Origin` and a halt and gives weir-attach's `RegistryStatement` at the system clock's time, with an inner form that takes the time (design 4 and 5). Its debug form shows the labels alone. `src/tests/registry_statement.rs`, in every build of the tests, holds "An ask of a resident on a host not attached", "Two asks", with a store in memory that counts its reads, "The system's time", "A halt while the key is read" and "Another task during the read", the last two with a store whose read ends only at its halt. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run resident:test-files -- tests::registry_statement` passes.
- [x] 2.2 `src/tests/registry_statement.rs` holds "An ask on a tool's socket" as `an_ask_on_a_tools_socket`: the test's own socket code, on one end of a Unix socket, reads one JSON line that names the origin, asks `RegistryStatements` and writes one JSON line with the statement, and the program on the other end reads it. The test compares it with `weir_attach::registry_statement` for the same key and origin at the statement's own time. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run resident:test-files -- tests::registry_statement::an_ask_on_a_tools_socket` passes.
- [x] 2.3 The crate's doc in `src/lib.rs` lists the registry statement among the crate's parts, and its words on the socket say that a tool's socket code calls it too. `Cargo.toml`'s `description` names it. The new code, docs and tests name no tool of the family. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run resident:test-files -- tests::names` passes.
- [x] 2.4 The Rust of weir-resident is lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run resident:lint` passes.
- [ ] 2.5 The two `Cargo.toml` files that the change touches are lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run root:lint-toml` passes.

## Workflow follow-up

- Archive the change with `openspec archive`.
- The tool that signs a host in to the registry takes weir at the new revision, answers the ask on its resident's socket, and sends the statement to the token service.
