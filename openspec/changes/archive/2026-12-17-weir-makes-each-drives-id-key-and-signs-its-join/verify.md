# Verify: weir-makes-each-drives-id-key-and-signs-its-join

The work on `change/weir-makes-each-drives-id-key-and-signs-its-join` at
`b98e4daa`, against `bolt/weir-signs-each-drives-join-with-its-id-key` at
`7f6a3467`, which is the branch's merge base. The work holds, and the
change is fit to archive.

## The checks

`sluice exec bolt/weir-signs-each-drives-join-with-its-id-key`, run once in
the place at `b98e4daa`, with no command after it: **passed**, 68 tasks,
their results recorded under their keys for `b98e4da`. The bolt requires
`#check-static` alone (`.config/sluice.toml`): the format, lint and
typecheck of each affected project, `drive-id` among them, with
`root:lint-licenses`, `root:lint-toml`, `root:lint-yaml` and the other
root lints, and no test.

The tasks' own checks name unit tests that the gate does not run. This
stage ran the filters that the tasks name in their "True when", each
`devenv shell -- moon run <project>:test-files -- <filter>`, and no other
suite or layer:

| Task | Filter | Result |
|---|---|---|
| 1.1 | `drive-id … tests::names` | passed, 2 tests |
| 1.2 | `drive-id … tests::key::key_` | passed, 5 tests |
| 1.3 | `drive-id … tests::join::join_` | passed, 3 tests |
| 1.4 | `drive-id … tests::check::check_` | passed, 5 tests |
| 2.2 | `attach … tests::id_key::name_` | passed, 2 tests |
| 2.3 | `attach … tests::keychain::id_key_` | passed, 3 tests, the two of a keychain made for the test among them (macOS) |
| 2.4 | `attach … tests::systemd::id_key_` | passed, 3 tests |
| 2.5 | `attach … tests::id_key::store_` | passed, 1 test |
| 3.1 | `attach … tests::make::make_` | passed, 7 tests |
| 4.1 | `attach … tests::joins::proofs_` | passed, 4 tests |
| 4.2 | `attach … tests::joins::forget_` | passed, 3 tests |
| 4.3 | `attach … tests::names` | passed, 3 tests |

The spec's fixed values were also computed apart from the crate, from
RFC 8032's first test key and RFC 9562's version 5 over SHA-1: the line
`ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea`,
the id `18bff7b3-2316-55de-aade-38259fb31fd0` in the namespace
`46cfbe64-2e20-4618-bea5-d19f7f1f8692`, and the account
`453ff9fd258fac04eb4e39410d954cb68ffc7ad7b168eb9f941e2a32aacdb405`, the
SHA-256 of `/Users/example/.config/attach/host.toml`. Each is the value
that the spec and its test hold.

## OpenSpec

- `openspec instructions apply --change weir-makes-each-drives-id-key-and-signs-its-join --json`:
  state `all_done`, each of the 13 tasks (1.1 to 1.4, 2.1 to 2.5, 3.1,
  4.1 to 4.3) done.
- `openspec validate weir-makes-each-drives-id-key-and-signs-its-join --strict`:
  `Change 'weir-makes-each-drives-id-key-and-signs-its-join' is valid`.

## Requirements and scenarios

### drive-id

All tests below are in `crates/weir-drive-id/src/tests/`.

| Requirement | Scenario | Held by |
|---|---|---|
| A drive's id key is an Ed25519 key given as an ssh-ed25519 line | The line of a known key | `DriveIdKey::from_seed` and `line()`, through `weir_sign::key_line` with no comment (`src/key.rs`); `key::key_the_line_of_a_known_key` |
| A drive's id is the version 5 UUID of its id key's public key | The id of a known key | `drive_id_of`, `Uuid::new_v5(&ID_NAMESPACE, public)` in lower case; `key::key_the_id_of_a_known_key` |
| | Every key's id | The property `key::key_every_keys_id`: two derivations equal, 36 characters, version 5, RFC 9562's variant, letters, digits and `-` alone, `is_host_drive_id`, and the hex round trip of `secret_hex` and `from_secret_hex` |
| | Ids that are no host's drive's | `is_host_drive_id` takes only a version 5 UUID of RFC 9562's variant whose hyphenated lower-case form is the text; `key::key_ids_that_are_no_host_drives`, the five cases |
| The act of a join names its format, the drive and the Account | The act of a join | `act` puts a NUL byte before each field after `weir-drive-join/1` (`src/join.rs`); `join::join_the_act_of_a_join` |
| | An Account's id that no act holds | `NoAct::Empty` and `NoAct::Nul`, each naming the Account's id; `join::join_an_accounts_id_that_no_act_holds`, through `act` and `sign_join` |
| A join's proof is the id key's SSH signature of the act | A proof read back | `sign_join` signs with `ssh-key` in the process, `weir-drive-join`, SHA-512, `\n` line ends; `join::join_a_proof_read_back` reads it with `SshSig` and verifies it against the line's key |
| The check takes a proof only where each check passes in order | Every proof that weir signs | The property `check::check_every_proof_that_weir_signs`, over random seeds and Account ids of no NUL byte |
| | A copied id | `Refusal::AnotherDrive`, before the act is formed; `check::check_a_copied_id` |
| | A proof copied into another Account | `Refusal::Proof(DoesNotVerify)`; `check::check_a_proof_copied_into_another_account` |
| | Lines that are no id key | `Refusal::NotAKey` naming the line, and `Refusal::KeyType` naming `sk-ssh-ed25519@openssh.com`; `check::check_lines_that_are_no_id_key` |
| | Proofs of no join | `weir_sign::verify` in `weir-drive-join`, its refusal carried whole; `check::check_proofs_of_no_join`, the four cases compared as their cases |
| No word of weir's holds an id key | An id key's debug form | `Debug` gives `DriveIdKey(<id>)` alone; `key::key_an_id_keys_debug_form` against hex, upper-case hex, a hex prefix, both base64 forms and the byte array |

### drive-id-key

All tests below are in `crates/weir-attach/src/tests/`.

| Requirement | Scenario | Held by |
|---|---|---|
| An id key is named by the host's own host.toml and its drive | The names of an id key | `IdKeyName::of` (`src/id_key.rs`); `id_key::name_the_names_of_an_id_key` |
| | Names that are refused | `IdKeyError::RelativePath` and `IdKeyError::NoHostDrive`, each word first; `id_key::name_names_that_are_refused` |
| On macOS an id key is kept, read and deleted through /usr/bin/security alone | An id key kept, read back and deleted | `impl IdKeyStore for Keychain`: the host's key's add and find runs, and `security delete-generic-password`, waited on by `status()`; `keychain::id_key_an_id_key_kept_read_back_and_deleted`, over a keychain made for the test |
| | A delete of no key | Exit 44 read as `Ok(false)`; `keychain::id_key_a_delete_of_no_key` |
| | The id key on no command line | `keep_id_key_run` gives `-i` as its one argument and the key's hex on standard input; `keychain::id_key_the_id_key_on_no_command_line` holds the keep's, the read's and the delete's arguments against five encodings |
| On Linux an id key is a credential beside the host's own host.toml | An id key kept, read back and deleted | `impl IdKeyStore for SystemdCreds`: `encrypt` and `decrypt` in `credstore.encrypted` beside `host.toml`, and the delete removes the file; `systemd::id_key_an_id_key_kept_read_back_and_deleted`, the runs compared as text |
| | The id key on no command line and in no clear file | `systemd::id_key_the_id_key_on_no_command_line_and_in_no_clear_file`: `encrypt` reads the 64 hex digits, no argument and no file under the folder holds the key |
| | A delete of no key | A file not found is `Ok(false)`; `systemd::id_key_a_delete_of_no_key`, whose runs are `--version` alone and which makes no folder |
| A host with no credential store weir can use keeps no id key | Another operating system | `id_key_store_for` refuses with `KeyError::NoStore`; `id_key::store_another_operating_system` |
| weir makes a host's drive with its id key and its entry | A drive made in an empty folder | `make_drive` (`src/make.rs`); `make::make_a_drive_made_in_an_empty_folder`, the file compared as text and the store's asks `keep` and `read` |
| | A drive made beside the file's own text | The table is added after the file's text; `make::make_a_drive_made_beside_the_files_own_text` holds the text as a prefix, both drives, the default and the tool's table |
| | Makes at once | `File::lock` on the opened folder; `make::make_makes_at_once`, eight threads, eight drives and eight keys |
| A make that cannot finish leaves no drive and no key | A file that does not read | `parse_own` before any key; `make::make_a_file_that_does_not_read`, no ask of the store |
| | A name that a listed drive has | `IdKeyError::NameTaken`, over `read_host_drives`; `make::make_a_name_that_a_listed_drive_has`, no ask of the store |
| | A store that does not give the key back | `IdKeyError::NotGivenBack`, and the key deleted; `make::make_a_store_that_does_not_give_the_key_back`, asks `keep`, `read`, `delete` |
| | A file that cannot be written | `write_whole`'s error names the file, and the key is deleted; `make::make_a_file_that_cannot_be_written`, the folder at mode 0500 and its entries unchanged |
| weir signs each drive's join when the host attaches | Two drives of the host | `join_proofs` (`src/joins.rs`); `joins::proofs_two_drives_of_the_host`, each proof held to `check_join` |
| | Drives that cannot join | `CannotJoin::NoHostDrive`, `NoKeyKept` and `AnotherKey`; `joins::proofs_drives_that_cannot_join` |
| | A drive that an account holds | `read_host_drives` lists the accounts' files first, so the drive carries its account; `joins::proofs_a_drive_that_an_account_holds`, no ask of the store |
| | Asks that are refused | `act("", account)` and `read_own_drives` before any key; `joins::proofs_asks_that_are_refused` |
| weir deletes the id key of each drive that an account's host.toml lists | A joined drive | `forget_joined_id_keys`; `joins::forget_a_joined_drive` |
| | A drive that the cloud made | A drive whose id is no host's drive's id is passed over; `joins::forget_a_drive_that_the_cloud_made`, no ask of the store |
| | A second delete | `joins::forget_a_second_delete` |

## Beside the tasks

- The workspace `Cargo.toml` lists `crates/weir-drive-id` among `members`,
  gives it and `weir-attach` their lines in its header, and takes `uuid`
  with `v5` beside `v4`, its comment naming the drive's id.
  `.moon/workspace.yml` lists `drive-id`. The inputs of every task of
  `attach`, `resident` and `ledger` that name their crates' folders name
  `/crates/weir-drive-id/**/*` and `/crates/weir-sign/**/*` too.
  `deny.toml` is unchanged, and `root:lint-licenses` passes.
- `weir-attach`'s `write_attachment` gives its write to a temporary file,
  synced and renamed, to `write_whole`, which `make_drive` calls, and
  `parse_own` is `pub(crate)`. Neither changes what an existing caller
  sees.
- The design names its one departure,
  `each-process-a-tool-starts-goes-through-weir-residents-child-call`:
  the id key's runs of `security` and `systemd-creds` go through std's
  `Command`, as the host's key's runs do, since `weir-resident` builds on
  `weir-attach`.
- The words of `KeyError::NoStore`, which task 2.5 takes, speak of a
  host's key or a tool's secret, not an id key. They name `freebsd`, the
  macOS keychain and `systemd-creds`, as the scenario asks.
- `id_key::store_another_operating_system` makes a scratch folder that
  `id_key_store_for` is never given, since it takes no path. The scenario
  holds because the refusal touches no file, not by the folder's count.
- A refusal of a make after its keep deletes the key and drops a failed
  delete, answering the first error. The design's risks take the key of
  no listed drive that such a failed delete leaves.
- No code, doc or test names a tool of the family: `tests::names` in both
  crates passes, with `src/id_key.rs`, `src/make.rs`, `src/joins.rs` and
  their tests added to `weir-attach`'s list.
