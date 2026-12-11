# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. `weir-sign`'s unit tests are in
`crates/weir-sign/src/tests/`, one module for each source module, each
declared in `src/tests/mod.rs`. Their keys are made in software from
seeds, as an authenticator signs, when each test runs, in a module of the
tests' own, `src/tests/soft.rs` (`no-credential-in-the-repository`). A
test that runs a program runs a script of its own in place of
`ssh-keygen`, in a scratch folder, and no test runs the real program or
touches a real key. Each test is named for its scenario in snake case.
The project's `test-files` task runs `cargo test -p weir-sign` with what
follows `--`. Each doc comment says its point or names the claims it
rests on, by the names design.md gives. No code, doc, test or fixture
names a tool of the family: the tests' namespaces are `example` and
`other`.

## 1. The crate

- [x] 1.1 `crates/weir-sign` is a new crate of the workspace's `members`, described in its `Cargo.toml` and in the comment above `members`, and a line of `README.md`'s crates. It takes `ssh-key` 0.6.7 with its `ed25519` and `p256` features through `[workspace.dependencies]`, `[lints] workspace = true` and no doctest. It is the moon project `sign` in `.moon/workspace.yml`, with a `crates/weir-sign/moon.yml` that holds `format`, `lint`, `typecheck` and `test`, each tagged with its layer and declaring its inputs, `/devenv.nix`, `/devenv.lock` and `/.prototools` among them, and `test-files` with no layer (each-part-is-a-moon-project, one-task-per-check). True when `devenv shell -- moon run sign:typecheck` passes.
- [x] 1.2 `src/check.rs` gives `verify(namespace, key, act, signature)` and its `Refusal`, one variant for each check of design 6, in the spec's order, and `signing_key`. `src/key.rs` gives `TYPES`, `check_key_type`, `fingerprint`, `key_line`, `public_key_path` and `read_public_key`. `src/tests/soft.rs` makes security keys of both types, plain keys and their public halves, signing in any namespace with the flags a test sets. `src/tests/check.rs` holds the table test `each_refusal`, one case for each refusal, each comparing the `Refusal` and its words, and the proptest `every_act_in_every_namespace` over both key types, any act and any two namespaces. True when `devenv shell -- moon run sign:test-files -- tests::check::` passes.
- [x] 1.3 `src/key.rs` gives `Key`, its `path` and its `askpass`, the seams `Keys` and `Signer`, whose `tell` writes its words to standard error by default, and `SignError`, one variant for each failure of design 6. `src/keygen.rs` gives `SshKeygen`, its `program`, `ssh-keygen` by default, and its `arguments`. Its `Keys::signer` refuses a key's public half that cannot be read, is no OpenSSH key or is of another type, before any program runs (design 4). Its signer runs the program as design 3 says and holds what it wrote to the check (design 5). `src/tests/keys.rs` holds "A key that is no security key, or no key" and "The key a signature names". `src/tests/keygen.rs` holds "The program, its arguments and its input", "With a passphrase program and with none", "A program that cannot run or fails" and "A signature made with no one present". True when `devenv shell -- moon run sign:test-files -- tests::key` passes.
- [x] 1.4 `src/lib.rs`'s crate doc says what the crate does, naming `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`, and each public item has its doc. `src/tests/names.rs` holds `the_code_names_no_tool_of_the_family` and `a_tool_is_named_as_a_whole_word`, over every file of the crate, as `weir-attach`'s names test does (weirs-test-code-names-no-tool-either). True when `devenv shell -- moon run sign:lint` and `devenv shell -- moon run sign:test-files -- tests::names::` pass.

## 2. The checks

- [x] 2.1 The change validates and archives cleanly. True when `devenv shell -- moon run root:changes` passes.
- [x] 2.2 The checks of the projects the change touches pass. True when `devenv shell -- moon run sign:format sign:lint sign:typecheck sign:test root:format root:lint-toml` passes.
