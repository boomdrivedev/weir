# Proposal

## Why

News of a channel's move runs a source at once, and the source must know which event of the news to ask its tool about, or it can read a copy that does not hold the move yet (`a-channels-move-runs-each-source-that-reads-it-within-a-minute@10aa99154bad`). A source can also find an item and rightly leave it, as a new version whose change began in the repository itself (`each-version-carries-the-path-of-what-caused-it@3d96c91633ca`). Today a run can say so only as a failure, and a host runs a source with failures again.

## What Changes

- The call that starts a run can carry the number of the event of the news that it runs for. The environment variable `CAPTURE_NEWS` holds it, for an adapter whose declaration names `news`. The command line stays the same, so an adapter that does not read the variable runs as today.
- An adapter's completion can list, in `not_taken`, each item that the run found and did not take: its key and the reason, with the repository and the version where the item has them. A completion without the list reads and writes as today, and an older host reads past the list.
- An item not taken is no failure. It leaves `failed`, the cursor and whether the run was complete as they are.
- A run's report holds what the completion lists there. **BREAKING**: the report becomes `weir-report/2`, and a report of `weir-report/1` is refused.
- The adapter checks name an entry of the list that lacks a part. `weir conform` compares the list a host reports, and the pack gains a host case of it.
- **BREAKING** for Rust callers: the function that forms a run's call takes the number of the news, and the types of a completion, a report and a pack's expected run gain the list.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `adapter-contract`: a run can be handed the number of its news; a completion can list what the run did not take.
- `capture-take`: a run's report holds what the run did not take, apart from its failures, as `weir-report/2`.
- `adapter-checks`: an entry of the list that lacks a part, or holds an empty one, is a breach.
- `host-conformance`: a run step says what the host must report as not taken, the report is read as `weir-report/2`, and the pack holds a case of it.
- `weir-command`: the built-in adapters print the same lines whatever news they are handed.

## Impact

- `crates/weir-capture`: `declaration.rs`, `line.rs`, `take.rs`, their tests and the crate's docs.
- `crates/weir-pack`: `adapter.rs`, `host.rs`, `compare.rs` and their tests. `pack/host/` gains one case.
- `crates/weir-adapters` and `crates/weir`: each place that builds a completion or starts a run, the example host, and the tests that print a report.
- millpond passes the number and later shows the list, and headwater reads the number and later fills the list. Each takes this weir by its version, and prints or reads `weir-report/2` from then on. The build needs nothing of either.
- millpond v0.4.0, its last published version, pins weir `d9d6029e`, v0.2.2. It reads past the list: the run is as complete, and is run again as seldom, as without it. It shows nothing of what was not taken.
- No store gains an event.
- No dependency changes.
