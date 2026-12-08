# Proposal

## Why

`livestores_lock_still_held_at_the_bound`, in
`crates/weir-resident/src/tests/end.rs`, failed on deneb in the verify
of a change that touches none of `weir-resident`: the store's last
opening, right after its test's child started its program and ended,
found LiveStore's lock `eventlog.db.lock` still held, and LiveStore
refused with "data folder in use". On main, the whole suite failed so
3 times in 21 runs on deneb; `tests::end` alone never failed in 150.

No other holder stood. macOS can keep a lock taken with `flock` held
after a forked child that held a copy of its descriptor starts its
program, even once that child has ended and its parent has closed its
own copy. It keeps it for up to about a second, under heavy file syncs
in the process, as the suite's other stores make. A child that ends
without starting a program leaves the lock free at once.

A store's end already waits for LiveStore's lock
(`a-stores-end-looks-at-livestores-lock-on-the-blocking-pool`). A
store's opening does not: it refuses at once. So a store does not open
again within that second after any child that the resident, the kit or
the tool forks starts its program, wherever the store's end let
`leader.lock` go at its bound. The fault is in the opening, under load
(`code-behaves-correctly-under-load`).

## What Changes

- A store's opening, once it holds `leader.lock`, looks at LiveStore's
  lock as the end does: on the blocking pool, each look within 10
  milliseconds, until the lock is free, within 5 seconds on tokio's
  clock (`a-stores-open-looks-at-livestores-lock-as-its-end-does`).
- At that bound, the opening unlocks `leader.lock` and closes it, and
  fails with a new `OpenError::LiveStoreHeld`, which names LiveStore's
  lock, how long the opening waited and the store's folder.
- The test of the end's bound keeps its child starting its program,
  and opens the store again right after it. Two new tests hold a child
  that starts its program: one opens the store while the child holds
  LiveStore's lock, one reaches the opening's bound.
- A test's held child closes its copy of each socket and pipe but its
  own right after its fork, so that it keeps no other test's connection
  open while it is held. It still holds each file, the store's locks
  among them.

No other behaviour of weir changes. A second leader is still refused at
once, by `leader.lock`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tool-stores`: a store's opening waits for LiveStore's lock, at most 5
  seconds, and refuses at that bound naming the lock and the wait; the
  scenario of the end's bound opens the store again once the child has
  started its program.

## Impact

- `crates/weir-resident/src/store.rs`: `open_with`, `OpenError`, and
  the docs of the module, `RELEASED_WITHIN`, `LOOKS_EVERY` and `free`.
- `crates/weir-resident/src/tests/end.rs`: the test of the end's bound,
  and two new tests.
- A tool that takes weir-resident gets the change by taking weir's next
  revision. A tool that matches every `OpenError` variant has one more.
