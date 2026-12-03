# Design

## Context

See proposal.md for why. weir-resident holds a tool's store for a drive:
its opening, its one leader, its commit and its end (`tool-stores`), and
its sync (`store-sync`). It takes tokio with `rt`, `sync`, `time` and
`macros`, and tokio-util with `rt`. The tool gives it a `TaskTracker` and
a stop token.

What the libraries do, read in their source at the versions that weir
and the tools take:

- **LiveStore's Rust client**, at weir's revision `fc59cee`.
  `Store::subscribe` makes an effect on the store's reactive graph. A
  commit marks each table that it writes, and runs each effect whose
  query reads such a table, whether the query's result changed or not. A
  read with `Store::query` runs no effect. A subscription ends when its
  `Subscription` drops.
- **tokio's `watch`.** It keeps a version. `changed()` returns at once
  where the version moved after the last `borrow_and_update`.
  `send_if_modified` moves the version only where the sender's test says
  so.
- **tokio's paused clock.** With no work to do, the runtime moves the
  clock to its next timer, even while a task waits on a process. A task
  on the blocking pool holds the clock still while it runs, as tokio's
  own documents of `pause` say.
- **process-wrap 11.** `ProcessGroup::leader()` starts the child as the
  leader of a new group. The std form of `KillOnDrop` kills the whole
  group when the child drops before it is waited on. The tokio form only
  sets tokio's `kill_on_drop`, and tokio's `Child` kills the leader's pid
  alone when it drops; the tokio `ProcessGroupChild` has no `Drop` of its
  own. Its wait on a group reaps only the group's processes whose parent
  is the caller, so a process that the leader started can outlive the
  leader in the group.
- **sysinfo 0.37** reads a process's start time and its parent, as
  sluice's `workers.rs` does now. **nix 0.31** gives `killpg`, `waitpid`
  and the calls that are safe between a fork and an exec.

What each tool holds now, read from sluice's main `f0d019d7c`,
boomdrive's main `f947de93` and flume's change
`each-place-is-a-state-machine-built-from-its-events` at `68d3065f`:

- sluice owns its workers in `crates/sluice/src/workers.rs`, 1,511
  lines, through process-wrap, with five statics. Its store is written
  and never read, so no wait of sluice's reads it.
- boomdrive's four crates are the runner's: `boomdrive run`, its
  enrollment, its setup, its forge token, its clones, its control plane
  and its connection to the cloud. The accepted decision
  `a-host-has-no-runner@d655f73900fe` takes away `boomdrive run`, its
  service and the runner's protocol: `flume host attach` attaches the
  host, the cloud mints a forge token for each call, `flume host` keeps
  the host's clones and holds the host's socket. By
  `boomdrive-is-the-familys-distribution@5620bc5d4d8f`, the repository
  keeps the flake set, the host modules, the marketplace, `install.sh`
  and the launcher, and no crate of boomdrive runs on a host as a
  resident (`one-resident-per-tool@4f20fbe1ea78`).
- flume keeps the commit watches of its places by hand, opens its store
  in its own LiveStore profile, starts 15 programs with std's `Command`,
  and waits in 5 `host.sleep` loops of its core.

## Goals / Non-Goals

**Goals:**

- Each of the four parts is written once, in weir-resident, on its
  library, and a tool calls it.
- Each tool deletes its own copy of each part in one change of its own.
- A unit test of a tool takes the kit, and the kit makes the unit test
  the easy test.

**Non-Goals:**

- The skeleton's socket, its `hello`, the start or reach of a resident,
  its hand-over and its end when idle. They stay the skeleton's, by the
  accepted decision, and a change of their own designs them.
- Any check of a pattern: no lint list, no clippy setting, no crate ban,
  no count of tests and no leak guard. The person ruled this out. The
  proposed versions `a-leaked-child-fails-its-test@ca837ece1755`,
  `a-gate-test-asserts-no-real-time-bound@4e1cdd753d3f` and
  `logic-is-tested-as-units-and-few-tests-run-the-binary@5e348d2c7798`
  name such checks. This design adds none of them.
- A tool's fakes of its own seams, such as git, the forge, herdr or rex.
  weir's code names no tool of the family
  (`weirs-code-names-no-tool-of-the-family-and-no-source`). Each tool
  keeps those fakes, built on the kit.
- A tool's file watch. It stays in the tool, by the accepted decision.
- Transition code. Nothing migrates.

## Decisions

### The wait follows one thing's rows through LiveStore and tokio's watch

`OpenStore::watch(thing)` takes a LiveStore query of the tool's that
reads one thing's rows, such as one place's row of a table that each
event about the place changes. It subscribes to the query and holds a
`watch::Sender` of its last result. The subscription's callback sends the
new result with `send_if_modified`, which moves the watch only where the
result differs from the last. So a commit that changes the thing's rows
wakes the wait. A commit that writes the table but not those rows does
not. A read runs no callback, so a read never wakes a wait.

`Watch::changed(stop)` returns at the first of three: the watch moves, a
minute passes with no move, or the stop token is cancelled. At the
minute, the wait returns so that the tool asks again, and moves no
watch: only a commit's callback moves it, so a read at the minute that
crosses a commit on another thread never puts an older result after the
newer one. `Watch::seen()` marks the result seen and gives it. A tool
marks it seen before it reads what it needs, so a commit during that
read still wakes the next `changed`. `Watch::until(stop, fact)` runs the
tool's test of the rows at the start and at each wake, and returns the
first answer: on the result that the commits kept, and at the minute on
the rows that it reads then with `Store::query`. The wait holds the store's end, and ends with the store.
The minute is `wait::BACKSTOP`, 60 seconds.

A wait on any thing of a kind takes a query over the whole table. Its
result changes at each commit about any of them.

The core never waits. A core call that needs a fact answers that it
waits on a thing. The edge awaits the wait, then asks the core again
(`a-residents-core-stays-synchronous-behind-a-tokio-edge`). So the wait
has no form for a call on the blocking pool.

Options not taken:
- One subscription to a table and a map of watches by key, as flume's
  `Lanes` and sluice's `tasks.rs` hold now. That map is the code that
  each tool writes by hand, and the fault of flume's fourth round was in
  such a map.
- tokio's `Notify` or `broadcast`. `Notify` loses a wake between a read
  and its wait. `broadcast` carries each event, and a slow waiter loses
  some. The library check found the same.
- LiveStore's `events_stream`. It filters by an event's name only.

The claim `a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`
proposes this decision. It rests on
`residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`
and `tokio-streams-before-rxrust`.

### Each process starts through one call, in a group of its own

The children part has one seam, `Run`, and two forms, with the kit's
fake as a third.

- **`Children`, on a resident's edge.** `Children::own(state, tasks,
  limit)` reads the resident's pid and its start time through sysinfo,
  makes `children/` in the tool's state folder, which must stand,
  since weir never makes the state folder itself, holds a tokio
  `Semaphore` of the tool's limit, and ends leftover groups (below).
  `Children::start(call)` takes a permit, then starts the call's command
  through process-wrap's tokio form with `ProcessGroup::leader()`,
  `KillOnDrop` and weir's own wrapper of the record. An owner task on the
  resident's tracker holds the child, waits on it and ends it. The
  `Child` handle gives the pid, the wait, the end and the output.
  `Children::output(call)` runs a call to its end as weir-bounded runs
  it: its input from an unnamed temporary file, its output and its
  errors written to two more and read once its group has ended. A
  process that leaves the group and keeps a copy of either holds a file,
  never the call.
- **`Direct`, in a process with no runtime.** A client, a run's
  supervisor or a hook starts its children through process-wrap's std
  form with the same group, `KillOnDrop` and record. `Direct::output`
  runs a call to its end through weir-bounded, which already ends a
  group with no runtime
  (`a-try-waits-a-bounded-time-for-its-group-after-the-kill`), with the
  call's own limit where it has one and its own grace, as `Children`
  runs it. The record names the owner that the process names: the
  resident whose owner variable the process inherited, else the process
  itself.
- **The seam `Run`.** `Run::output(call)` is synchronous. `Children`
  serves it from the blocking pool: it gives the call to an owner task
  on the edge and waits on a `oneshot` with `blocking_recv`. `Direct`
  serves it in its own process. The kit's `Scripted` fake serves it from
  the test's script. A tool's seam to a real program takes a `Run`.

A `Call` holds a std `Command`, a word for what the child is, its input,
its limit, its grace, and how much of its output a run to its end keeps.
The grace is the call's, else weir-bounded's `GRACE`, 2 seconds. A call
with no limit of its own runs to its end, in either form. A call's input
reaches the child from an unnamed temporary file, through `start` as
through `output`. A run to its end keeps the call's part of each of its
output and its errors, else all, and says where it cut one.

The record. The child writes `children/<pid>` between its fork and its
exec, with nix's calls alone: `getpid`, `openat` on the folder's open
descriptor, `write` and `close`. The parent builds the record's bytes
before the fork. The record is recutils:

```text
format: weir-child/1
owner: <pid>
owner-start: <seconds since the epoch>
what: <word>
```

The child's pid names the file, and the file's time of change is the
record's write (`every-record-names-its-format-and-major`). A child whose
record does not write ends before its exec, and its start fails, naming
the folder. The owner removes the record once the child's group has
ended.

The end. To end a child, its owner sends `SIGTERM` to the group, waits
for the leader for the call's grace on tokio's clock, then sends
`SIGKILL` to the group, and waits at most weir-bounded's `KILLED_FOR`,
5 seconds, more. Where the leader ends by itself, the owner kills what
is left in its group at once, with nix's `killpg` and `SIGKILL` on the
edge, before it gives the exit: a child's own processes have no reason
to outlive it. That kill passes through no blocking pool, so a core
call that waits on the child's answer there never waits on the pool,
and no timer lies between the leader's reaping and the kill. A dropped
`Child` cancels its owner task, which kills the group at once. The
owner task holds the leader with a guard of its group, made before the
task is spawned: where the task itself drops before the leader is
waited on, as where a runtime drops its tasks with no stop because
`main` returned early or panicked, the guard sends `SIGKILL` to the
whole group. A stop of the resident cancels each owner task, and each
ends its child with its grace. After the stop, `start` refuses. `start`
holds a token of the resident's tracker from before it reads the stop
until its owner task is spawned, so a stop that comes while the child
forks waits for that child.

The sweep at a resident's start, in `Children::own`, before its first
child:
- A record whose owner is this process, by its pid and start time, is a
  child of an earlier image after a hand-over that replaced the image in
  place. Where nix's `waitpid` finds it running, an owner task waits on it
  again at each `SIGCHLD`, through tokio's signal stream. Where it ended,
  the sweep reaps it and removes the record.
- A record whose owner runs and is another process stays.
- A record whose owner no longer runs: where its leader runs and started
  within 2 seconds of the record's write, the sweep kills its group and
  removes the record. Otherwise the sweep removes the record and sends no
  signal, as the pid may be another process's now.
- A record whose owner is this process but whose pid is no child of this
  process is a child that a process with no runtime, such as a run's
  supervisor, started on the owner's behalf. Where its leader runs and
  started within 2 seconds of the record's write, that process owns it,
  and the sweep leaves it. Otherwise the sweep removes the record and
  sends no signal.
- A record that does not read is left as it is. It may be another
  major's, which this sweep cannot judge.

The sweep kills a leftover group with no grace. The owner that would
have given the grace is gone, and the work of its children is void.

The owner's variable. `Children::owner()` gives the variable
`WEIR_RESIDENT_OWNER`, with the owner's pid, its start time and its
folder, for a tool to set on a child that starts children of its own on
the resident's behalf, such as a run's supervisor. `Direct` reads the
variable and takes it out of each child's environment, unless the call
sets it itself. It leaves the process's own environment as it is, since
a change to it is safe only where no other thread runs.

The limit. One tokio `Semaphore` holds the tool's limit
(`each-worker-starts-through-process-wrap`). Each child holds an owned
permit until its group has ended. A child of an earlier image holds no
permit.

Options not taken:
- tokio's `kill_on_drop` alone, or process-wrap's tokio `KillOnDrop`,
  which sets it. It reaches the leader alone.
- weir-bounded's `end_group` after the leader's end, through the
  blocking pool. A core call that waits in `Run::output` holds a thread
  of the bounded pool, so where such calls fill it, each owner waits on
  the pool and no call gets its answer.
- Reading a child's output from pipes beside the wait. A process that
  leaves the group and keeps a pipe, such as the master connection that
  ssh keeps for `git fetch`, holds the read, and the call, past the
  group's end and past the call's limit.
- A signal on the parent's end, or a subreaper. The accepted decisions
  turned both down.
- Writing the record before the fork, under a name that the parent
  renames after the start. A resident killed between the start and the
  rename leaves a child that runs with no record of its pid.
- A grace for what is left of a group after its leader ends. A timer
  between the leader's end and the kill lets the system give the group's
  number to another group.

The claim `each-process-a-tool-starts-goes-through-weir-residents-child-call`
proposes this decision. It rests on `each-worker-starts-through-process-wrap`,
`a-resident-ends-its-leftover-worker-groups-when-it-starts`,
`workers-end-with-their-owner`, `nothing-detached` and
`an-agent-ends-only-the-processes-it-started`.

### A resident's tasks run on one tracker, and main builds the runtime

`Tasks` holds one `TaskTracker` and one root `CancellationToken`
(`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`).

- `Tasks::scope()` gives a part of the resident, such as a place or a
  repository, the resident's one tracker under a child token. Each task
  of the scope runs on the resident's tracker. The scope keeps a tracker
  of its own that holds a token of each of its tasks and runs none, so
  that its stop waits for its own tasks alone.
- `Tasks::spawn(task)` runs a task on the tracker and gives it its token.
- `Tasks::core(call)` runs a synchronous call of the core with the
  tracker's `spawn_blocking`, and gives its answer. A panic in the call
  reaches the caller.
- `Tasks::stop()` cancels the token, closes the tracker and waits on it.

`tasks::runtime(blocking)` builds a resident's one runtime for its `main`:
a runtime of several threads, every driver on, with at most `blocking`
threads in its blocking pool
(`the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`).

`Clock` gives the core its wall time from a start time and tokio's
clock: `start + (tokio::time::Instant::now() - started)`. A resident
takes the system's time as its start. A kit takes the test's. Each
core's own clock seam reads it, so the core's time moves only as tokio's
clock moves.

The accepted claims decide this part. The new version of
`one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`
says that the skeleton holds it.

### The kit is a feature of weir-resident

The feature `kit` of weir-resident holds the kit. A tool takes it in its
`dev-dependencies` alone, so no build of a tool's binary holds it. It
takes tokio's `test-util`. The kit's scratch folder is tempfile's, which
the crate takes for its children's temporary files.

`kit::run(setup, test)` builds a tokio runtime of one thread with its
clock paused, makes a `Kit`, runs `test(kit)` on it, then ends the kit.
`kit::Setup` gives the test's start time, its limit, the limit on the
kit's children at one time, and the bound of the kit's blocking pool, so
that a test holds the tool's core calls to the bound that the tool's
`main` gives. `Setup::default()` gives `2026-01-01T00:00:00Z`,
`kit::LIMIT`, `kit::CHILDREN`, 16, and `kit::BLOCKING`, tokio's own
bound of 512.

A `Kit` gives:
- `state()`: a scratch state folder, a tempfile `TempDir`, which goes
  with the kit.
- `clock()`: the edge's `Clock`, at the setup's start time.
- `tasks()`: the kit's `Tasks`.
- `store(schema)`: a store named `kit::STORE`, opened through
  `store::open` in the kit's state folder for the drive `local`, so it
  never syncs.
- `children()`: the kit's `Children`, with its records in the kit's
  state folder. While any of its children runs, the kit holds one task on
  the blocking pool, so the paused clock moves only when the test moves
  it. A grace of a real child then passes only at the test's `advance`.
- `scripted()`: the fake `Run`. The test scripts a program, its
  arguments and the answer. The fake starts no process, keeps each call,
  and fails a call that the test did not script, naming its program and
  its arguments.
- `serve(start, stop)`: a server that the test starts, such as one that
  moves into a session of its own. The kit keeps its stop command.

The fakes of the skeleton's seams with a real program are these three:
the scripted child call, the clock and the store with no sync.

At the kit's end, in this order: the kit runs each server's stop command
through its children, cancels its tasks, kills each group that its
children still hold, shuts its store and removes its folder. The end
takes each stop command from the kit only as it runs it. Where the
test panics, the kit's `Drop` does the same with no runtime: it runs
each stop command that is left through `Direct`, each to its limit,
kills each recorded group and removes the folder. The test fails with
its own panic. So where the kit's end passes the test's limit while one
stop command hangs, the `Drop` after it still runs each one that the end
did not start: a server in a session of its own is out of reach of each
group's kill, and only its own command ends it.

The kit keeps a list of the kits that are live in the test's process,
each with its folder and its stop commands, from the kit's start until
its end has run. cargo's harness runs tests on several threads of one
process, so a watch that ends the process ends each kit on the list
first. It closes the list as it begins, and a kit that starts then waits
for the process's end and starts nothing.

No test waits forever. The kit's watch is a thread of the kit's own,
outside the runtime, that measures limits on the system's clock. The
kit's own clock cannot measure them: it is paused, and it stands still
while a real child runs.
- Each real child that the kit starts carries a limit: its call's own,
  else `kit::LIMIT`, 10 minutes. A server that `serve` starts and each
  stop command carry one too. At the limit, the watch kills the child's
  group, and the call answers that the child was stopped at its limit.
  The kit fails the test at its end, naming the child's word and the
  limit, though the test took the answer.
- The test itself carries the setup's limit, and the kit's end after it
  runs under the same limit. Where the test, or the kit's end, still
  runs at it, such as a test that awaits what nothing sends, or a task
  on the kit's tasks that ignores its stop, the watch wakes the runtime.
  The kit drops the test and shuts its runtime with no wait, ends as it
  ends after a panic, and fails the test, naming the limit.
- Where the runtime does not answer the limit within weir-bounded's
  `GRACE`, as where the test blocks the kit's one thread, the watch
  ends each kit on the list, its own among them, as the kit's `Drop`
  ends one: it runs each stop command that is left through `Direct`,
  each to its limit, kills each recorded group of the kit's children
  and removes the kit's folder. It runs every kit's stop commands
  before it kills any kit's groups, so that a child that a kit starts
  while a stop command runs is recorded in a folder that still stands,
  and is killed just before the process ends. Before it reads a kit's
  records, it closes the kit's children to new records: it moves the
  kit's folder aside, so that no call opens its `children/` again by
  its path, and makes `children/` read-only, so that a start from a
  folder opened before fails at its record and runs no process. A
  record goes only while `children/` takes records, so the watch opens
  `children/` again to remove the records that it read and killed. A
  record that lands meanwhile keeps `children/` there, and the watch
  shuts it again and kills that group too, until `children/` goes,
  after which no record lands. It then writes the limit on standard
  error past the test's capture, and ends the test's process, failed.

A limit is the call's own ceiling, as weir-bounded's limit is a try's.
It holds how long a call that hangs may hold the gate, and asserts no
speed, so `a-gate-test-asserts-no-real-time-bound` holds. A test that
needs a call to take longer gives the call its own limit.

Options not taken:
- A limit on tokio's clock. The clock stands still while a real child
  runs, so such a limit never passes.
- A limit on each test in the gate's settings. The gate has no such
  limit, and the person refuses settings that check patterns.
- A crate of its own for the kit. It would be a moon project with the
  same inputs, for one module.
- `#[tokio::test(start_paused = true)]` with no kit. The test then
  makes its own folder and store, and nothing ends what it started.
- A real clock for a test with a real child. A paused clock with the
  blocking task keeps such a test free of real time, as
  `a-gate-test-asserts-no-real-time-bound` asks.
- A watch that ends only its own kit before it ends the process. Each
  other kit of the process would get no end: its children would run on,
  and its servers would run on in their own sessions.

The claim `weir-residents-kit-makes-a-unit-test-the-easy-test` proposes
this decision. It rests on
`the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`,
`logic-is-tested-as-units-and-few-tests-run-the-binary`,
`a-leaked-child-fails-its-test` and `a-gate-test-asserts-no-real-time-bound`.

### The tests of weir-resident

The tests of the wait, the tasks and the kit's fakes are unit tests in
`src/tests/`, on the kit's paused clock, with the test store of
`tests/fixtures/test-store`. They start no process. The tests that start
a real child are the seam's contract tests. They run in one test binary,
`tests/end_to_end/`, each through the kit. weir-resident's moon tasks
`lint`, `typecheck` and `test` run with `--all-features`, so they check
the kit.

## The moves

Each tool moves in one change of its own, once this change lands. Each
move pins weir at the revision that lands this change, and LiveStore at
weir's revision. The order is sluice, then flume after its
change `each-place-is-a-state-machine-built-from-its-events` lands. Paths
are each tool's own. Line ranges are as the tool's tree stands at the
revision named in the context.

### sluice: `sluice-runs-on-the-residents-skeleton`

The children:
- `crates/sluice/src/workers.rs` goes, about 1,430 lines with its tests
  at 1133-1511. Its sweep, stop, adoption, records, owner task, bridge,
  `Worker` and its no-runtime arms go to `Children`, `Direct` and `Run`.
- What stays sluice's moves next to its use: the git hook's variable in
  `take` at 193-204 goes to the call sites that build a git command;
  `STOP_GRACE` at 73-75 becomes the supervisor's call's grace; `parent`
  and `arguments` at 1089-1106 move to `protect.rs`, which reads them
  through sysinfo.
- `VAR`, `own_from_env` and `var` at 69-71 and 158-182 go:
  `Children::owner()` and `Direct` carry the owner.
- The supervisor's starts and polls in `crates/sluice/src/runs.rs`
  (798-865, 944-997; the polls at 834-853, 877-883 and 969-996) go to
  `Direct`.
- The 23 call sites of sluice's `Run` take the skeleton's `Run`.
- `crates/sluice/src/profiles/mod.rs:594-599` and
  `crates/sluice/src/init.rs:133-136`, which start `gh` and git with
  std's `Command` in a client, take `Direct`.

The tasks:
- `crates/sluice/src/host_process/mod.rs`: `runtime()` at 659-668 goes
  to `tasks::runtime`. The stop's plumbing at 410-417, 778-790, 813-826,
  1169-1183, 1284-1285 and 1913-1917 goes to `Tasks`.
- `crates/sluice/src/host_process/commands.rs:241-271` and 446-465, the
  stop flag and its 20 ms sleep loop, go to the stop token.
- `crates/sluice/src/host_process/tasks.rs`: the schedulers' trackers
  and tokens at 331-335, 395-401, 466-504, 725-746 and 1266-1282 go to
  `Tasks::scope`. The thread for each repository at 1357-1392 becomes a
  task whose core calls run through `Tasks::core`.
- `crates/sluice-store/src/drive.rs:125-150` and 342-359, the store's
  own tracker and token, take the resident's `Tasks`.

The waits: none. No wait of sluice's reads its store. Its watches on
memory stay tokio's `watch`. `IDLE_ASK` in `host_process/mod.rs` takes
`wait::BACKSTOP`.

The tests: the chore `chore--sluices-gate-holds-each-code-rule` rewrites
sluice's tests now. After it lands, the move gives each test that it
leaves the kit:
- Each unit test runs in `kit::run`, with the kit's state folder, store,
  clock and scripted child call. `Scratch` and its helpers in
  `crates/sluice/tests/support/mod.rs` (34-39, 76-83, 149-213, 718-740)
  go.
- `crates/sluice/tests/support/guard.rs`, 413 lines, goes: the kit ends
  what a test starts.
- Each test that starts `sluice host` gives the kit the host's stop
  command through `serve`. The helpers of
  `crates/sluice/tests/host_process.rs` at 28-104, 2040-2120, 3270-3279
  and 4717-4738 go.
- The fake workers of `host_process/tasks.rs` at 2101-2223 wait on the
  paused clock, and their `thread::sleep` goes.
- The store harnesses of sluice-store (in `drive.rs`, `recorded.rs`,
  `tables.rs`, `tests/lives.rs` and `tests/cloud.rs`) take `Kit::store`.

### boomdrive: no move

boomdrive needs no move, and the order holds no change of boomdrive's.
Each file of boomdrive's that starts a process, runs a task or builds a
runtime is the runner's: `run.rs`, `terminal.rs`, `hands.rs`,
`carry.rs`, `flume_host.rs`, `git.rs`, `sluice.rs`, `flume.rs`,
`millpond.rs`, `hello.rs`, `setup.rs`, boomdrive-crew's `read.rs` and
`setup.rs`, and the key crate's `key.rs`, `plane.rs` and
`connection.rs`. `a-host-has-no-runner@d655f73900fe` takes `boomdrive
run`, its service and the runner's protocol away, with the work of each
of these files:
- `flume host attach` attaches the host, in place of `boomdrive enroll`
  and the key crate's enrollment.
- `install.sh` and `flume host attach` set a host up, in place of
  `boomdrive setup`.
- The cloud mints a forge token for each call of the tool that asks, in
  place of `boomdrive forge-token`.
- `flume host` keeps the host's clones and holds the host's socket, in
  place of the runner's pass and its connection to the cloud.
- Each tool syncs its own store, so the runner carries no launch, end,
  inbox or move into flume.

What boomdrive's repository keeps, by
`boomdrive-is-the-familys-distribution@5620bc5d4d8f`, is Nix, shell and
the launcher: no Rust that the skeleton serves. The runner's removal is a
change of boomdrive's own, and moves nothing onto the skeleton.

### flume: `flume-runs-on-the-residents-skeleton`

flume pins weir at `def4ff5` and LiveStore at `a5346d4` now, in
`Cargo.toml:35-50`. The move takes weir-resident at the skeleton's
revision and LiveStore at weir's.

The store, in `crates/flume/src/profiles/drive/livestore.rs`:
- Its opening, lock, client id, commit, end and constants go to
  `store::open`, `OpenStore::commit` and `OpenStore::shut`: 35-50,
  74-132, 197-319, about 184 lines.
- `watch` at 1342-1380, with its untracked spawn, goes to the waits.
- The ask bridge at 52-158 calls the open store from the blocking pool.
- Its tables, materializers and reads, about 1,055 lines, stay.

The waits:
- In `crates/flume/src/resident.rs`: `Lanes`' watches at 537-592,
  `next_commit` at 861-871, `BACKSTOP` at 335-338, and `follow` at
  902-929 with its doc at 885-888 go. Each place's task holds a `Watch` on its place's row of the
  changes table, which wakes the task. The tidy of every place holds a
  `Watch` on the whole table.
- In `crates/flume/src/served.rs`: the loops of `ended` at 599-628 and
  `awaited` at 630-733 become `Watch::until`. Their tests of the place,
  `awaited_in` and `awaited_tidy` stay flume's.
- `InTask::make_ended` at `resident.rs:412-447` goes. The launch answers
  that it waits on the made place, and the edge waits.
- The started ack's `resolved_record` and its 100 ms sleep, at
  `crates/flume/src/profiles/agent/claude/hook.rs:296-319`, go. The ack
  answers that it waits on its place, and the edge waits until the
  start's outcome holds its digests.
- `Engine::wait` at `crates/flume-core/src/wait.rs:70-100`, and the wait
  for a message's take at `crates/flume-core/src/hand.rs:266-314`, go:
  each act answers that it waits on its place.
- The three other `host.sleep` loops of `hand.rs`, at 197-224, 230-243
  and 281-289, read the terminal, not the store. Each act answers when
  to ask again, and the edge asks again on tokio's timer. `Host::sleep`
  goes from the seam, the real host and the fake. `Host::now` reads
  `Clock`.

The children, through `Children`:
- `crates/flume/src/git.rs:79-93`, `host/mod.rs:147-180`, and
  `host/process.rs:28-66` with its thread and its 10 ms poll.
- The window profiles' starts at `window/terminal/mod.rs:107-112` and
  `window/ghostty/mod.rs` 102-110 and 134-160. A window opens through `open`, whose
  child ends once it has asked the system to open the window.
- `change/openspec/mod.rs` 169-205 and 216-226,
  `merge_queue/sluice/mod.rs:217-249`, and `place/git_worktree/mod.rs`
  149-172 and 271-289.
- herdr's client calls at `terminal/herdr/mod.rs:2704-2760`, and rex's at
  `terminal/rex/mod.rs:2667-2729`, with their pipe threads and polls.
- herdr's server at `terminal/herdr/mod.rs:991-1046` is a child that
  flume host leaves running now, which breaks `nothing-detached`. The
  move starts it the way rex's `server start` runs its server: through
  herdr's own command, as a short child of flume host. Where herdr has
  no such command, the move stops and asks.
- The client's start of flume host in `crates/flume/src/reach.rs:182-269`
  stays, until the skeleton's start or reach.

The tasks:
- `host()` at `resident.rs:964-993` builds a runtime of one thread now.
  It takes `tasks::runtime`.
- `hosting()` at 1000-1103, the second tracker of `run` at 98-149, the
  `JoinSet`s at 219 and 274, and the tracker of `serve` at
  `served.rs:968-989` go to `Tasks` and its scopes.
- Each `spawn_blocking` of a core call takes `Tasks::core`, the untracked
  one at `served.rs:1095` among them.

The tests:
- `Scratch` in `tests/common/mod.rs:62-91` goes to the kit's state
  folder.
- `with_core` in `tests/commands.rs:673-721` goes to `kit::run`.
- The store harness of `tests/profiles/drive_livestore.rs:20-142` goes to
  `Kit::store`.
- The runner of `tests/common/resident.rs:40-284` goes to the kit's
  children and `serve`.
- Each test's start and stop of a herdr server, a rex server or a sluice
  host gives the kit the server's stop command through `serve`: `walk.rs`,
  `terminal_herdr.rs:308-350`, `terminal_rex.rs:95-271` and
  `merge_queue_sluice.rs`.
- The two tests of `profiles/merge_queue/sluice/subscription.rs` that run
  on tokio's real clock take the kit.

## Risks / Trade-offs

- [Each commit to a table runs the query of each wait on that table.] →
  A place's row is read by its key, so one commit costs one indexed read
  for each wait on the table. A tool with thousands of waits on one table
  would see it.
- [A process that leaves its group, such as a server in a session of
  its own, is out of the group's reach.] → The kit stops such a server
  with its own command. A resident starts none: such a start breaks
  `nothing-detached`.
- [A group whose leader ended, and whose owner was then killed, leaves
  its other processes.] → The sweep cannot tell that group's number from
  another's, and sends it no signal.
- [The kit's blocking task holds the clock while a real child runs.] →
  The kit's watch measures each real child's limit and the test's own on
  the system's clock. A test that hangs holds the gate for its limit,
  and then fails.
- [Where a test's limit passes, each stop command that is left runs to
  its own limit, with no watch.] → A stop command that hangs holds the
  test's process for the command's limit, `kit::LIMIT` where it gives
  none, and a test that needs less gives its stop command a limit of its
  own.
- [A record that an older image of a tool wrote in its own folder, such
  as sluice's `host/workers/`, is not read.] → The move lands through the
  hand-over or the stop, which end each worker before the new image owns
  its children.
- [A child that a process with no runtime starts is the leader of its
  own group, so where that process is killed with `SIGKILL`, as a run's
  supervisor can be, the child runs on.] → The process's own drop of the
  child kills its group on every other end. The resident's next start
  sweeps the record, which names the resident that ended, and kills the
  group.
- [`Children::output` reads its temporary files on the edge's thread,
  with no pass through the blocking pool.] → Each read is of a file that
  the call wrote, and a call that may print much keeps a part of its
  own.

## Migration Plan

None. Nothing migrates. Each tool's move replaces its own copy in one
change, and no code reads a form from before it.

## The claims

This design relies on these accepted claims:
- `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership@fd35205765db`
- `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`
- `each-worker-starts-through-process-wrap@025fae162990`
- `a-resident-ends-its-leftover-worker-groups-when-it-starts@245f577cf927`
- `a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd`
- `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate@c8571790c0d3`
- `tokio-streams-before-rxrust@86ac2604755d`
- `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop@93e1b76a8138`
- `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock@aed40c61e3b7`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@aaa03cb1719c`
- `a-leaked-child-fails-its-test@9a82a5147ba6`
- `nothing-detached@f807c7f5fcea`
- `a-gate-test-asserts-no-real-time-bound@9698ec61dc28`
- `workers-end-with-their-owner@292e869158d6`
- `an-agent-ends-only-the-processes-it-started@0512a79835ee`
- `a-try-waits-a-bounded-time-for-its-group-after-the-kill@78a0bf05d002`
- `every-record-names-its-format-and-major@3f35f0f82cd3`
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `each-part-is-a-moon-project@561ca40fb85c` and `one-task-per-check@1c550fb50c1d`
- `a-host-has-no-runner@d655f73900fe`,
  `boomdrive-is-the-familys-distribution@5620bc5d4d8f` and
  `one-resident-per-tool@4f20fbe1ea78`

It relies on these proposed claims, which wait on the person:
`a-tool-opens-its-store-for-a-drive-through-weir-resident` and
`weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite`.

It proposes, as one batch whose cause is the new version of
`one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`:
- `a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`
- `each-process-a-tool-starts-goes-through-weir-residents-child-call`
- `weir-residents-kit-makes-a-unit-test-the-easy-test`
