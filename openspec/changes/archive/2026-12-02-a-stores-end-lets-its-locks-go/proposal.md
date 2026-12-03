# Proposal

## Why

A store opened again right after its end can find one of its locks
still held. The skeleton's end does not wait for LiveStore's lock on the
event log, `eventlog.db.lock`. LiveStore's leader closes it only when
the last of its databases goes. And a child that the process forks
holds a copy of each descriptor of the process until it starts its
program. A lock taken with `flock` stays held while any copy of its
descriptor is open. The end closes `leader.lock` without an unlock, so
a child forked in that moment keeps it held too. A resident forks
children all the time, and so does a test binary. So a reopen right
after an end can be refused, by LiveStore or by the skeleton, though
the store has ended. Each tool opens its store through the skeleton
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`), so the
fix belongs in the skeleton.

## What Changes

- The store's end waits until LiveStore's lock on the event log is
  free, then unlocks `leader.lock`, which lets it go for each copy of
  its descriptor, and only then closes it. While the end waits,
  `leader.lock` keeps a second leader out.
- The wait has a bound: 5 seconds, the bound of the end's wait for the
  store's databases, on tokio's clock, shared by both. Where LiveStore's
  lock is still held at the bound, the end lets `leader.lock` go all the
  same and returns, so a resident's stop never hangs on it.
- `OpenStore::shut` gives the end's result: `EndError::Held`, naming the
  store's folder and the bound, where LiveStore's lock was still held.
- `EVENT_LOG_LOCK` names LiveStore's lock in a store's folder.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tool-stores`: a store's end returns once its folder's locks are free,
  within a bound, and says so where LiveStore's lock is still held.

## Impact

- `crates/weir-resident/src/store.rs`: the store's end, `OpenStore::shut`,
  `EndError` and `EVENT_LOG_LOCK`.
- The tests in `crates/weir-resident/src/tests/end.rs`, through the kit.
  Each other test that shuts a store now checks the end's result.
- `crates/weir-resident/Cargo.toml`: libc in the tests, to hold a forked
  child between its fork and the start of its program.
- A tool that calls `OpenStore::shut` reads its result.
