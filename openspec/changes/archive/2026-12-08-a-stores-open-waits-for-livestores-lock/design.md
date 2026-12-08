# Design

## Context

See proposal.md for why. A store's folder holds two locks: weir's
`leader.lock`, which the opening takes with no wait and holds until the
end, and LiveStore's `eventlog.db.lock`, which LiveStore's leader takes
with no wait when it boots and closes, with no unlock, when it stops.
Both are `flock` locks, held while any copy of their descriptor is open.

The end waits until LiveStore's lock is free, then unlocks
`leader.lock` and closes it. At its bound of 5 seconds it lets
`leader.lock` go all the same, and the shut fails with
`EndError::Held`. After that, the next opening takes `leader.lock`, and
LiveStore refuses at once where a child's copy, or macOS after a
child's program starts, still holds LiveStore's lock.

The claims this design rests on:

- `a-stores-open-looks-at-livestores-lock-as-its-end-does@4b3f15bc80fc`
  (proposed): the decision this change builds.
- `code-behaves-correctly-under-load@03a49c47a188` (proposed): the
  fault is fixed in the opening, and the test that met it keeps its
  child starting its program.
- `a-stores-end-looks-at-livestores-lock-on-the-blocking-pool@badd344eb5bf`,
  with its proposed version `8517b201d03b`: the end's looks, which the
  opening shares.
- `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock@aed40c61e3b7`:
  the bound is on tokio's clock; the look's pause on the system's clock
  is the exception the end's decision already names.
- `a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd`
  and `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate@c8571790c0d3`:
  each look is a task of the tool's tracker on the blocking pool, and
  the wait starts no thread of its own.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`
  and `each-tool-keeps-its-own-store-for-each-drive@3a1d0bfaab23`: one
  leader per store, kept by `leader.lock`.
- `weir-residents-kit-makes-a-unit-test-the-easy-test@370ebe06a494` and
  `a-gate-test-asserts-no-real-time-bound@c64dd66adb0a`: the tests run
  through the kit, on its paused clock, and move it.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`.

## Goals / Non-Goals

**Goals:**

- A store opens again once the last holder of LiveStore's lock lets it
  go, under load, whether a child of the process or macOS after the
  child's program holds it.
- An opening that meets the lock held past the bound refuses, naming
  the lock and the wait, and leaves `leader.lock` free.

**Non-Goals:**

- A change to LiveStore's client, which takes its lock with no wait.
- Keeping a child from holding a copy of the store's locks. A child
  holds a copy of every descriptor between its fork and its program,
  whatever code forks it.

## Decisions

### 1. The opening looks after it holds `leader.lock`

`open_with` takes `leader.lock` with no wait, as before, so a second
leader is still refused at once. Then it looks at LiveStore's lock with
the end's own `free`, under the end's own `RELEASED_WITHIN`, before it
reads the client id and boots LiveStore. While it looks, `leader.lock`
keeps every other opening out, so no other leader takes LiveStore's lock
between the last look and LiveStore's boot. A look that finds the lock
free takes it with no wait and unlocks it, which lets it go for each
copy. Where the lock file does not exist yet, the first look returns at
once.

Each look is one task of the tool's tracker on the blocking pool, and
pauses 10 milliseconds on the system's clock where the lock is held, as
the end's looks do. A look on the pool keeps a paused clock still, so a
test's clock does not run on to the bound while a real child holds the
lock, and a test reaches the bound when it moves the clock.

The path not taken: the caller opens again after a refusal, which the
decision's option 2 sets aside, as each caller would carry its own wait;
and a retry of LiveStore's boot on its error, which reads LiveStore's
words and opens and closes its databases on each try.

### 2. The opening's refusal lets `leader.lock` go for each copy

At the bound, the opening unlocks `leader.lock` before it closes it,
as the end does, so that no child forked while it waited keeps the store
from its next opening. It fails with `OpenError::LiveStoreHeld`, which
holds the store's folder and the wait, and says: "LiveStore's lock
eventlog.db.lock in the store at `<folder>` was still held after 5
seconds, so the store did not open". `OpenError::Held` keeps its
meaning: another leader holds `leader.lock`.

### 3. The tests keep the child that starts its program

`livestores_lock_still_held_at_the_bound` lets its child start its
program, and opens the store again right after the child has ended.
`a_store_opened_while_a_child_holds_livestores_lock` starts the opening
while the child holds LiveStore's lock, moves the paused clock a second,
and finds the opening still waiting; once the child has started its
program, the opening gives the store with its note. Before this change,
the opening refuses at once, every run.
`livestores_lock_still_held_at_the_opens_bound` moves the clock past
the bound and finds the refusal, with `leader.lock` free. No test
sleeps or opens again on a refusal.

`each_lock_is_free_once_the_child_holding_it_has_ended` stays: it pins
that a child which ends with no program leaves each of 32 locks free
while the process syncs files.

### 4. A held child closes each socket and pipe but its own

A test's held child stands for a child that the process forks, which
holds a copy of every descriptor for a moment. The tests hold theirs for
longer, and the two new tests hold one for longer still. While a child
holds a copy of another test's socket, that test's connection does not
close when the test closes it: beside the new tests,
`a_server_that_never_answers_the_upgrade` saw its first connection end
5 to 7 seconds late on its paused clock in 8 of 12 runs, and in none of
12 alone. So, right after its fork, the held child closes its copy of
each socket and pipe but its own two pipes, found with `fstat` over each
descriptor up to the process's limit. It still holds a copy of each
file, the store's locks among them, and it still starts its program.
`HOLDING` keeps one of these tests at a time, so that no held child
holds the locks of another of their stores.

The path not taken: the child closes each descriptor but the store's
locks, which needs each descriptor's path, read in a different way on
each system; and other tests wait on `HOLDING`, which spreads the end
tests' lock to tests that hold no child.

## Risks / Trade-offs

- An opening that meets LiveStore's lock held past the bound takes 5
  seconds to refuse, where it refused at once.
- Each opening runs one look on the blocking pool, where the lock is
  free.
