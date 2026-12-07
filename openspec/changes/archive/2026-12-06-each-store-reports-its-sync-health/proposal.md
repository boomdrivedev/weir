# Proposal

## Why

A store's sync with the cloud can stop or fall behind, and nothing on
the host shows it. LiveStore's client tries again on its own, and
weir-resident lets no tool read whether the store is connected, how
many events wait to go, what failed last, or that the cloud refused the
store's token. So a tool such as flume shows the person nothing.
boomdrive-cloud's review of flume's store
(`design/research/2026-12-07-flume-store-pattern-review.html`, finding
3) asks weir-resident to report each store's sync health, so that every
tool that takes weir-resident gets the report by taking it. And
`a-copy-takes-back-an-event-the-cloud-refuses-and-shows-it@96e078f794e3`
shows a copy's sync state on a host in the tool's status.

## What Changes

- An open store answers its sync health when its tool asks: whether it
  is connected to the cloud, how many of its events wait to go, its
  sync's last error with when it happened, and the refusal that stopped
  its token asks, if the cloud refused its token.
- A store with no backend answers that it has no backend.
- weir-resident watches LiveStore's backend for the store's sync. It
  keeps the last failure of a connection, a push or a pull, and of a
  token ask. The answer of a server that is ahead is not a failure,
  since LiveStore's sync pulls and pushes again after it.
- No part of a token, a statement or a key is in the health.
- After its shut, a store answers that it is not connected. The rest of
  its health stays as it was at its shut.

Not in this change: a refused event, which a later change of weir
reports once LiveStore's client carries a refusal of its own kind. The
other repairs of finding 3: how long a token refusal holds, a pull that
fails, and a leader that stops. Also flume's own status, which reads
the health.

## Capabilities

### New Capabilities

- `store-sync-health`: what an open store answers of its sync: whether
  it is connected to the cloud, the count of its events that wait to
  go, its last error and when it happened, and its token refusal.

### Modified Capabilities

None.

## Impact

- `crates/weir-resident`: a new `src/health.rs`, `src/sync.rs` (the
  watch over LiveStore's backend, and the token refusal moved into the
  health), `src/store.rs` (`OpenStore::health`), `src/lib.rs`'s docs,
  and a new unit test file `src/tests/health.rs`.
- `crates/weir-resident/Cargo.toml`: `livestore-sync`'s feature
  `testing`, for the tests alone, which gives LiveStore's own mock sync
  backend; and, for the watch, `livestore-core` at weir's revision of
  LiveStore, which names the event a backend pushes, and `futures-core`,
  the trait of the stream a backend pulls. The workspace's `Cargo.toml`
  names both.
- A tool reads the health through `OpenStore::health`. Until a tool
  calls it, the tool's code stays the same.
