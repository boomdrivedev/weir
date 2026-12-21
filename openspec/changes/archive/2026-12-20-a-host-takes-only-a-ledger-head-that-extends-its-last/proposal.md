# Proposal

## Why

A host takes a new head of its account's ledger only where its copy's
events produce that head and the last head it took, and it refuses and
reports a head that they do not produce
(`a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took@1c316b47995e`).
The head comes from the snapshot ask of `calls/sync/v1`, which cuts the
ledger at the ask, and the host checks it in three steps
(`a-hosts-snapshot-ask-cuts-its-account-ledger@8a56cea46103`, item 8).
weir syncs the copy and takes its heads for every tool
(`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool@5adddd8af51f`),
and weir asks for no head and checks none yet. The tree that proves a
store's log is built twice already, in timber-verify and in Boom's
judge, and it is built once, in the context responsible for it
(`a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`).

## What Changes

- A new crate, `weir-tree`, holds the one tree of a store's log: the
  RFC 9162 tree with the leaf of
  `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments@de1d4c36d8d4`,
  each store's chain of events with its root at each size, and each
  signed head read as a C2SP checkpoint, checked against a head key,
  tied by a consistency proof, and each event tied by an inclusion
  proof. Its code and tests are timber-verify's tree and checkpoint code
  at timber's main, moved as they are, on `tlog_tiles` and
  `signed_note`, with Boom's test of the claim's example leaf. The
  domain of each head's origin comes from the caller, since weir's code
  names no tool of the family. The crate builds for
  wasm32-unknown-unknown, where timber's page and Boom's judge run the
  tree.
- weir-attach reads the cloud's head key at
  `<origin>/.well-known/<the caller's word>/tree-head-key`, over the
  connection that the host syncs by, and asks a store's snapshot,
  `GET /sync/snapshot?storeId=<id>`, on the store's sync token. It holds
  each answer to `calls/sync/v1`'s `SnapshotAnswer`, whose Rust weir's
  generator writes from the pinned set.
- weir-resident takes the ledger copy's head: it asks the snapshot,
  makes each head's verifier from the key served, checks the head's
  signature and origin, waits for its copy to hold the head's events,
  and holds the roots of its copy's synced events at the new head's size
  and at the last head's to both heads. It takes a head that extends the
  last, keeps the last for an older head that the copy produces, and
  refuses and reports a head that the copy does not produce. No head is
  taken unchecked, and no switch skips the check.
- The last head taken lies in the copy's folder, and survives the
  store's shut and the host's restart. The store's sync health names a
  refused head with both heads.
- Not in this change: timber's and Boom's take of `weir-tree`, each a
  unit of its own in its repository; the cloud's address of its key,
  `the-cloud-serves-its-tree-head-key`, which the tests' fake cloud
  stands in for; and any tool's call of the take, such as timber's count
  of a yes for good.

## Capabilities

### New Capabilities

- `store-tree`: the one tree of a store's log: its leaf, its root at
  each size, a store's chain of events, each signed head read and
  checked under a head key, and each consistency and inclusion proof.
- `ledger-heads`: a host's take of its account ledger's head from the
  snapshot ask, checked against the copy's events and the last head
  taken, which it keeps.
- `sync-calls`: a host's calls at the cloud's sync door and its head
  key: the snapshot ask on a store's sync token, the read of the cloud's
  tree-head key, and the bodies of `calls/sync` that weir's generator
  writes.

### Modified Capabilities

- `store-sync-health`: an open ledger copy's health names the head that
  its last take refused, with the last head taken, until a later take
  takes a head.

## Impact

- `crates/weir-tree`: new, with its moon project, its tasks
  `format`, `lint`, `typecheck`, `test` and `build-wasm`, and its names
  test.
- `crates/weir-attach`: the generated `src/sync_bodies/`, the snapshot
  ask, the key read, the words of the cloud's heads, and their tests;
  it takes `weir-tree`.
- `crates/weir-resident`: the take of a ledger head, the kept head, the
  health's head refusal, the tests' fake cloud answering the snapshot
  ask and the key's address; it takes `weir-tree`.
- `Cargo.toml` and `Cargo.lock`: the member `weir-tree`, and
  `tlog_tiles`, `signed_note` and `serde_json_canonicalizer` at the
  versions that timber pins. Each license is on `deny.toml`'s list.
- `.moon/workspace.yml`, `CLAUDE.md` and the workspace's crate list:
  the project `tree` and its build for wasm32-unknown-unknown.
- timber, Boom and the cloud are not changed.
