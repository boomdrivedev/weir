# Design

## Context

See proposal.md, "Why". The store's design is the archived change
`2026-12-01-weir-opens-a-tools-store-and-syncs-it-while-attached`, and
the skeleton's is
`2026-12-02-the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit`.
One task on the tool's tracker owns the store's end. It drains the
session, stops LiveStore's leader, waits at most 5 seconds on tokio's
clock for LiveStore to let the store's databases go, and then drops
`leader.lock`. LiveStore's leader holds `eventlog.db.lock` in the
store's folder for as long as its databases are open, taken with
`flock`.

`boom query --path weir:crates/weir-resident/src/store.rs` names no
claim of the file's own. The change relies on these:

- `each-tool-keeps-its-own-store-for-each-drive` and
  `a-tool-opens-its-store-for-a-drive-through-weir-resident`: one
  process leads a store, and each tool opens its store through the
  skeleton, so the skeleton's end is the one place to fix.
- `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`:
  the end and each of its looks are tasks of the tool's tracker, so the
  resident's stop waits for them.
- `a-residents-core-stays-synchronous-behind-a-tokio-edge`: concurrency
  lives in the edge's tasks, the blocking pool and the workers, so the
  wait starts no thread of its own.
- `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`:
  the end's bound is on tokio's clock. A look's pause is on the system's
  clock, which this design departs from, below.
- `weir-residents-kit-makes-a-unit-test-the-easy-test`,
  `a-gate-test-asserts-no-real-time-bound` and
  `a-leaked-child-fails-its-test`: the tests run in the kit on its paused
  clock, assert no bound of real time, and leave no child.
- `weirs-code-names-no-tool-of-the-family-and-no-source` and
  `weirs-test-code-names-no-tool-either`: no doc or test names a tool.

## Goals / Non-Goals

**Goals:**

- A store opens again at once after its end, though a child that the
  process forked holds a copy of its locks.
- The end returns within its bound, and says where LiveStore's lock is
  still held at it.

**Non-Goals:**

- A child that the skeleton starts with no copy of the store's locks.
  Each child of the process holds a copy between its fork and its
  program's start, and a tool's own forks are not the skeleton's.
- Any check of a pattern.

## Decisions

### The end waits for LiveStore's lock, then unlocks its own

After its wait for the store's databases, the end looks at
`eventlog.db.lock` until no one holds it. A look opens the file, takes
the lock with no wait, and unlocks it at once, for each copy of its own
descriptor, so a child forked during the look keeps no hold. While the
end waits, `leader.lock` keeps a second leader out. Then the end unlocks
`leader.lock` and closes it. An unlock lets the lock go for every copy
of the descriptor, so a child forked while the end waited keeps no hold
on it.

Other options:
- Close `leader.lock` only, as before. A forked child's copy keeps it
  held until the child starts its program.
- Take LiveStore's lock with a wait, as `lock` does. A wait in `flock`
  cannot stop at a bound, so a child that never starts its program
  would hold the end, and the resident's stop, for good.

### Each look runs on the blocking pool

The end looks at LiveStore's lock on the blocking pool, one task of the
tool's tracker for each look, and not on the end's own task or on a
thread of its own (`a-stores-end-looks-at-livestores-lock-on-the-blocking-pool`,
proposed with this change). Where the lock is held, a look pauses 10 milliseconds
on the system's clock before it returns, so the next look comes no
sooner.

The lock is held by another process, a forked child, for a moment of
the system's time. A task on the blocking pool keeps a paused clock
still, as the kit keeps its clock still while a real child runs. So, in
a test, the clock does not run on to the end's bound while a child holds
the lock. A wait on the end's own task, between looks on tokio's clock,
lets a paused clock run on as soon as the runtime idles, so the end
reaches its bound in no real time while a child of another test holds a
copy of the lock for a moment. The bound stays on tokio's clock, so in
production
the end returns at 5 seconds, and a test reaches it by moving the clock.

`the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`
says that every timer of the edge is tokio's. The look's pause is the
one departure: it paces a look at what another process holds, and
bounds nothing. A pause on tokio's clock cannot do it, as a paused clock
then runs on, and a pause on a clock held still never ends.

Each look returns within its pause, so no look holds a thread of the
pool for long, and none runs on for long past the end's bound. As tasks
of the tracker, the resident's stop waits for them.

Other options:
- A wait on the end's own task, with each look's pause on tokio's
  clock. A paused clock runs on to the bound in no real time while a
  real child holds the lock.
- A thread of the wait's own, which keeps a paused clock running. It is
  a fourth place of concurrency, and a test cannot hold the end at the
  lock while the clock moves.

### One bound for the databases and the lock, and the shut says so

The end's wait for the store's databases and its wait for LiveStore's
lock run under one bound, `RELEASED_WITHIN`, 5 seconds on tokio's clock.
A clone of the store that the tool keeps holds both, so one bound covers
both. Where the bound passes, the end lets `leader.lock` go all the same,
as it did after its wait for the databases, and returns.

`OpenStore::shut` gives the end's result. `EndError::Held` names the
store's folder and the bound, and its words name both locks. The end
keeps its result in its `watch`, so each shut gives it, whether the
tool's shut or its stop token began the end. The skeleton writes no line
of its own. The tool says the words with its own.

Other options:
- A line on standard error from the end. The skeleton writes no line,
  and the tool could not tell a test of the end from one of its own.
- No result, as before. A tool would not know why its next opening is
  refused.

### The tests hold forked children on the blocking pool

A test forks a child that runs `true`, held between its fork and the
start of its program, through std's `pre_exec`: it closes its copy of
its release pipe's write end, writes one byte, and reads one byte, each
safe there. The child's wait runs on the kit's blocking pool, so the
paused clock stands still while it holds its copies, and the test moves
the clock with `tokio::time::advance`. A child that its test did not let
go goes on all the same when the test drops it, and one test at a time
holds children, so no two tests' children wait on each other's pipes.

## Risks / Trade-offs

- [A child that never starts its program holds LiveStore's lock past
  the bound.] → The end returns at the bound and says so, and the
  store's next opening is refused by LiveStore, naming the lock.
- [Each look on a held lock holds a thread of the blocking pool for
  10 milliseconds.] → A forked child holds a copy for a moment, so a
  wait runs few looks, and the bound stops it at 500.
- [A tool that kept `shut` as returning nothing now reads a result.] →
  No tool takes the skeleton yet. A tool's move onto it takes the
  result.
