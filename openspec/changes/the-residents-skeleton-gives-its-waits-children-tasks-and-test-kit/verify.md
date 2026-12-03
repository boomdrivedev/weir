# Verify

The verify stage's report on
`change/the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit`
at `d019129`, against this change, after the fixes of round 3 of its
review. The whole checks pass and OpenSpec finds every task done and the
change valid, but the work falls short of one requirement, and the
change does not archive. It goes back to its code stage with the finding
below.

## The finding

**resident-test-kit, "No kit starts a child that outlives a blocked
test's process": a kit already on the list still starts a child that
outlives the process, where it starts it while `live::end_each` kills
that kit's groups.**

`live::end_each` (`crates/weir-resident/src/kit/live.rs:132`) closes the
list, runs every kit's stop commands, then, kit after kit, calls
`Live::kill_each` and `std::fs::remove_dir_all(&kit.folder)`. The list's
close stops only a kit that starts after it (`Listed::list`). It does
not stop a kit that is on the list, whose test runs on a thread of its
own while another test's thread is blocked. Nothing in
`Children::start` or `Direct::start` reads the close.

`Live::kill_each` (`live.rs:82`) reads `children/` once, through
`children::records`, and kills each group that it names, each with a
wait of up to weir-bounded's `KILLED_FOR`. A child whose record lands in
`children/` after that read, and before `remove_dir_all` takes the
folder away, is never killed:

1. The listed kit's test calls `Children::start`. The child forks and
   writes its record through `Recorder::write`, an `openat` with
   `O_CREAT` in the folder that `Children` holds open, which still
   stands. The child execs and runs.
2. `kill_each` has already read `children/`, so the new record is not
   in its list, and the child's group is not killed.
3. `remove_dir_all` removes the record, or, where the record lands
   after it read `children/`, fails at `rmdir` and leaves the folder.
   Its error is dropped.
4. `Watch::abandon` calls `std::process::exit(101)`. No destructor
   runs: the owner task's guard (`Held`) and `KillOnDrop` never fire,
   and the child, the leader of its own group, outlives the process.
   Its folder is a kit's temporary folder, so no resident's sweep ever
   reads its record.

The same holds for a child that forked before `kill_each` read the
folder and wrote its record after the read. The window is each kit's
`kill_each` and its folder's removal, which, with `KILLED_FOR` for each
group that is slow to go, can last seconds. cargo's harness runs tests
on several threads, so a test that starts children while another test
blocks its thread can start one in that window. That leftover process is
what this change exists to prevent.

The requirement's text, that every stop command runs before any group is
killed and that a kit that starts once the kits end starts nothing, is
met, and its scenario's test passes. Its name, which the design's words
on the watch repeat, says that no kit starts a child that outlives the
process, and a kit on the list still can. The code stage either closes
each listed kit's children to new records before it reads them, so that
a start in the window fails at its record and no process runs, or says
in the requirement and the design which children of a listed kit may
outlive the process, and why.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`) ran once, on the
branch as it stood, and exited 0: 77 tasks completed in 14.6 s.

- 69 tasks were replayed from `.moon/cache/outputs`, because a run that
  passed on this host had the same inputs: among them each task of
  `bounded`, `root:specs`, `root:changes-cases`, `root:hooks` and each
  lint of the root.
- 8 tasks ran: `resident:format`, `resident:lint`, `resident:typecheck`,
  `resident:test`, `root:install`, `root:toolchain`, `root:format` and
  `root:changes`.
- `resident:test` ran with `--all-features`. The unit tests: 72 passed.
  The contract tests of `end_to_end`: 29 passed, and 2 were ignored, the
  helpers `helper::a_server_in_a_session_of_its_own` and
  `helper::a_kits_test_that_blocks_its_thread`, which the tests of the
  run, the teardown and the limit run as their children. The test binary
  `cloud`: 1 was ignored, the proof against the cloud that no gate runs.
- `bounded:test`, replayed: 10 unit tests and 14 process tests passed,
  `output::a_given_input_is_read_and_the_leader_is_named` and
  `output::a_group_is_given_the_grace_its_caller_gives` among them.
- `root:specs` read the 42 specs strictly, and each passed.
  `root:changes` found 1 open change, valid under
  `openspec validate --strict`, and it archives to specs that are valid.
  `root:changes-cases`: every case holds.

## OpenSpec

- `devenv shell -- openspec instructions apply --change
  the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit
  --json` gives the state `all_done`: 39 tasks, each done.
- `devenv shell -- openspec validate
  the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit
  --strict` gives "Change ... is valid".

Each test that a task names passed in this run, or in the replayed run
of `bounded:test`, but the helper `helper::a_kits_test_that_blocks_its_thread`,
which is ignored and runs as the child of the three tests of
`children::past_limit` that block a kit's thread.

## The tasks against the work

| task | what holds it |
|---|---|
| 1.1 | `Cargo.toml` pins process-wrap 11, nix 0.31 and sysinfo 0.37 with the features the task names, and tokio with `process`, `signal` and `rt-multi-thread`. The feature `kit` takes `tokio/test-util`, and tempfile is the crate's own. `moon.yml` runs `lint`, `typecheck` and `test` with `--all-features`. |
| 2.1–2.5 | `src/tasks.rs`. The tests of the stop, the core and the clock run in `kit::run`; `runtime::runs_at_most_its_bound_of_core_calls` runs in `within_the_limit`, under `kit::LIMIT` on the system's clock. |
| 3.1–3.3 | `src/kit/mod.rs`: `run`, `Setup` (start, limit, `children`, `blocking`), `CHILDREN`, `BLOCKING`, `STORE`, and the kit's end raced against the same `past_limit` as the test. The tests are `tests::kit::{base,store,past_limit}`. |
| 4.1–4.3 | `src/wait.rs`: `watch` moves only through `send_if_modified` in the subscription's callback; at `BACKSTOP` `changed` returns and `until` reads the rows once with `read`, which moves no watch. The tests are `tests::wait::{changed,until}`. |
| 5.1–5.2, 5.15 | `src/children/{record,sweep}.rs`: `fate` and `of_another_parent` through the seam `Processes`. The tests are `tests::children::{record,sweep,owner}`. |
| 5.3–5.9 | `src/children/{mod,owner,direct}.rs`. The tests are `end_to_end`'s `children::{start,kit,end,limit,sweep,run,direct}`. |
| 5.10 | weir-bounded's `output_given` (input, `Option` limit, grace, the leader's pid) and its exports `taken` and `KILLED_FOR`. |
| 5.11 | `owner::own` drops `Held` once the leader is waited on, whose `Drop` sends `killpg(SIGKILL)` on the edge before the exit is given. `children::run::a_core_call_that_holds_the_whole_blocking_pool_gets_its_answer` runs with `blocking: 1`. |
| 5.12 | `Held` is made in `own_leader` before `spawn`; `start` holds `tasks.hold()` from before it reads the stop until `own_leader` returns. `children::start::a_child_whose_owner_task_drops_ends_with_its_whole_group` drops a runtime with its owner task. |
| 5.13 | `Children::output` and `given` use unnamed temporary files, read with `taken` after the owner's answer. `children::run::a_call_answers_though_a_process_that_left_its_group_keeps_its_output`. |
| 5.14 | `Direct::output` passes `call.limit` and `call.grace()` to `output_given`; `inherits_no_owner` takes `WEIR_RESIDENT_OWNER` out of a child's environment unless the call sets it. `children::direct::a_call_is_given_its_own_grace`. |
| 5.16–5.17 | `support::{ends,ended,pause,appears}`, the `SIGTERM` word of `end`'s tests, the one poll of `limit`'s test, `sweep`'s `recorded` at the leader's start time and `Left`'s `Drop`, and the helper's `alarm` at `kit::LIMIT`. No contract test yields in a loop. |
| 6.1–6.5 | `src/kit/{scripted,mod,watch}.rs`: `Ending::drop` stops the watch before the stop commands. The tests are `tests::kit::{scripted,past_limit}` and `end_to_end`'s `children::{teardown,past_limit}`. |
| 6.6 | `Kit::end` takes each stop command with `Live::next`, one `pop_front` as it runs it; `Ending::drop` runs each one left through `Live::stop_each`. `children::past_limit::each_stop_command_left_runs_after_one_that_hangs_at_the_limit`. |
| 6.7 | `src/kit/live.rs`: `Listed::list` puts each kit on the process's list at its start, and the kit's `Ending` leaves it once its end has run. `Watch::abandon` writes the limit on standard error, runs `live::end_each`, then exits 101. `children::past_limit::a_test_that_blocks_its_thread_ends_each_kit_of_its_process`. |
| 6.8 | `live::end_each` closes the list before it reads it, runs every kit's `stop_each`, then each kit's `kill_each` and its folder's removal; `Listed::list` on a closed list removes the kit's folder and parks its thread. `open_folder` makes `children/` with `create_dir`, never the state folder. The tests `children::past_limit::a_test_that_blocks_its_thread_ends_each_kit_that_starts_a_child_as_the_process_ends` and `children::start::a_state_folder_that_is_gone_takes_no_children` pass. The task is done as it is written; the finding above is of what it leaves open. |
| 7.1–7.2 | `src/lib.rs` and the `description` name the five parts with their claims; no module of the change names a tool; the owner task takes `Owned`, with no `allow` of clippy; the one `KILLED_FOR` is weir-bounded's. |

## The specs against the work

The four delta specs hold 33 requirements and 54 scenarios. Each
scenario has a test that passed in this run. 32 requirements have code
that does what they say. The one that does not, in full, is
resident-test-kit's "No kit starts a child that outlives a blocked
test's process", above.

- **resident-waits.** A wait moves only on a commit's callback; a read,
  another wait's read, and the minute move no watch. `changed` sleeps
  `BACKSTOP` from each call; `until` tests the fact before it waits. The
  scenarios are held by the six tests of `tests::wait::changed` and the
  four of `tests::wait::until`.
- **resident-children.** The tests hold each scenario with a real `sh`
  and its `sleep`: the group, the drop, the owner task dropped with no
  stop, the grace, what is left of a group killed at its leader's end,
  the record before the exec, the folder that takes no record, a state
  folder that is gone, where neither `Children::own` nor `Direct::new`
  takes it and no folder is made, the end at the stop, a start refused
  after it, the limit of 2, the sweep's three ends, a child of an
  earlier image, the call on the edge (with `git`, on a pool of one
  thread, and with a process that left the group keeping the output),
  and the process with no runtime (a dropped child, and a call with its
  own limit of 300 ms and grace of 10 s that answers `graced` with
  exit 0).
- **resident-tasks.** One tracker under one root token, scopes that stop
  alone and with their parent, a core call that holds the stop and
  passes its panic on, a runtime bound of 2 among four calls, and a
  clock moved 90 s on a paused tokio clock.
- **resident-test-kit.** The paused clock, the state folder that goes,
  the store for the drive `local`, the scripted call and the unscripted
  `git fetch`, a forgotten child killed at the kit's end, a panic that
  ends the child's group and keeps the test's own panic, a server in a
  session of its own stopped by its own command, two stop commands of
  which the first hangs, a grace that passes only when the test moves
  the clock, a child's limit of 1 s, a test's limit of 1 s and a kit's
  end held by a task that ignores its stop, a test that blocks its
  thread, the same test beside another kit, and the same test while a
  listed kit starts a child as a server's stop command runs and a kit
  starts then: the child's `sh` and `sleep` are killed, the server
  ends, the late kit writes no `late`, both listed folders are gone,
  and the process ends, failed, naming `1s`. No test starts a child in
  a listed kit while `end_each` kills that kit's groups.
