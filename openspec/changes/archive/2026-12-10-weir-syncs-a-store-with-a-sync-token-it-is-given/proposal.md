# Proposal

## Why

A store syncs with its object in the cloud only while a host's
`host.toml` names its drive, with sync tokens that the host's key asks
for (`a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`).
A CI job is no host: it has no `host.toml` and no host key, so a tool's
store in a CI job never syncs, and the job reads an empty store.
`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@2972bac5a375`
decides that such a job trades its forge identity token for a
short-lived sync token, that the tool's store syncs with that token in
place of `host.toml`, and that the job trades again when the token is
due. weir opens and syncs every tool's store
(`a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`),
so weir gives that way to sync.

## What Changes

- A tool can open a store with a sync it gives in place of the path of
  a `host.toml`: the cloud's origin, the principal as which the cloud
  takes its tokens, and a source of sync tokens of its own.
- A store of a drive other than `local` so opened syncs with its object
  at that origin, as that principal. weir reads no `host.toml` and no
  key for it. A store of the drive `local` never syncs, and weir asks
  the tool's source for no token.
- Before each connection, weir gives the upgrade the token it holds
  where that token is for the store and not due. Otherwise it asks the
  tool's source for a new one, giving the token it holds.
- weir refuses a token that the source gives for another store, and
  that connection fails with words that name both stores.
- A failure of the source is a failure of the token's ask, as for a
  host's ask: the cloud's typed refusal stops the asks for an hour, and
  every other failure fails its own connection alone.
- The maker check of a commit takes the principal that the tool gives,
  as it takes a host's id for a store that `host.toml` attaches.
- weir refuses an opening that gives both the path of a `host.toml`
  and a sync of its own.
- **BREAKING** for a tool that builds an `Opening` as a struct literal,
  or that matches every variant of `Backend` or `OpenError`: `Opening`
  gains a field, `Backend` gains the variant of a given sync, and
  `OpenError` gains the variant of an opening that gives both.

Not in this change: the cloud's trade of a forge identity token for a
sync token, which boomdrive-cloud makes; the call that asks for it,
which the tool makes; and the tool's own choice of when it gives tokens.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-sync`: a store's backend comes from `host.toml` or from the
  sync that its tool gives. A store given a sync syncs at its origin as
  its principal, weir asks the tool for a token only when the one it
  holds is due, a token of another store fails its connection, an
  opening that gives both is refused, and the cloud's refusal of the
  tool's ask is kept for an hour as the refusal of a host's ask is.
- `commit-checks`: a store's principal is the host that `host.toml`
  attaches, or the principal that its tool gives with its sync.

## Impact

- `crates/weir-resident/src/sync.rs`: the given sync and its type,
  the backend of a given sync, the ask of the tool's source only when
  the held token is due, the refusal of a token of another store, and
  the docs of the `Tokens` seam and the module.
- `crates/weir-resident/src/store.rs`: the field of the opening, the
  refusal of an opening that gives both, and the principal of a store
  given a sync.
- `crates/weir-resident/src/lib.rs`: the crate's docs, which name how
  a store syncs.
- `crates/weir-resident/src/tests/backend.rs` and
  `crates/weir-resident/src/tests/sync.rs`: the tests of the new
  scenarios, against the fake sync server that the tests already serve
  on 127.0.0.1.
- No new dependency. `weir-attach` does not change: weir-resident takes
  its `SyncToken`, its `Origin` and its `CallError` as they are.
