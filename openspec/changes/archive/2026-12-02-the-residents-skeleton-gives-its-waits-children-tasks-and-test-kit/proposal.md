# Proposal

## Why

weir-resident holds only the way that a tool opens its store. sluice,
flume and boomdrive each write their own waits, child processes, tasks and
test setup, and the bad code is in those parts. flume host re-reads a
place with no pause, because its own read wakes the watch that it waits
on. Its started ack reads a record every 100 ms with a thread sleep in
the core. flume's tests left herdr servers, agents, rex servers and sluice
daemons running for 15 hours to 5 days, and one test hung for 5 hours.
sluice has 493 to 653 tests that start a process, flume 152 to 280 and
boomdrive 145 to 287, because no shared fakes, clock or child call made a
unit test the easy test.

The person accepted `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`,
which binds boomdrive, flume and sluice's host process. This change puts
each pattern into code that a tool calls, written once in weir-resident.

## The person's words

On 2026-12-02 the person said: "I want the fucking code written
correctly". The person also said that they do not want code that checks
whether patterns were followed. Then the person answered a card: "Yes:
design it in weir, then move each tool onto it".

So this change adds no lint list, no crate ban, no count and no check of
a pattern. It adds the code that a tool calls.

## What Changes

- **The wait.** A tool awaits a fact about one thing in its store, such
  as a place or a branch. The wait follows the thing's rows through
  LiveStore's subscription and tokio's `watch`. Only a commit that
  changes those rows wakes it, and the minute's backstop wakes it once a
  minute. A read of the store never wakes a wait.
- **The children.** A tool starts each process through one call, on the
  resident's edge or in a process with no runtime. Each child runs in a
  process group of its own through process-wrap. The group ends when its
  owner drops it, ends it or stops. The child records itself in the
  tool's state folder between its fork and its exec. The resident ends
  the groups that are left over when it starts. A tokio `Semaphore` holds
  the tool's limit.
- **The tasks.** A resident's tasks run on one tokio-util `TaskTracker`
  under one tree of `CancellationToken`. A core call runs on the bounded
  blocking pool. `main` builds the one runtime through weir-resident, and
  the cores read the time from tokio's clock.
- **The test kit.** A feature `kit` of weir-resident gives a unit test a
  current-thread runtime on a paused clock, a scratch state folder, a
  store for the test, a fake of each seam of the skeleton with a real
  tool, the wait and the same child call. Nothing that a test starts
  outlives its kit. No test waits forever: each real child and the test
  itself carry a limit on the system's clock, which ends what the test
  started and fails the test.
- weir-resident takes process-wrap, nix and sysinfo, and tokio's
  `process`, `signal` and `rt-multi-thread` features. The feature `kit`
  takes tokio's `test-util` and tempfile.

Each tool then moves onto the skeleton in one change of its own, in this
order: sluice, then flume after its change
`each-place-is-a-state-machine-built-from-its-events` lands. The design
names the files and lines that each move deletes. boomdrive needs no
move. Its crates are the runner's, and the accepted decision
`a-host-has-no-runner` takes the runner away.

## Capabilities

### New Capabilities

- `resident-waits`: a tool's wait on a fact about one thing in its store,
  what wakes it and what never does.
- `resident-children`: the one call that starts a tool's process, its
  process group, its record, its end, the tool's limit and the sweep of
  leftover groups at a resident's start.
- `resident-tasks`: a resident's tracker and stop, its core calls on the
  blocking pool, the runtime that `main` builds and the clock of the
  edge.
- `resident-test-kit`: what a unit test of a tool takes from the
  skeleton, and how the kit ends what a test started.

### Modified Capabilities

None. The store's opening in `tool-stores` stays as it is.

## Impact

- Code: `crates/weir-resident` gains the modules `wait`, `children`,
  `tasks` and `kit`, and its moon tasks check the feature `kit`.
  `crates/weir-bounded` gains `output_given`, a run with its caller's
  input, its limit where it has one, its own grace and a word of its
  leader's pid, and gives `taken` and `KILLED_FOR` to the skeleton, so
  that both forms of the child call end a group and read its output as
  weir-bounded does.
- Dependencies: process-wrap, nix and sysinfo join the workspace. tokio
  gains `process`, `signal`, `rt-multi-thread` and, for the kit,
  `test-util`.
- Tools: sluice and flume each delete their own copies in a change of
  their own, which the design lays out. boomdrive needs no move.
- Boom: a new version of
  `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`
  that says what the skeleton holds, and a decision for each part that
  the accepted claims do not decide.
