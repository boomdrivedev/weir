# Proposal

## Why

A host keeps any number of drives, and no drive is special
(`a-drive-is-the-same-with-or-without-the-cloud`). The host's
`host.toml` files list them: each account's file its drives, and the
host's own file each drive that no account holds, with the default
drive (`host-toml-lists-every-drive-the-host-keeps`). A tool takes its
drive from `--drive`, else its variable, else the drive that keeps the
repository it runs in, else the host's default drive
(`a-tool-takes-the-named-drive-else-its-repositorys-else-the-default`).

weir reads one account's `host.toml` at a time, has no form for the
host's own file, and treats the drive `local` as one that never syncs.
Each tool takes `--drive`, else its variable, else `local`, and boom and
sluice each pick an account's file for a drive by code of their own,
which differ on a file that does not read. So a command in a drive's
repository that names no drive reads `local`, which holds none of that
drive's records. weir becomes the one owner of the host's drives: it
lists every drive the host keeps, and resolves each tool's drive the
same way for every tool.

## What Changes

- weir reads the host's own `host.toml`, at the top of the folder that
  holds the host's `host.toml` files, in a form of its own,
  `weir-host-drives/1`: the default drive, and each drive that no
  account holds with its id, its name and its repositories.
- weir lists every drive that the host keeps from that folder: the
  drives of each account's `host.toml` under `accounts/`, in the order
  of the accounts' ids, then the host's own, each drive once, with its
  name, its repositories, and the account file that names it, where one
  does. A file that does not read is given beside the list, never
  passed over in silence.
- weir resolves a tool's drive from what the tool gives: its
  `--drive`, its variable, and the repository it runs in, each matched
  against the list, else the host's default drive. A drive is named by
  its id or its name. An id that no file lists is taken as given, so a
  CI job that names its drive by id with no `host.toml` keeps working
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`).
- A drive of an account's `host.toml` may list the stores that the
  cloud keeps for it, `stores`. A store syncs only while an account's
  file names its drive and the drive holds the store
  (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`). A
  drive that lists no stores holds every store, as every file that the
  cloud's attach writes today.
- **BREAKING** weir-attach's `Drive` gains `stores`. Each tool that
  writes a `Drive` gives it when it takes weir's next revision.
- **BREAKING** No drive is special: weir-resident drops `LOCAL` and
  `DriveId::is_local`. A store of the drive `local` takes its backend as
  any drive's store does, from `host.toml` or from its tool's sync, and
  reads `host.toml` as any opening does.
- weir-resident's check of a drive's id is weir-attach's, so the host's
  files and a store's opening take one form of drive id.

## Capabilities

### New Capabilities

- `host-drives`: the host's own `host.toml` and its form, and the list
  of every drive that the host keeps across the host's `host.toml`
  files, with each drive's repositories and the account file that names
  it.
- `tool-drive`: which drive a tool takes: its named drive, else its
  variable's, else the drive that keeps its repository, else the host's
  default drive, and each refusal.

### Modified Capabilities

- `host-attachment`: a drive of an account's `host.toml` may hold
  `stores` beside `id` and `name`, which weir reads and writes.
- `store-sync`: a store's backend follows `host.toml` for every drive,
  `local` among them, and only where the drive holds the store; a
  `host.toml` that does not read refuses the opening of a store of any
  drive; a store of any drive syncs as its tool gives.

## Impact

- `crates/weir-attach/src/attachment.rs`: `Drive::stores` and
  `Drive::holds`, read and written.
- New `crates/weir-attach/src/drives.rs`: the host's own file, the list
  of the host's drives, and `is_drive_id`. New
  `crates/weir-attach/src/resolve.rs`: the resolution of a tool's drive.
  `crates/weir-attach/src/lib.rs` exports them.
- `crates/weir-attach/src/calls.rs`: the attach writes each drive with
  no `stores`, since the cloud's answer gives none.
- `crates/weir-resident/src/store.rs`, `sync.rs` and `kit/mod.rs`: no
  `LOCAL`, a backend only for a drive that holds the store, and
  `DriveId::new` through `is_drive_id`.
- Tests in `crates/weir-attach/src/tests/` and
  `crates/weir-resident/src/tests/`.
- Every tool of the family takes the resolver, the list and the new
  `Drive` in its own change, at its next take of weir. Making a drive
  in the host's own file, naming the default, and moving each host's
  `local` to a drive with an id are their writers', not weir's.
