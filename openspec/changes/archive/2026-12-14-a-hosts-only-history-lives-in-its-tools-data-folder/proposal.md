# Proposal

## Why

weir keeps every tool's store in `stores/<store id>/` of the tool's
state folder, whatever its drive. The family's layout gives the state
folder what the cloud gives back, and the data folder what a tool keeps
for good. So a clean-up or a reinstall that clears a state folder
deletes each history that only its host holds, with every release, move
and yes in it. A history that only its host holds lives in its tool's
data folder, and a copy that the cloud gives back lives in the state
folder (`a-history-that-only-its-host-holds-lives-in-the-data-folder`).

## What Changes

- **BREAKING** A tool gives weir both its folders, its data folder and
  its state folder, at each opening of a store, in place of its state
  folder alone. Each tool that opens a store through `weir-resident`
  changes its call when it takes weir's next revision.
- weir makes a new store in `stores/<store id>/` of the data folder
  where the store opens with no backend, and of the state folder where
  its backend is the cloud's object, through `host.toml` or through a
  sync that its tool gives.
- weir opens a store where it lies: in the data folder where its folder
  is there, else in the state folder where its folder is there. A drive
  that joins the cloud keeps its store in the data folder, with nothing
  moved (`a-drive-joins-the-cloud-by-turning-on-its-sync`). weir moves,
  copies and removes no store's folder.
- An opening that cannot tell whether a store's folder is there is
  refused, naming the folder, before weir makes a folder or takes a
  lock.
- The test kit gives its test a scratch data folder beside its scratch
  state folder, and the kit's store, of the drive `local`, lies in the
  kit's data folder.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tool-stores`: a store lies in its tool's data folder or state
  folder: it is made in the data folder with no backend and in the state
  folder with the cloud as its backend, and it opens where it lies; the
  scenarios of one leader and of a store's end name the tool's folders
  in place of its state folder.
- `resident-test-kit`: a kit gives a scratch data folder and state
  folder, and its store lies in the data folder.

## Impact

- `crates/weir-resident/src/store.rs`: `Opening`, `Opening::new`,
  `open_with`, a new `Folders`, and the docs of the module and of
  `STORES`.
- `crates/weir-resident/src/kit/mod.rs`: `Kit::data`, `Kit::store`.
- `crates/weir-resident/src/tests/`: each test that opens a store gives
  both folders; new tests in `folder.rs` for where a store is made and
  where it opens.
- `crates/weir-resident/tests/cloud.rs`: its opening gives both folders.
- Every tool that opens a store through `weir-resident`, flume, sluice,
  timber, boom, Rollway, millpond and headwater among them, gives its
  data folder at its next take of weir. A store that an earlier weir
  made in the state folder still opens there; the one move of each
  store of a drive that no account holds into the data folder is an
  agent's, as the claim's consequences say.
