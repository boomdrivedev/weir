# Verify: a-hosts-only-history-lives-in-its-tools-data-folder

The work on
`change/a-hosts-only-history-lives-in-its-tools-data-folder`, at
`ede764fd`, against `bolt/a-hosts-only-history-is-kept-in-its-data-folder`.
It holds, and the change is ready to archive.

## The checks

`sluice exec bolt/a-hosts-only-history-is-kept-in-its-data-folder`, run
one time: 5 tasks passed, and their results are recorded under their
keys for `ede764f`.

| task | outcome |
|---|---|
| `resident:format`, `resident:lint`, `resident:typecheck` | passed |
| `root:format`, `root:lint-yaml` | passed |

These are the gate's `check-static` tasks for the projects that the
change affects. The stage ran no other suite or layer, so it did not run
the crate's tests. The tests named below were checked by reading them
against their scenarios. The apply stage ticked each task on the
`test-files` run that the task names, and moon's last record of
`resident:test-files` in this place is the passing run of
`tests::kit::store::the_kits_store_lies_in_its_data_folder`.

## OpenSpec

- `openspec instructions apply --change a-hosts-only-history-lives-in-its-tools-data-folder --json`:
  `state: all_done`, 14 of 14 tasks done.
- `openspec validate a-hosts-only-history-lives-in-its-tools-data-folder --strict`:
  `Change 'a-hosts-only-history-lives-in-its-tools-data-folder' is valid`.

## The specs against the work

The code is in `crates/weir-resident/src/store.rs` and
`crates/weir-resident/src/kit/mod.rs`. The tests named without a crate
path are in `crates/weir-resident/src/tests/`.

### tool-stores

| requirement | where it holds | scenario's test |
|---|---|---|
| A store lies in its own folder of its tool's data or state folder | `Folders { data, state }` with named fields. `Opening::new` takes `&Folders`, and `Opening` holds `folders` with no `state` field of its own, so every opening gives both folders. `open_with` makes the folder that `folder_of` answers, with its parents, and boots LiveStore's leader there. `OpenStore::folder` answers it | `folder::the_folder_of_a_store`: the folder is `<data>/stores/notes_local/`, it holds `eventlog.db` after the first commit, and `<state>/stores/notes_local` is not there |
| One leader holds a store | unchanged: `leader.lock` in the folder that `folder_of` answers, taken without a wait | `folder::a_second_opening_of_a_store`: refused with `OpenError::Held` naming `<data>/stores/notes_local`, and the first stays open; `commit::a_store_opened_again_after_its_end`, with the same `folders(root)` |
| A store shuts once and then lets its lock go | unchanged | `commit::a_stop_token_cancelled` (the later opening with the same folders commits), `commit::a_store_shut_then_its_stop_token_cancelled` |
| A new store lies in the data folder unless the cloud is its backend | `folder_of`: where neither `stores/<id>` is there, `Backend::None` gives the data folder's, and `Backend::Cloud` and `Backend::Given` the state folder's. It runs after `backend_of` and `leader_sync`, so the backend is the one `backend_of` reads | `folder::a_drive_that_host_toml_names`, `folder::a_drive_that_host_toml_does_not_name`, `folder::a_host_that_is_not_attached`, `folder::a_drive_given_a_sync`: each asserts the folder made, that it is a folder, and that the other folder's `stores/notes_<drive>` is not there |
| A store opens where it lies | `folder_of` looks in the data folder first, then the state folder, with `Path::try_exists`, and answers the first that is there, whatever the backend. No code moves, copies or removes a store's folder | `folder::a_drive_that_joins_the_cloud` (opens `<data>/stores/notes_<drive>/` with the note and `Backend::Cloud`, state's not there), `folder::a_store_that_lies_in_the_state_folder`, `folder::a_store_that_lies_in_both_folders` (opens the data folder's with `n1` alone, and each file under the state folder's keeps its bytes) |
| An opening that cannot look for a store's folder is refused | `folder_of` returns `OpenError::Folder` naming the path looked for, with "weir could not tell whether the store is there: <error>", where `try_exists` errs. It returns before `open_with` makes a folder or takes `leader.lock` | `folder::a_data_folder_whose_stores_is_a_file`: refused with `OpenError::Folder` naming `<data>/stores/notes_<drive>`, its words name the path, and `<state>/stores/notes_<drive>` is not there |

### resident-test-kit

| requirement | where it holds | scenario's test |
|---|---|---|
| A kit gives a scratch data folder and state folder that go with it | `kit::run` makes `data/` in the kit's scratch state folder at the kit's start, and `Kit::data` answers it, so it goes wherever the state folder goes | `kit::base::the_state_folder_goes_with_the_kit`, `kit::base::the_data_folder_goes_with_the_kit` |
| A kit opens a store for its test | `Kit::store` opens through `open` and `Opening::new` with `Folders { data: kit.data(), state: kit.state() }`, for `LOCAL` | `kit::store::the_kits_store_lies_in_its_data_folder` (`stores/kit_local/` of `kit.data()`, none in `kit.state()`); the kit's existing test of a test store and a wait on it |

## The rest of the change

- Every opening in the tree gives both folders: `kit/mod.rs`, the unit
  tests through `tests::folders(root)`, and `tests/cloud.rs`. No other
  call of `Opening::new` is in the tree.
- The docs of the module, `STORES`, `Folders`, `Opening`,
  `Opening::new`, `open`, `OpenStore::folder` and the crate's in
  `lib.rs` say the data folder or the state folder, naming
  `a-history-that-only-its-host-holds-lives-in-the-data-folder` and
  `a-drive-joins-the-cloud-by-turning-on-its-sync`. No doc or test names
  a tool.
- The design's departure from
  `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`
  is proposed in Boom as its version `816b9eb228c1`, which amends it and
  names `a-history-that-only-its-host-holds-lives-in-the-data-folder@7c5f580fad49`
  as its cause. The code builds that version. It waits on the person's
  acceptance in Boom.
