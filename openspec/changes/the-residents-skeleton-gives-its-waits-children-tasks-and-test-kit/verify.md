# Verify

The verify stage's report on
`change/the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit`
at `5acb1a0`, against this change, after the fixes of round 2 of its
review. The work holds, and the change is ready to archive.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`) ran once, on the
branch as it stood, and exited 0: 77 tasks completed in 9 s.

- 70 tasks were replayed from `.moon/cache/outputs`, because a run that
  passed on this host had the same inputs: among them
  `resident:typecheck`, each task of `bounded`, `root:specs`,
  `root:changes-cases`, `root:hooks` and each lint of the root.
- 7 tasks ran: `resident:format`, `resident:lint`, `resident:test`,
  `root:install`, `root:toolchain`, `root:format` and `root:changes`.
- `resident:test` ran with `--all-features`. The unit tests: 72 passed.
  The contract tests of `end_to_end`: 27 passed, and 2 were ignored, the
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
  --json` gives the state `all_done`: 38 tasks, each done.
- `devenv shell -- openspec validate
  the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit
  --strict` gives "Change ... is valid".

Each test that a task names passed in this run, or in the replayed run
of `bounded:test`, but the helper `helper::a_kits_test_that_blocks_its_thread`,
which is ignored and runs as the child of
`children::past_limit::a_test_that_blocks_its_thread_fails_at_its_limit`
and of `children::past_limit::a_test_that_blocks_its_thread_ends_each_kit_of_its_process`.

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
| 5.16 | `support::{ends,ended}`, the `SIGTERM` word of `end`'s tests, the one poll of `limit`'s test, `sweep`'s `recorded` at the leader's start time and `Left`'s `Drop`, and the helper's `alarm` at `kit::LIMIT`. |
| 5.17 | `support::pause` sleeps 10 ms on the blocking pool between two looks of `ends` and of the wait for a dropped child's record; `ended` sleeps its thread 10 ms between looks; no contract test yields in a loop. `Left::ended` forgets the group once its test has seen it end, after `ends(leader)` and `ends(sleep)` in both tests of the sweep. The specs' scenarios of what is left of a group say that `sleep` is killed. |
| 6.1–6.5 | `src/kit/{scripted,mod,watch}.rs`: `Ending::drop` stops the watch before the stop commands. The tests are `tests::kit::{scripted,past_limit}` and `end_to_end`'s `children::{teardown,past_limit}`. |
| 6.6 | `Kit::end` takes each stop command with `Live::next`, one `pop_front` as it runs it; `Ending::drop` runs each one left through `Live::stop_each`. `children::past_limit::each_stop_command_left_runs_after_one_that_hangs_at_the_limit` fails at `1s` while `sleep 600` hangs, and the second stop command's mark is written. |
| 6.7 | `src/kit/live.rs`: `Listed::list` puts each kit on the process's list at its start, and the kit's `Ending` leaves it once its end has run. `Watch::abandon` writes the limit on standard error, runs `live::end_each`, which runs each kit's stop commands left, kills its recorded groups and removes its folder, then exits 101. `children::past_limit::a_test_that_blocks_its_thread_ends_each_kit_of_its_process` finds the other kit's server ended, its `sh` and `sleep` ended, and both folders gone. |
| 7.1–7.2 | `src/lib.rs` and the `description` name the five parts with their claims; no module of the change names a tool; the owner task takes `Owned`, with no `allow` of clippy; the one `KILLED_FOR` is weir-bounded's. |

## The specs against the work

Each of the 32 requirements of the four delta specs has code that does
what it says, and each of its 52 scenarios has a test that passed in
this run:

- **resident-waits.** A wait moves only on a commit's callback; a read,
  another wait's read, and the minute move no watch. `changed` sleeps
  `BACKSTOP` from each call; `until` tests the fact before it waits. The
  scenarios are held by the six tests of `tests::wait::changed` and the
  four of `tests::wait::until`.
- **resident-children.** The tests hold each scenario with a real `sh`
  and its `sleep`: the group, the drop, the owner task dropped with no
  stop, the grace, what is left of a group killed at its leader's end,
  the record before the exec, the folder that takes no record, the end
  at the stop, a start refused after it, the limit of 2, the sweep's
  three ends, a child of an earlier image, the call on the edge (with
  `git`, on a pool of one thread, and with a process that left the group
  keeping the output), and the process with no runtime (a dropped child,
  and a call with its own limit of 300 ms and grace of 10 s that answers
  `graced` with exit 0).
- **resident-tasks.** One tracker under one root token, scopes that stop
  alone and with their parent, a core call that holds the stop and
  passes its panic on, a runtime bound of 2 among four calls, and a
  clock moved 90 s on a paused tokio clock.
- **resident-test-kit.** The paused clock, the state folder that goes,
  the store for the drive `local`, the scripted call and the unscripted
  `git fetch`, a forgotten child killed at the kit's end, a panic that
  ends the child's group and keeps the test's own panic, a server in a
  session of its own stopped by its own command, two stop commands of
  which the first hangs, where the test fails at `1s` and the second
  runs, a grace that passes only when the test moves the clock, a
  child's limit of 1 s that names `sleeper` and `1s`, a test's limit of
  1 s and a kit's end held by a task that ignores its stop, each failing
  with `1s` and the folder gone, a test that blocks its thread, whose
  process ends failed, naming `1s`, and the same test beside another
  kit, whose server is stopped by its own command, whose `sh` and
  `sleep` are killed, and whose folder goes with the blocked kit's.

## A note that blocks nothing

The test of a child of an earlier image ends the child at the resident's
stop. No test has that child end by itself. That end takes the same
owner path (`Why::Itself`, then `forget`) as a child that this image
started, which `what_is_left_of_a_group_ends_with_its_leader` holds.
