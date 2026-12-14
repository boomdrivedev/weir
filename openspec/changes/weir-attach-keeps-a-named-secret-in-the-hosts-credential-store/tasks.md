# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name.
Each check runs as written, through the shell. A project's
`test-files` task passes what follows `--` to `cargo test -p <crate>`,
so `-- <name>` runs the tests whose path holds `<name>`. Each doc that
rests on a claim names it. No doc or test names a tool of the family:
a test's tool is `example`
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`). No test holds a credential: a
test's secret is random bytes, or fixed bytes that are no credential
(`no-credential-in-the-repository`).

## 1. A secret's name, its bytes and its stores' trait

- [x] 1.1 A new `src/secret.rs` holds `SecretName` and `Secret` as the design's decisions 1 and 2 give them. `SecretName::of(folder, tool, name)` refuses a relative folder and a tool's name or a secret's name outside 1 to 32 lowercase ASCII letters, digits and hyphens with a letter first, and gives the service and credential `weir-attach.<tool>.<name>`, the account, the folder's SHA-256 digest in lowercase hex, and the folder. `Secret::new` takes 1 to 2048 bytes into memory that is wiped when it drops, refuses another length, and its debug form is `Secret(..)`. `KeyError` gains `RelativeFolder`, `SecretName`, `SecretLength` and `SecretNotGivenBack`, as decision 4 gives them, with words that hold no byte of a secret. `src/lib.rs` exports `SecretName`, `Secret` and the bound of 2048 bytes. A new `src/tests/secret.rs`, listed in `src/tests/mod.rs`, holds `the_stores_names_of_a_secret`, `a_relative_folder`, `names_that_are_refused` (one table over each name, as the tool's name and as the secret's), `an_empty_or_a_longer_secret` and `a_secrets_debug_form`. True when `devenv shell -- moon run attach:test-files -- tests::secret` passes.
- [x] 1.2 `SecretStore`, with `keep_secret` and `read_secret`, and `keep_secret_and_read_back`, which keeps a secret, reads it back and refuses with `SecretNotGivenBack` where the store gives another secret or none, as decision 3 gives them; `src/lib.rs` exports both. `src/tests/secret.rs` gains `a_store_that_does_not_give_the_secret_back`, over a store of the test's own that keeps without error and then gives another secret, and then none. True when `devenv shell -- moon run attach:test-files -- a_store_that_does_not_give_the_secret_back` passes.

## 2. The macOS keychain keeps a secret

- [x] 2.1 `Keychain` implements `SecretStore` through `/usr/bin/security` alone, as decisions 2 and 3 give it: the keep's one line on the standard input of `security -i`, `add-generic-password -U -s <service> -a <account> -w <standard base64>` and the quoted keychain where one is given; the read's `find-generic-password -s <service> -a <account> -w` and the keychain, exit 44 as no secret kept; an item that does not decode to 1 to 2048 bytes refused, naming the run and none of the item. A key and a secret share the run that keeps and the run that reads. `src/tests/keychain.rs` gains `the_secret_on_no_command_line` and `the_longest_line`, whose keychain is a file at a path of 1000 bytes in a scratch folder, and, on macOS alone, over a keychain made for the test, `a_secret_kept_and_read_back`, `no_secret_kept_under_a_name`, `the_largest_secret`, `another_tool_another_name_and_another_folder` and `a_secret_and_a_hosts_key_in_one_folder`. True when `devenv shell -- moon run attach:test-files -- tests::keychain` passes.

## 3. systemd-creds keeps a secret on Linux

- [x] 3.1 `SystemdCreds` implements `SecretStore`, as decisions 1, 2 and 3 give it: the credential `weir-attach.<tool>.<name>` in `credstore.encrypted` inside the tool's folder, made mode 0700; `encrypt --user --name=<credential> - <file>` with the secret's bytes on standard input, and `decrypt --user --name=<credential> <file> -`; no credential file as no secret kept, with no run but `--version`; output of 0 or more than 2048 bytes refused, naming the run and none of the output. A key and a secret share the runs of `encrypt` and `decrypt`. The words of `NoSystemdCreds`, `OldSystemd` and `NoSystemdVersion` name a host's key and a tool's secret, and `an_old_or_missing_systemd` compares the new words. The script that stands in for `systemd-creds` in `src/tests/systemd.rs` seals any bytes so that no byte of a secret stands in the clear in the file it writes. `src/tests/systemd.rs` gains `a_secret_kept_and_read_back`, `a_secrets_credential_and_its_place`, `the_secret_on_no_command_line_and_in_no_clear_file`, `no_secret_kept_under_a_name`, `a_credential_that_is_no_secret`, `an_old_systemd_keeps_no_secret`, `the_largest_secret`, `another_tool_another_name_and_another_folder` and `a_secret_and_a_hosts_key_in_one_folder`. True when `devenv shell -- moon run attach:test-files -- tests::systemd` passes.

## 4. The store of each operating system

- [x] 4.1 `secret_store` and `secret_store_for(os)` give the keychain for `macos`, open `SystemdCreds::for_user` for `linux`, and refuse any other operating system with `NoStore`, as decision 3 gives them; `src/lib.rs` exports both. The words of `NoStore` name a host's key and a tool's secret, the macOS keychain and `systemd-creds`, and `another_operating_system` in `src/tests/keychain.rs` compares the new words. `src/tests/secret.rs` gains `another_operating_system_keeps_no_secret`, which asks for `freebsd`'s store of secrets in a scratch folder and finds no file written. True when `devenv shell -- moon run attach:test-files -- another_operating_system` passes.
- [ ] 4.2 The crate's docs say that weir keeps a tool's named secret beside the host's key: the doc of `src/lib.rs`, of `src/secret.rs`, `src/keychain.rs` and `src/systemd.rs`, and of `KeyError` in `src/key.rs`, each naming the claims it rests on, and `crates/weir-attach/Cargo.toml`'s `description`. No doc names a tool of the family. True when `devenv shell -- moon run attach:test-files -- tests::names` passes and `devenv shell -- moon run attach:lint` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that `tool-secret`
  holds its requirements.
