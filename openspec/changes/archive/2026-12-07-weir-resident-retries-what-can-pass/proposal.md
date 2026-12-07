# Proposal

## Why

The design review of the store pattern, of 2026-12-07 in
boomdrive-cloud's `design/research/2026-12-07-flume-store-pattern-review.html`,
finds in its finding 3 that a machine's sync can stop for good, with
nothing on the machine to show it. Three of its ways are in
`weir-resident`:

- The sync remembers every failure of its token's ask that
  `CallError::is_tried_again` does not pass, and asks for no token
  again until the store opens again. One 500 from the Worker, an error
  page from its edge, a key that cannot be read for a moment or a
  `host.toml` caught half written each stops the store's sync until the
  tool restarts.
- The store's leader runs with `OnSyncError::Ignore`. LiveStore then
  marks a pull that fails with an unknown error as done, and never
  pulls again; later pushes are told the server is ahead and wait for
  that pull for ever.
- Under the same option, a leader that stops on a fault of its own,
  such as a full disk, records no cause. Each commit then waits 30
  seconds and fails with no cause.

## What Changes

- The sync keeps a failure of its token's ask only where the cloud
  refused it with one of the Worker's typed refusals, at a status under
  500. It keeps that refusal for an hour, and then asks again. Every
  other failure leaves LiveStore's backoff to ask again at the next
  connection.
- A pull that fails is tried again on LiveStore's backoff, as a push
  is. weir wraps LiveStore's backend so that a pull's unknown error,
  and a panic in a pull, fail as a pull that did not reach the object.
- The leader of a store synced with the cloud runs with
  `OnSyncError::Shutdown`, as a store with no backend already does, so
  that it records its cause where it stops. The wrapped backend gives a
  panic in a push as a failed push, so that a push is tried again as
  before.
- The workspace takes `futures`, at the version LiveStore takes, for
  the wrapped backend's streams.

Finding 3's other points, a store's sync health shown on the machine
among them, are not part of this change. No other behaviour of weir
changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-sync`: the cloud's refusal of a store's token is kept for an
  hour, and no other failure of the ask is kept; a failed pull is tried
  again.
- `tool-stores`: a stopped leader's cause is in the error of each commit
  that waits on it and of each later commit, whether or not the store
  syncs.

## Impact

- `Cargo.toml` and `Cargo.lock`: `futures` joins the workspace's
  dependencies, at the version already in the lock.
- `crates/weir-resident`: `Cargo.toml`, `src/sync.rs`, `src/tasks.rs`
  (`Panicked::of` is visible in the crate), and the tests
  `src/tests/sync.rs` and `src/tests/commit.rs`.
- `crates/weir-attach`: the docs of `CallError` and
  `CallError::is_tried_again` in `src/error.rs`, which no longer say
  that a tool calls again only where `is_tried_again` passes.
- A tool that takes weir-resident gets the change by taking weir's next
  revision; its calls do not change.
