# Verify

The work on `change/the-ledgers-copy-syncs-and-a-drive-lists-its-stores`
at `8a66dd99`, against the bolt
`bolt/weir-syncs-while-host-toml-names-them` at `03e797ff`.

## The checks

`sluice exec bolt/weir-syncs-while-host-toml-names-them`, run once:
passed, 8 tasks, recorded under their keys for `8a66dd9`.

| task | outcome |
|---|---|
| `root:format` | passed, 781 files, 0 changed |
| `root:lint-yaml` | passed |
| `attach:format` | passed |
| `attach:lint` | passed |
| `attach:typecheck` | passed |
| `resident:format` | passed |
| `resident:lint` | passed |
| `resident:typecheck` | passed |

## OpenSpec

- `openspec instructions apply --change the-ledgers-copy-syncs-and-a-drive-lists-its-stores --json`:
  `state: all_done`, 8 of 8 tasks complete.
- `openspec validate the-ledgers-copy-syncs-and-a-drive-lists-its-stores --strict`:
  the change is valid.

## The tasks' own checks

Each task's "True when" command, run once:

| task | command | outcome |
|---|---|---|
| 1.1 | `moon run attach:test-files -- tests::attach` | 25 passed |
| 1.1 | `moon run attach:test-files -- tests::drives::listed_` | 8 passed |
| 1.1, 3.1 | `moon run resident:typecheck` | passed in the checks |
| 1.2 | `moon run attach:test-files -- ::syncs_` | 5 passed |
| 1.3 | `moon run attach:lint` | passed in the checks |
| 2.1 | `moon run resident:test-files -- tests::backend` | 21 passed |
| 2.2 | `moon run resident:test-files -- tests::folder` | 15 passed |
| 2.2 | `moon run resident:test-files -- an_object_that_cannot_be_reached` | 1 passed |
| 2.3 | `moon run resident:test-files -- ledger` | 5 passed |
| 2.4 | `moon run resident:lint` | passed in the checks |

No file of `crates/` names `a-drive-that-gives-no-stores-holds-every-store`
(1.3, 2.4).

## The specs against the work

### host-attachment

- **A drive holds the stores that its table lists.** `Drive::stores` is
  a `Vec<String>`, the read gives an empty list where a table has no
  `stores`, and `Drive::holds` asks the list alone
  (`crates/weir-attach/src/attachment.rs`). `stores_a_drive_holds` holds
  its three scenarios, each with the list it reads as.
- **host.toml names the host, its account, the cloud, its drives and
  their stores.** The write puts `stores` after `name` in each drive's
  table, `stores = []` where the list is empty.
  `the_file_of_an_attached_host`, `a_drive_written_with_no_name` (`id`
  and `stores = []` alone), `stores_written_with_a_drive` (written and
  read back as the same attachment) and
  `the_attach_writes_each_drives_stores` (`atlas` with `notes` and
  `files`, `boreas` with `stores = []`) hold its scenarios.

### host-drives

- **weir lists every drive that the host keeps, each once.**
  `DriveAccount::stores` is a `Vec<String>`;
  `listed_two_accounts_and_the_hosts_own_drives` holds `d1` with `notes`,
  `d2` with its account and an empty list, `d3` with no account and the
  default `d3`. The other two scenarios' tests are unchanged and pass.
- **A listed drive syncs only the stores that its account's file
  lists.** `KeptDrive::syncs` asks the crate's one `drive_syncs`, which
  refuses `LEDGER`. The four `syncs_` tests of `src/tests/drives.rs`
  hold its four scenarios, each read through `read_host_drives`.

### store-sync

- **A store's backend follows host.toml.** `backend_of` asks
  `Attachment::syncs(name, drive)` and keeps its refusals
  (`crates/weir-resident/src/sync.rs`). The tests' `attachment` lists
  `notes`; `a_drive_that_holds_the_store` (`files`, `notes`),
  `a_drive_that_does_not_hold_the_store` (`files`, no token asked) and
  `a_drive_that_lists_no_stores` (empty, no token asked) hold the
  scenarios that change, and the rest pass through `tests::backend`.
- **An opening waits on no network.** `an_object_that_cannot_be_reached`
  opens through the tests' `attachment`, which lists `notes`.
- **A note reaches a second host through the store's object.**
  `tests/cloud.rs` adds `test` to each drive's stores before it writes
  each host's `host.toml`, with its module doc saying why; it typechecks.
  The proof runs against the cloud's local stage, which no check of this
  stage runs.
- **The ledger's copy follows the account that host.toml names.**
  `Attachment::syncs` answers for `LEDGER` by the file's `account_id`;
  `Opening::ledger` opens `LEDGER` with the account's id.
  `the_ledgers_copy_of_the_files_account`,
  `the_ledgers_copy_of_another_account` and
  `a_drive_that_lists_the_ledger` (the last two asking no token), and
  `the_ledgers_copys_first_connection` (the ask for `ledger_acct-1` with
  none held, `storeId=ledger_acct-1&transport=ws`,
  `Authorization: Bearer token-1`) hold its four scenarios.

### tool-stores

- **A new store lies in the data folder unless the cloud is its
  backend.** `a_drive_that_host_toml_names` opens through the tests'
  `attachment`, and `the_ledgers_copy_of_the_account_that_host_toml_names`
  makes `<state>/stores/ledger_acct-1/` with no `<data>` folder.
- **A store opens where it lies.** `a_drive_that_joins_the_cloud` opens
  through the tests' `attachment`; the other scenarios are unchanged and
  pass through `tests::folder`.

## Claims

The work names
`a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`
where it says which store syncs, and
`the-ledgers-copy-opens-as-the-store-ledger-of-its-account@5571e78d3612`
where it opens the ledger's copy. That claim is proposed in Boom, with
the design's departure from
`a-store-of-a-drive-is-named-by-its-store-and-its-drive@6595f01b25ab`,
and waits on the person's acceptance.

## Verdict

The checks pass, OpenSpec reads every task done and the change valid,
and the work meets each requirement and scenario of its specs. The
change archives.
