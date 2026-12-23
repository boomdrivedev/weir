# Proposal

## Why

News of a channel's move runs a source at once, and the source must know which event of the news to ask its tool about, or it can read a copy that does not hold the move yet (`a-channels-move-runs-each-source-that-reads-it-within-a-minute@10aa99154bad`). A source can also find a version and rightly leave it, as where the change began in the repository itself (`each-version-carries-the-path-of-what-caused-it@3d96c91633ca`). Today a run can say so only as a failure, and a host runs a source with failures again.

## What Changes

- The call that starts a run can carry the number of the event of the news that it runs for. The environment variable `CAPTURE_NEWS` holds it, for an adapter whose declaration names `news`. The command line stays the same, so an adapter that does not read the variable runs as today.
- An adapter's completion can list, in `not_taken`, each version that the run found and did not take, with the repository and the reason. A completion without the list reads and writes as today.
- A version not taken is no failure. It leaves `failed`, the cursor and whether the run was complete as they are.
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
- A host passes the number and shows the list once it moves its pin of weir. It prints `weir-report/2` from then on. An adapter reads the variable and gives the list once its own change does so.
- No dependency changes.
