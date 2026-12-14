# Tasks

One agent works these in order, reading this change (proposal, design,
specs). The crate's unit tests are in `crates/weir-resident/src/tests/`.
A test named for a scenario holds the scenario of that name in the spec
its module names. A project's `test-files` task passes what follows `--`
to `cargo test -p weir-resident --all-features`, so `-- <path>` runs the
tests whose path holds `<path>`, and builds each of the crate's test
targets first. Each doc that rests on a claim names it. No doc or test
names a tool (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. A tool gives weir both its folders

- [x] 1.1 In `crates/weir-resident/src/store.rs`, add `Folders`, with `data` and `state`, each documented, and give `Opening` the field `folders: Folders` in place of `state`; `Opening::new` takes `folders: &Folders` where it took `state: &Path` (design, decision 1). In `open_with`, once `backend_of` and `leader_sync` have answered, look for `stores/<store id>` with `Path::try_exists` in the data folder, then in the state folder, and open the store in the first that holds it; where neither does, make it in the data folder for `Backend::None` and in the state folder for `Backend::Cloud` and `Backend::Given`; where a look fails, refuse with `OpenError::Folder`, naming the path looked for and the error, before any folder is made or lock taken (decisions 2, 3 and 4). The docs of the module, `STORES`, `Opening`, `Opening::new`, `open` and `OpenStore::folder`, and the crate's doc in `src/lib.rs`, say the data folder or the state folder where they said the state, naming `a-history-that-only-its-host-holds-lives-in-the-data-folder` and `a-drive-joins-the-cloud-by-turning-on-its-sync`. In `src/kit/mod.rs`, add `Kit::data`, `data/` of the kit's state folder, made at the kit's start, and open `Kit::store` with the kit's two folders, its docs and the module's saying so (decision 5). In `src/tests/mod.rs`, add `folders(root)`, giving `<root>/data` and `<root>/state`, and say in the module's doc that the tests open their stores in scratch folders; give each opening in `src/tests/backend.rs`, `commit.rs`, `end.rs`, `folder.rs`, `health.rs`, `ids.rs` and `sync.rs`, and in `tests/cloud.rs`, the folders of its scratch folder; and have the three tests of `folder.rs` that name a store's folder name it in the data folder (decision 6). True when `devenv shell -- moon run resident:test-files -- tests::folder::the_folder_of_a_store` passes.
- [x] 1.2 `tests::folder::a_second_opening_of_a_store` opens `notes_local` twice with the same folders, and is refused naming `<data>/stores/notes_local` (tool-stores, "One leader holds a store"). True when `devenv shell -- moon run resident:test-files -- tests::folder::a_second_opening_of_a_store` passes.
- [x] 1.3 `tests::commit::a_stop_token_cancelled` opens `notes_local` again with the same folders once the token is cancelled, and takes its lock (tool-stores, "A store shuts once and then lets its lock go"). True when `devenv shell -- moon run resident:test-files -- tests::commit::a_stop_token_cancelled` passes.

## 2. A new store lies in the data folder unless the cloud is its backend

- [x] 2.1 In `src/tests/backend.rs`, make `host_toml`, `given` and `Refusing` `pub(crate)` for the tests of `folder.rs` (design, decision 6). Add `tests::folder::a_drive_that_host_toml_names`: `notes_<drive>`, opened with a `host.toml` that names `<drive>`, is made in `<state>/stores/notes_<drive>/`, and the data folder holds no `stores/notes_<drive>`. True when `devenv shell -- moon run resident:test-files -- tests::folder::a_drive_that_host_toml_names` passes.
- [x] 2.2 Add `tests::folder::a_drive_that_host_toml_does_not_name`: `notes_<drive>`, opened with a `host.toml` that names only another drive, is made in `<data>/stores/notes_<drive>/`, and the state folder holds no `stores/notes_<drive>`. True when `devenv shell -- moon run resident:test-files -- tests::folder::a_drive_that_host_toml_does_not_name` passes.
- [x] 2.3 Add `tests::folder::a_host_that_is_not_attached`: `notes_<drive>`, opened with a path where no `host.toml` is, is made in `<data>/stores/notes_<drive>/`, and the state folder holds no `stores/notes_<drive>`. True when `devenv shell -- moon run resident:test-files -- tests::folder::a_host_that_is_not_attached` passes.
- [x] 2.4 Add `tests::folder::a_drive_given_a_sync`: `notes_<drive>`, opened with a sync of the tool's own, is made in `<state>/stores/notes_<drive>/`, and the data folder holds no `stores/notes_<drive>`. True when `devenv shell -- moon run resident:test-files -- tests::folder::a_drive_given_a_sync` passes.

## 3. A store opens where it lies

- [x] 3.1 Add `tests::folder::a_drive_that_joins_the_cloud`: `notes_<drive>`, opened with a path where no `host.toml` is, takes a note and shuts; opened again with a `host.toml` that names `<drive>`, at an origin that no server answers, it opens `<data>/stores/notes_<drive>/` with the note and with the cloud's object as its backend, and the state folder holds no `stores/notes_<drive>`. True when `devenv shell -- moon run resident:test-files -- tests::folder::a_drive_that_joins_the_cloud` passes.
- [x] 3.2 Add `tests::folder::a_store_that_lies_in_the_state_folder`: an opening whose data folder is `<state>` makes `notes_local` there with a note and shuts it; an opening with the data folder `<data>` and the state folder `<state>` then opens `<state>/stores/notes_local/` with the note, and `<data>` holds no `stores/notes_local` (design, decision 6). True when `devenv shell -- moon run resident:test-files -- tests::folder::a_store_that_lies_in_the_state_folder` passes.
- [ ] 3.3 Add `tests::folder::a_store_that_lies_in_both_folders`: with `notes_local` holding the note `n1` in `<data>` and `n2` in `<state>`, each made as in 3.2, the opening opens `<data>/stores/notes_local/` with `n1` and not `n2`, and each file of `<state>/stores/notes_local/` keeps its bytes. True when `devenv shell -- moon run resident:test-files -- tests::folder::a_store_that_lies_in_both_folders` passes.

## 4. An opening that cannot look for a store's folder is refused

- [ ] 4.1 Add `tests::folder::a_data_folder_whose_stores_is_a_file`: with a file named `stores` in the data folder, the opening of `notes_<drive>` with a `host.toml` that names `<drive>` is refused with `OpenError::Folder`, naming `<data>/stores/notes_<drive>`, and the state folder holds no `stores/notes_<drive>`. True when `devenv shell -- moon run resident:test-files -- tests::folder::a_data_folder_whose_stores_is_a_file` passes.

## 5. The kit's data folder

- [ ] 5.1 Add `tests::kit::base::the_data_folder_goes_with_the_kit`: a file that the test writes in `kit.data()` is there for the test, and the folder is gone after the kit's end (resident-test-kit, "The data folder of a kit"). True when `devenv shell -- moon run resident:test-files -- tests::kit::base::the_data_folder_goes_with_the_kit` passes.
- [ ] 5.2 Add `tests::kit::store::the_kits_store_lies_in_its_data_folder`: the kit's store's folder is `stores/kit_local/` of `kit.data()`, and `kit.state()` holds no `stores/kit_local` (resident-test-kit, "The kit's store lies in its data folder"). True when `devenv shell -- moon run resident:test-files -- tests::kit::store::the_kits_store_lies_in_its_data_folder` passes.

## 6. The change's specs

- [ ] 6.1 The change's delta specs, `tool-stores` and `resident-test-kit`, archive cleanly into the tree's specs, each requirement as the archive writes it 500 characters or fewer. True when `devenv shell -- moon run root:changes` passes.

## Workflow follow-up

- The verify stage runs the bolt's gate once, after every task is done.
- Archive the change with `openspec archive`, so that tool-stores and
  resident-test-kit hold the renamed, modified and added requirements.
