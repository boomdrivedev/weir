# Proposal

## Why

A tool's store syncs while an account's `host.toml` names its drive and
lists the store among the drive's stores, and the ledger's copy syncs
while `host.toml` names its account
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`).
weir reads it otherwise in two places. A drive whose table gives no
`stores` holds every store, as
`a-drive-that-gives-no-stores-holds-every-store@eefb06e8a205` said, and
the person rejected that claim: a store syncs only where `host.toml`
lists it, and an old attach's file gets its stores at its next attach.
And the ledger's copy, `ledger_<account>`, takes its backend as a store
of a drive whose id is the account's, which no `host.toml` names, so it
never syncs. Each tool keeps no code for a file of an older form
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@9e84887c6f29`),
so the mend keeps no reading of a file that gives no stores as one that
holds every store.

## What Changes

- A drive of `host.toml` holds each store that its `stores` lists, and
  none where its table gives no `stores`. A drive's stores are a list in
  `weir-attach`, never absent, and weir writes `stores` for each drive,
  `stores = []` where it holds none.
- The ledger's copy, the store `ledger` with its account's id in place
  of a drive's, `ledger_<account>`, has the cloud's object as its
  backend where the `host.toml` that its tool gives names that account,
  whatever the file's drives list. A `host.toml` of another account
  gives it no backend. A drive's `stores` never makes the store `ledger`
  sync.
- `weir-attach` gives the one answer of whether a store syncs through a
  `host.toml`, and `weir-resident`'s backend and the list of the host's
  drives both ask it.
- `weir-resident` gives the ledger's name and an opening of the ledger's
  copy for an account. A new copy of the ledger is made in the tool's
  state folder, as each store with the cloud as its backend is.
- The proof against the cloud's local stage lists the test store among
  each drive's stores before it writes each host's `host.toml`, since
  the cloud's attach names no test store.
- No code, doc or test of weir names
  `a-drive-that-gives-no-stores-holds-every-store`.
- **BREAKING** for a caller that builds or reads `weir_attach::Drive` or
  `weir_attach::DriveAccount`: `stores` is a `Vec<String>`, no longer an
  `Option`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-attachment`: a drive holds the stores that its table lists, and
  none where it gives no `stores`; weir writes `stores` for each drive.
- `host-drives`: an account's drive carries its stores, none where its
  table gives none, and answers which of its stores sync.
- `store-sync`: a store's backend follows the drive's stores, and the
  ledger's copy follows the account that `host.toml` names; the scenarios
  that open a store with the cloud as its backend list the store.
- `tool-stores`: the scenarios that make or open a store with the cloud
  as its backend list the store among the drive's stores, and a new copy
  of the ledger is made in the state folder.

## Impact

- `crates/weir-attach`: `attachment.rs` (`Drive`, the read, the write
  and the one answer of which store syncs), `drives.rs` (`DriveAccount`,
  `KeptDrive::syncs`), `calls.rs` (the attach's drives) and their tests.
- `crates/weir-resident`: `sync.rs` (`backend_of`), `store.rs` (the
  ledger's name and its opening), `lib.rs`'s doc, the tests' attachment,
  and `tests/cloud.rs`.
- Each tool that writes a `host.toml` in its tests, or reads a drive's
  stores, gives a list once it takes this revision of weir.
