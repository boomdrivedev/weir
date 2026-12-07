# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name.
Each check runs as written, through the shell. A project's
`test-files` task passes what follows `--` to `cargo test -p <crate>`,
so `-- <name>` runs the tests whose path holds `<name>`. Each doc that
rests on a claim names it. No doc or test names a tool
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The Linux store

- [ ] 1.1 `KeyName` gains `credential`, `weir-attach.` and its account. `KeyError` gains `NoSystemdCreds` with why the program could not be run, `OldSystemd` with the version found, and `NoSystemdVersion`, each one's words naming what was found and systemd 256, and `NoStore`'s words name the macOS keychain and `systemd-creds`. A new `src/systemd.rs` holds `SystemdCreds` as the design's first decision gives it: `LEAST`, `FOLDER`, `for_user`, `open`, and a `KeyStore` that keeps and reads each key through `encrypt --user` and `decrypt --user`, the credential in `credstore.encrypted` beside its `host.toml`, made mode 0700. `credential_store_for("linux")` opens `SystemdCreds::for_user`. The docs of `src/lib.rs`, `src/key.rs`, `src/keychain.rs` and `src/systemd.rs` say where each operating system keeps the key, naming the claims they rest on, and `lib.rs` exports `SystemdCreds`. True when `devenv shell -- moon run attach:lint` passes.
- [ ] 1.2 Add `src/tests/systemd.rs`, over a script of the test's own that stands in for `systemd-creds` in a folder apart from the `host.toml`'s: it records each run's arguments and what `encrypt` reads on standard input, says the systemd version it is given, and seals by turning each hex digit into a letter. Its tests are `a_key_kept_and_read_back`, `the_credentials_name_and_place`, `the_key_on_no_command_line_and_in_no_clear_file`, `no_key_kept_under_a_name`, `a_credential_that_is_no_key`, and `an_old_or_missing_systemd`, one table of the three refusals compared with their words. `another_operating_system` in `src/tests/keychain.rs` asks for `freebsd`'s store, and `crates/weir-attach/moon.yml`'s comment on the test task says that the tests stand in for `systemd-creds` with a script of their own. True when `devenv shell -- moon run attach:test-files -- tests::systemd` and `devenv shell -- moon run attach:test-files -- another_operating_system` pass.

## 2. The checks

- [ ] 2.1 The change validates and archives cleanly. True when `devenv shell -- moon run root:changes` passes.
- [ ] 2.2 The checks of the project the change touches pass. True when `devenv shell -- moon run attach:format attach:lint attach:typecheck attach:test` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that host-key holds
  its requirements.
