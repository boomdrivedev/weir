# Verify

The verification of `weir-resolves-each-tools-drive-and-lists-every-drive-the-host-keeps`
on `change/weir-resolves-each-tools-drive-and-lists-every-drive-the-host-keeps`
at `26bebc8c`, cut from `bolt/each-tool-reads-the-hosts-drives-through-weir`.

The work holds. The checks pass, OpenSpec validates the change, every
task is done and its check passes, and the work meets every requirement
and scenario of the change's four specs.

## The gate's checks

`sluice exec bolt/each-tool-reads-the-hosts-drives-through-weir`, run
once with no command: **passed, 10 tasks**. These are the checks that
the repository names for the projects that the branch touches, among
them `root:format`, `root:lint-licenses`, `root:lint-toml`,
`attach:typecheck`, `attach:lint`, `resident:typecheck` and
`resident:lint`. sluice recorded the 10 results under their keys for
`26bebc8`. cargo-deny warned that the `livestore*` crates give no
licence field, as it does on the bolt. It printed `licenses ok`.

## OpenSpec

- `openspec validate weir-resolves-each-tools-drive-and-lists-every-drive-the-host-keeps --strict`:
  `Change '…' is valid`.
- `openspec instructions apply --change … --json`: `state: all_done`.
  All 15 tasks are ticked.

## Each task's check

Each task's check, run as the task names it, through
`devenv shell -- moon run …`:

| task | check | outcome |
|---|---|---|
| 1.1 | `attach:test-files -- tests::drives::drive_ids` | pass, 1 test |
| 1.2 | `attach:test-files -- ::stores_`, `resident:typecheck` | pass, 4 tests; pass |
| 2.1 | `attach:test-files -- tests::drives::own_` | pass, 9 tests |
| 2.2 | `attach:test-files -- tests::drives::listed_` | pass, 8 tests |
| 2.3 | `attach:test-files -- tests::drives::repositories_` | pass, 6 tests |
| 3.1 | `attach:test-files -- tests::resolve::taken_` | pass, 3 tests |
| 3.2 | `attach:test-files -- tests::resolve::named_` | pass, 5 tests |
| 3.3 | `attach:test-files -- tests::resolve::repository_` | pass, 3 tests |
| 3.4 | `attach:test-files -- tests::resolve::default_` | pass, 4 tests |
| 3.5 | `attach:test-files -- tests::resolve::unread_` | pass, 4 tests |
| 4.1 | `resident:test-files -- tests::ids`, `resident:test-files -- tests::kit` | pass, 4 tests; pass, 7 tests |
| 4.2 | `resident:test-files -- tests::backend` | pass, 17 tests |
| 4.3 | `resident:lint` | pass |
| 5.1 | `attach:lint attach:format root:lint-toml` | pass |
| 5.2 | `attach:test-files -- tests::names` | pass, 2 tests |

## The specs against the work

### host-attachment

- **host.toml names the host, its account, the cloud and its drives.**
  `Drive` holds `stores: Option<Vec<String>>`. `write_attachment` writes
  it after `name` only where it is `Some`. The attach in `calls.rs` gives
  each drive `stores: None`. The tests are `stores_written_with_a_drive`,
  which writes a drive with its stores and reads it back, and
  `stores_none_from_an_attach`.
- **weir reads host.toml whole and refuses a file it cannot read.** A
  drive allows `id`, `name` and `stores`. `texts` refuses a `stores`
  that is not an array of text at `drives[<n>].stores`. The test is
  `stores_that_are_not_an_array_of_text`. The earlier refusals of an
  unknown key, a later format, and two refusals at once keep their tests
  in `tests/attachment.rs`.
- **A drive with no stores holds every store.** `Drive::holds`, through
  `holds`, is true where `stores` is `None`, and otherwise only where
  `stores` names the store. So an empty list holds none. The test is
  `stores_a_drive_holds`, which covers all three scenarios.

### host-drives

- **The host's own host.toml names its format, its default drive and its
  drives.** `read_own_drives` and `parse_own` give `OwnDrives`, with its
  `default_drive`, its `drives` in the file's order and its `tools`
  table. A missing file gives `Ok(None)`. The tests are
  `own_two_drives_and_a_default`, `own_a_file_of_its_format_alone`,
  `own_a_tools_own_key` and `own_no_file`.
- **weir reads the host's own host.toml whole and refuses a file it
  cannot read.** `parse_own` refuses all of these:
  - a missing format or another format
  - a value of the wrong type
  - a drive key other than `id`, `name` and `repositories`
  - an id or a `default_drive` that is not of a drive id's form
  - a repository that is not `<owner>/<name>`
  - an id that a drive earlier in the file holds, at `drives[<n>].id`

  It gives every refusal at once, in the order `format`,
  `default_drive`, `drives`. The tests are
  `own_a_file_with_no_format`, `own_a_key_of_an_accounts_file_in_a_drive`,
  `own_one_id_for_two_drives`, `own_three_refusals_at_once` and
  `own_the_other_refusals`.
- **weir reads the host's drives at the folder its caller gives.**
  `read_host_drives(folder)` reads only `folder/host.toml` and
  `folder/accounts/*/host.toml`. It reads no variable and no setting. A
  missing file gives nothing. The tests are `listed_an_empty_folder` and
  `listed_an_accounts_folder_with_no_host_toml`.
- **weir lists every drive that the host keeps, each once.** The account
  folders are sorted by name. Their drives come first, each in its
  file's order, then the host's own drives. `keep` drops an id already
  listed. Each account's drive carries a `DriveAccount` with its file,
  its account id and its stores. The tests are
  `listed_two_accounts_and_the_hosts_own_drives`, which also holds the
  task's `syncs` cases for `d1`, `d2` and `d3`,
  `listed_a_drive_that_has_joined_an_account` and
  `listed_two_accounts_that_name_one_drive`.
- **An account's drive keeps the repositories registered to it.**
  `registered` reads `registered_repositories.<drive id>` in either
  form: an array of addresses, or a table of addresses whose records
  give a `was` array. Any other form gives no repository.
  `KeptDrive::keeps` matches the address or an earlier name in any case.
  The tests are `repositories_as_an_array`,
  `repositories_with_their_earlier_names`, `repositories_never_sent`,
  `repositories_of_another_form`, `repositories_of_the_hosts_own_drive`
  and `repositories_kept_in_any_case`.
- **A host.toml that does not read is given beside the list.** A file
  that does not read goes to `HostDrives::unread`, in the order the
  files were read. The drives of the other files are still listed. An
  `accounts` that cannot be listed is refused as `AttachmentError::Io`,
  naming its path. The tests are
  `listed_an_accounts_file_of_a_later_format`,
  `listed_the_hosts_own_file_that_does_not_read` and
  `listed_an_accounts_folder_that_is_a_file`.

### tool-drive

- **A tool's drive is its named drive, else its variable's, else its
  repository's, else the default.** `take_drive` passes over an empty
  value through `given`. It answers a `TakenDrive` with the id, the
  `DriveFrom` and the drive's entry. The tests are
  `taken_each_of_the_four`, `taken_past_an_empty_name` and the property
  test `taken_first_one_given_for_every_ask`.
- **A drive is named by its id or by its name.** `by_id_or_name` tries
  four things in order:
  1. the listed drive of that id
  2. the one listed drive of that name, refusing two as
     `OneNameTwoDrives`
  3. the text taken as an id that no file lists, with no entry
  4. otherwise a refusal as `NotADrive`

  The tests are the five `named_` tests. Each refusal is compared with
  its words, for both the named drive and the variable.
- **A repository's drive is the one listed drive that keeps it.** One
  drive that keeps the repository is taken. Two are refused as
  `TwoDrivesKeep`, naming the repository and both ids. None goes on to
  the default. The tests are `repository_by_an_earlier_name`,
  `repository_that_two_drives_keep` and
  `repository_that_no_drive_keeps`.
- **The default drive is the listed drive that the host's own file
  names.** `default` finds the `default_drive` id in the whole list,
  whichever file lists it. Otherwise it refuses, naming the host's own
  file:
  - `NoDefault` with `there: true` where the file names no default
  - `NoDefault` with `there: false` where there is no file, and its
    words say that the host keeps no default drive
  - `DefaultNotKept` where no file lists the default, naming the id

  The tests are the four `default_` tests, each read from a scratch
  folder and compared with its words.
- **A host.toml that does not read refuses a drive it could hold.**
  Where `unread` is not empty, weir refuses as `Unread` each of these
  that no file that reads lists: a named drive, a variable's drive, a
  repository's drive, and the default. A drive that a file that reads
  lists is still taken. The tests are the four `unread_` tests: the
  three scenarios and the default.

### store-sync

- **A store's backend follows host.toml.** `backend_of` takes the
  store's name. It gives `Backend::Cloud` only where the file names the
  drive and `Drive::holds` the store. No drive is special any more:
  `LOCAL` and `is_local` are gone, and nothing in `crates/` names them.
  The tests are `a_drive_that_host_toml_names`,
  `the_drive_local_on_an_attached_host`, `a_drive_that_holds_the_store`,
  `a_drive_that_does_not_hold_the_store` (no backend and no token
  asked), `a_drive_that_host_toml_does_not_name` and
  `a_host_that_is_not_attached`.
- **A host.toml that does not read refuses the opening.**
  `read_attachment` runs for every drive, before the folder is made and
  before the lock is taken. The tests are
  `a_host_toml_of_a_later_format` and
  `the_drive_local_beside_a_host_toml_that_does_not_read`. The second
  checks that no folder is made and no token is asked for, whether the
  unread file names `local` or another drive.
- **A store syncs as its tool gives.** `Backend::Given` is taken for
  every drive, and no `host.toml` is read. The tests are
  `a_drive_given_a_sync` and `the_drive_local_given_a_sync`.

## Beside the specs

- `DriveId::new` calls `weir_attach::is_drive_id`, so a store's opening
  and the host's files check a drive id in one form. The test is
  `drive_ids_are_letters_digits_dashes_and_underscores`.
- `tests::names` reads `drives.rs`, `resolve.rs` and their tests, and
  finds no tool of the family named in them.
- Every `Drive` built in `crates/` gives `stores`.
