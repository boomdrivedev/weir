# Verify: weir-attach-keeps-a-named-secret-in-the-hosts-credential-store

The work on
`change/weir-attach-keeps-a-named-secret-in-the-hosts-credential-store`,
at `709c7fe5`, against `bolt/weir-keeps-a-tools-secret-in-the-hosts-credential-store`
(`d7529208`).
It holds, and the change is ready to archive.

## The checks

`sluice exec bolt/weir-keeps-a-tools-secret-in-the-hosts-credential-store`,
run one time: 10 tasks passed, and their results are recorded under their
keys for `709c7fe`.

| task | outcome |
|---|---|
| `attach:format`, `attach:lint`, `attach:typecheck` | passed |
| `resident:format`, `resident:lint`, `resident:typecheck` | passed |
| `root:format`, `root:lint-licenses`, `root:lint-toml`, `root:lint-yaml` | passed |

These are the gate's `check-static` tasks for the projects that the
change affects. The stage ran no wider suite or layer.

Each task's own check, the `attach:test-files` run that its "True when"
names, was run one time on this macOS host, so the keychain's tests that
run on macOS alone ran against a keychain made for each test:

| run | outcome |
|---|---|
| `devenv shell -- moon run attach:test-files -- tests::secret` | 7 passed |
| `devenv shell -- moon run attach:test-files -- a_store_that_does_not_give_the_secret_back` | 1 passed |
| `devenv shell -- moon run attach:test-files -- tests::keychain` | 12 passed |
| `devenv shell -- moon run attach:test-files -- tests::systemd` | 15 passed |
| `devenv shell -- moon run attach:test-files -- another_operating_system` | 2 passed |
| `devenv shell -- moon run attach:test-files -- tests::names` | 2 passed |

`attach:lint`, which task 4.2 also names, passed in the `sluice exec` run.

## OpenSpec

- `openspec instructions apply --change weir-attach-keeps-a-named-secret-in-the-hosts-credential-store --json`:
  `state: all_done`, 6 of 6 tasks done.
- `openspec validate weir-attach-keeps-a-named-secret-in-the-hosts-credential-store --strict`:
  `Change 'weir-attach-keeps-a-named-secret-in-the-hosts-credential-store' is valid`.

## The specs against the work

### tool-secret

| requirement | where it holds | scenario's test |
|---|---|---|
| A secret is named by its tool's folder, its tool and its name | `SecretName::of` refuses a folder that is not absolute (`RelativeFolder`) and a name outside 1 to 32 of `[a-z0-9-]` with a letter first (`SecretName { part, given }`, whose words name the name and whether it is the tool's or the secret's), and runs nothing. The service and credential are `weir-attach.<tool>.<name>`, the account the lowercase hex SHA-256 of the folder's bytes; `3f3baeae…a978` is the SHA-256 of `/Users/example/.config/example` | `tests::secret::the_stores_names_of_a_secret`, `tests::secret::a_relative_folder`, `tests::secret::names_that_are_refused` (each of the six names, as the tool's and as the secret's) |
| A secret holds 1 to 2048 bytes | `Secret::new` refuses 0 and more than `MOST_SECRET_BYTES` with `SecretLength(length)`, whose words name the length and 2048, before any store runs | `tests::secret::an_empty_or_a_longer_secret`; the largest secret in `tests::keychain::the_largest_secret` and `tests::systemd::the_largest_secret` |
| A secret is given back under its three parts alone | the keychain's service holds the tool and the name and its account the folder; the Linux credential is named by the tool and the name and lies in the folder. A read where none is kept is `Ok(None)`. A keep replaces: `add-generic-password -U` on macOS, `encrypt` over the file on Linux | `another_tool_another_name_and_another_folder` and `a_secret_and_a_hosts_key_in_one_folder`, each in `tests::keychain` and `tests::systemd` |
| A secret is read back before its keep ends | `keep_secret_and_read_back` keeps, reads back and refuses with `SecretNotGivenBack { folder, tool, name }` where the store gives another secret or none, as design decision 3 gives it and as `key_for_attach` does for a key | `tests::secret::a_store_that_does_not_give_the_secret_back` (another secret, then none, and an honest store) |
| On macOS a secret is kept and read through /usr/bin/security alone | `Keychain`'s `keep_secret` runs `/usr/bin/security -i` with one line on standard input that holds the secret in `STANDARD` base64 with padding; `read_secret` runs `find-generic-password -s -a -w`, exit 44 as none kept. Each run is waited on, and no file is written | `tests::keychain::a_secret_kept_and_read_back`, `tests::keychain::no_secret_kept_under_a_name`, `tests::keychain::the_secret_on_no_command_line` (arguments are `-i` alone, and hold the secret in none of its encodings) |
| On macOS each line that security reads holds 4096 bytes or fewer | `add_run` refuses a line over `LINE` (4096). The longest line, of a 2048-byte secret, names of 32 characters and a keychain path of 1000 bytes, is 3912 bytes, and 3935 at macOS's longest path of 1023 bytes | `tests::keychain::the_longest_line` (3912 bytes, one line, ending with the quoted path) |
| On Linux a secret is a credential in its tool's folder | `SystemdCreds`'s `keep_secret` makes `<folder>/credstore.encrypted` with mode 0700 and runs `encrypt --user --name=<credential> - <file>` with the bytes on standard input; `read_secret` runs `decrypt --user --name=<credential> <file> -`, and runs nothing where the file is not there. The store is opened only after `--version` names systemd 256 or later | `tests::systemd::a_secret_kept_and_read_back` (two stores opened apart), `a_secrets_credential_and_its_place` (the runs and mode 0700), `the_secret_on_no_command_line_and_in_no_clear_file`, `no_secret_kept_under_a_name` (`--version` alone), `an_old_systemd_keeps_no_secret` (names 255, 256 and a tool's secret) |
| No word of weir's holds a secret | `Secret`'s debug form is `Secret(..)`; each `KeyError` of a secret names its parts, its length or its run and none of its bytes; a decrypted credential or keychain item outside 1 to 2048 bytes is refused with `Store { run, why }` and none of what it gave | `tests::secret::a_secrets_debug_form`, `tests::systemd::a_credential_that_is_no_secret` (2049 bytes, and 0) |
| A host with no credential store weir can use keeps no secret | `secret_store_for` refuses any operating system but `macos` and `linux` with `NoStore(os)`, whose words name the operating system, a tool's secret, the macOS keychain and `systemd-creds`, and writes nothing | `tests::secret::another_operating_system_keeps_no_secret`, `tests::keychain::another_operating_system` |

The doc of `src/lib.rs`, `src/secret.rs`, `src/keychain.rs`,
`src/systemd.rs` and `KeyError`, and the `description` of
`crates/weir-attach/Cargo.toml`, say that weir keeps a tool's named
secret beside the host's key and name the claims they rest on; no doc
names a tool of the family (`tests::names`).

## Notes

- `SecretStore::keep_secret` is a store's own keep and does not read
  back, as `KeyStore::keep` does not; the read-back is
  `keep_secret_and_read_back`, as design decision 3 gives it. A caller
  keeps a secret through it.
- `credstore.encrypted` is made with mode 0700 where it is not there; a
  folder that is already there keeps its mode, as for the host's key,
  through the one `make_folder`.
- The decision that the design proposes,
  `weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name`
  (`ed3cbc8bf108`), is proposed in Boom and waits on the person's
  acceptance. The code cites it by name.
