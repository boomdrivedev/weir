# Design

## Context

See proposal.md for why. The findings are rows W1 to W16 of the read of
each resident's waits, and design ruled on each on 2026-12-22. What shapes
the approach:

- weir-resident depends on weir-attach, which reads the key. So weir-attach
  cannot call weir-resident's child call, and must be given it.
- `Children::output` writes a child's output to an unnamed temporary file.
  A key may lie in no file in the clear
  (`the-hosts-key-is-kept-only-in-the-hosts-credential-store@c1481886e7e1`).
- weir-attach starts no runtime, no thread and no blocking task
  (`weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy@b57e81d39f71`,
  `no-crate-keeps-state-or-outlives-its-call@b1554fa01d59`), and its test
  `the_crate_starts_no_runtime` holds it to that.
- A resident stops by a tokio-util token, and a call ends by weir-bounded's
  `Halt`. `weir-bounded` takes tokio with the feature `sync` alone
  (`a-halt-can-be-awaited-on-tokios-notify@57a9682f04f6`).
- The stop's bound differs by service manager and by tool: 20 seconds under
  launchd where a job sets none, 90 under systemd, and the asking command's
  wait at a hand-over.
- The drop of a tokio runtime waits for each blocking thread, for ever.
- The kit's clock is paused. It moves by itself to the next timer, unless a
  real child or a call on the blocking pool runs.

## Goals / Non-Goals

**Goals:**

- A tool cannot write a child call without a limit, a run to its end
  without a halt, a stop without a bound, or a store of host keys without a
  child call. The types ask for each.
- One stop token stays the one stop of a resident
  (`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate@c8571790c0d3`),
  and one `Halt` stays the one end of a call.

**Non-Goals:**

- The keep of a host's key, and the keep, read and delete of a tool's
  secret and of a drive's id key, still run `security` and `systemd-creds`
  as they do. The findings and the rulings name the host key's read alone.
- Any change in boom, timber or another tool. Each has its own.
- W2, W8 to W12 and W14 to W16.

## Decisions

### 1. weir-bounded ends a group of calls, and its caller gives the timer

`weir_bounded::grouped(calls, at_limit, halt)` is async. `calls` is the
future of the whole group, `at_limit` a future that returns at the limit,
such as `tokio::time::sleep(TRY_FOR)`, and `halt` the caller's. It gives
the calls' answer, or `Stopped::Halted` or `Stopped::AtLimit`, whichever
comes first. The halt is polled first, then the calls, then the limit.
Where one of the two ends the group, `calls` is dropped before `grouped`
returns, which ends the call in flight and begins no later one. It lives
in `group.rs` beside `end_group`, the end of a process group, and is
written on `poll_fn` and `Halt::wait`.

This extends
`weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote@9ed3e27c7f2f`
to calls with no process: the crate already holds the limit, the halt and
the group's end.

- Not taken: `weir-bounded` sleeps itself. It would take tokio's `time`,
  against `a-halt-can-be-awaited-on-tokios-notify`.
- Not taken: a timeout in `ledger_head.rs` alone. The next tool that waits
  on several calls would write its own, and the rulings send each tool to
  weir-bounded's group end.

### 2. A child call is made with its limit

`Call::new(what, command, limit)` takes a `Duration`. `Call::limit` gives a
`Duration`, and `with_limit` goes. This departs from the text of
`each-process-a-tool-starts-goes-through-weir-residents-child-call@2bce19daa836`,
"takes the call's own limit where it has one, else none", by design's
ruling on W5 to W7. The rule itself stands.

A long worker names a long limit. So no code adds a limit to an `Instant`
with `+`: each uses `checked_add`, and a limit past the clock's end never
comes.

`Children::start` takes the limit from its own first line. The wait for a
permit is a `select!` of the stop token, the permit and
`sleep_until(limit)`. The child's owner task then gets what is left. A
start whose limit passes in the wait fails with `io::ErrorKind::TimedOut`,
naming the child's word and the limit through `weir_bounded::span`.

A child of an earlier image keeps no limit: its record holds none, and no
call of this image waits on it. The stop ends it. So `Given::limit` and
`Watcher::started` keep an `Option`, for that child alone.

- Not taken: the limit in the child's record. It is a new major of
  `weir-child` (`every-record-names-its-format-and-major@ee7b4c0dedc1`), for
  a child that holds no client and no stop.

### 3. A run to its end takes its caller's halt

`Run::output(&self, call, halt: &Halt)`, `Children::output` and
`Direct::output` take the halt as an argument, not as an option of the
call, so that no caller leaves it out unseen. The limit and the halt also
cover the wait for a place:

| What comes first | What the run answers |
|---|---|
| the halt was set before the call | `Ended`, no status, `Halted`, no process |
| the halt or the limit, in the wait for a place | `Ended`, no status, `Halted` or `AtLimit` |
| the halt or the limit, while the child runs | the child ended with its grace, its status, `Halted` or `AtLimit` |
| the resident's stop | as today: a refused start, or the child ended and `Halted` |

These are weir-bounded's own forms: `Ended::status` is none only where no
process ran. `Children::output` awaits `child.wait()` beside `halt.wait()`,
and at the halt cancels a second token of the owner task, whose `Why` is
`End(Some(Stopped::Halted))`. `Direct::output` passes the halt to
`output_given` in place of `Halt::default()`. The kit's `Scripted` answers
`Halted` with no status where the halt is set, and keeps no such call.

`Children::start` takes no halt. Its caller holds the `Child`, and ends or
drops it; dropping the start's future ends the wait for a place.

### 4. A child of a process with no runtime keeps its call's limit

`DirectChild` keeps the call's limit and when it started. `try_wait` never
waits. Past the limit, its first look sends `SIGTERM` to the group and
marks when; a look past the grace after that sends `SIGKILL`. `wait` takes
a `&Halt` and is a loop of such looks with a pause of 10 milliseconds, as
weir-bounded looks at a command. At the halt it ends the child as `end`
does. After a kill it waits at most `KILLED_FOR`, then fails as `end` does
(`a-try-waits-a-bounded-time-for-its-group-after-the-kill@78a0bf05d002`).
`try_wait`, `wait` and `end` give `Exit`, which holds what stopped the
child.

### 5. A core call's halt follows the scope's stop token

`Tasks::core` and `core_caught` take `FnOnce(&Halt) -> T`. For each call,
`blocking` makes a `Halt` and spawns one small task on the resident's
tracker: it waits for the scope's token or for the call's end, and sets the
halt at the token. The task, not the awaiting future, sets the halt, so a
call whose caller has dropped is still halted. The token stays the one
stop: a tool that cancels the token itself halts its calls too, and a
scope's stop reaches its own calls and those of scopes under it, as the
tree of tokens gives it.

- Not taken: a `Halt` in each scope, set by `Tasks::stop`. A cancel of the
  token without a stop would set none, and a stop of the parent would have
  to know each scope under it.

### 6. A stop takes its bound and says what is left

`Tasks::stop(&self, within: Duration) -> Result<(), StillRunning>` cancels
the token, closes the tracker and waits for it at most `within`, on tokio's
clock. `StillRunning` holds how many still run and `within`, and says both.
The count is of the tasks and core calls that the tool gave, not of the
halt's own tasks of decision 5, which end at the token. weir gives no
default: the tool knows its unit's bound and its hand-over's wait, and
leaves room in it for the runtime's drop of decision 7.

`Children::own`'s owner tasks are on the same tracker, so a stop still
waits for each child's grace. A child whose grace is longer than the bound
is killed as its owner task drops with the runtime.

The kit's own end keeps a wait with no bound, `Tasks::ended`, crate-private:
the test's limit on the system's clock bounds it, and a timer on the paused
clock would pass at once.

### 7. The runtime's drop waits at most a second

`tasks::runtime` gives weir's own `ResidentRuntime`, which derefs to
tokio's `Runtime`. Its `Drop` calls `shutdown_timeout` with
`DROPS_WITHIN`, 1 second. So `main` returns though a core call is blocked,
and the threads have a moment to drop each task, whose guard kills its
child's group.

- Not taken: `shutdown_background`. The process could end before an owner
  task drops, and leave a child running until the next start's sweep
  (`workers-end-with-their-owner@292e869158d6`).
- Not taken: `std::process::exit` in the skeleton. It would run no drop.

### 8. A resident's stop writes its line first

`Run::stop(self, why, tasks: &Tasks, within) -> Stop` calls `Run::end`,
then `tasks.stop(within)`, whatever the end answered. `Stop` holds both
results. The mark goes with the line, so a run killed in its stop leaves
its line and no mark, and the next start says nothing of it
(`a-resident-writes-why-it-ends@7a87b4533fd9`). `Run::end` stays, for a
restart in place, which keeps its children and stops no task.

### 9. The take of a ledger's head is one group

`ledger_head::take` calls `take_within(store, words, within, TRY_FOR)`. The
three calls run inside one `grouped`, with a sleep of the limit and the
store's halt. `AtLimit` is the new `HeadError::AtLimit { store, limit }`,
and `Halted` is `HeadError::Shut`. The wait for the copy then runs for the
shorter of `within` and what is left of the limit, and `HeadError::Behind`
names the wait that it was given. So a take waits at most 30 seconds in
all, where it could pass 90 and `within`. Its read of its own files and
log, and its judgement, are no wait on another tool and run to their end.

- Not taken: `within` as the whole group's limit. A tool gives it for the
  copy alone today, and one of 1 second would then end the calls.
- Not taken: the group over the three calls alone, and `within` after it.
  The take is one wait to its client.

A test passes a shorter limit through `take_within`, and the kit's fake
cloud gets `hold_snapshot_ask`, which takes the ask and never answers it.
That limit ends the group whichever of the calls it meets, so no test
depends on when a call began
(`a-test-halts-a-call-only-once-the-call-has-begun@4904e9329d32`).

### 10. weir-attach is given the child call that reads the key

A new module `runs` of weir-attach holds the seam:

```rust
pub struct StoreRun { pub what: &'static str, pub program: PathBuf,
    pub args: Vec<OsString>, pub limit: Duration, pub kept: usize }
pub struct StoreEnd { pub status: Option<ExitStatus>,
    pub stopped: Option<Stopped>, pub output: Zeroizing<Vec<u8>>, pub cut: bool }
pub trait Runs: Send + Sync {
    fn run<'a>(&'a self, run: StoreRun, halt: &'a Halt)
        -> Pin<Box<dyn Future<Output = io::Result<StoreEnd>> + Send + 'a>>;
}
```

`StoreEnd` has no `Debug`. `KeyStore::read` becomes a boxed future that
takes the halt; `keep` stays as it is. `Keychain::keys(runs)` and
`SystemdCreds::keys(runs)` give the two stores of host keys, each holding
its `Arc<dyn Runs>`, and `Keychain` and `SystemdCreds` themselves no longer
are a `KeyStore`. `credential_store(runs, halt)` and
`credential_store_for(os, runs, halt)` are async, since on Linux they ask
`systemd-creds` its version through `runs`, by `SystemdCreds::open_through`,
which shares its judgement of the version with `open`. `key_of`,
`key_for_attach` and `socket_upgrade` are async and take the halt.

The limit is `KEY_READ_FOR`, 10 seconds. A read takes tens of milliseconds.
10 seconds is no longer than the shortest bound for a line that the rule
names, and with a grace of 2 and 5 after a kill it is inside launchd's 20.

A read past its limit is the new `KeyError::Stopped { run, limit }`, and
`CallError::is_tried_again` is true of it, so a store's sync asks again on
its backoff. A halted read is `KeyError::Halted { run }`, which each call
gives as `Failure::Halted` with no try sent.

- Not taken: the read on the blocking pool. weir-attach starts no blocking
  task, and the thread would still wait with no limit.
- Not taken: the read in weir-resident's `AttachedTokens` alone. A resident
  that asks weir-attach for a token itself, as one does (B2), would still
  block.
- Not taken: every run of the two programs through the seam now. It makes
  the stores of secrets and id keys async, with every caller, for waits
  that no finding names.

### 11. weir-resident's children are that child call

`impl weir_attach::Runs for Children`. It starts the run through the same
start as each child, with its record, its group, its owner task and the
stop, but with no permit: a tool whose workers fill its limit for hours
must still read its key to sync. Its word is `StoreRun::what`, and its
standard input and error are `/dev/null`.

Its output is a pipe, read beside the wait into a `Zeroizing<Vec<u8>>` made
at its full length, so that no copy is left in memory that is not wiped.
Past `kept` bytes the rest is dropped and said cut. The claim of the child
call sets pipes aside because a process that leaves the group and keeps the
pipe holds the call past its limit. Here the limit and the halt cover the
read of the pipe too, so none does. weir-resident takes `zeroize` from the
workspace for it.

`Direct` is no `Runs`: weir-attach's calls are async, so their caller has a
runtime, and a command owns `Children` as a resident does.

## Risks / Trade-offs

- [Every tool that takes weir changes its calls] → The compiler names each
  one. boom's and timber's changes follow this one, and the others move
  with their ordinary pin.
- [A stop at its bound leaves a core call mid-write as the process ends] →
  Such a write was already cut by the service manager's kill. The tool
  hands the halt to its waits, so that only a call that ignores it is left.
- [A locked keychain asks the person, and 10 seconds end the ask] → The
  sync asks again on its backoff. A resident may not wait on a person
  through its client's bound.
- [A worker given a far limit is as unbounded as before] → The limit is
  then a choice that its code shows.
- [A key read beside the tool's limit adds a child] → It is one short run
  for each token ask, and a token lasts fifteen minutes.

## Migration Plan

The change lands in `bolt/each-residents-waits-keep-its-bounds`. No record,
file or format changes, so a tool may move its pin forward or back. boom's
and timber's changes begin once this one is in their pins.
