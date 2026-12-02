# Verify

The verify stage's report on
`change/the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit`
at `6f2aaa0`, against this change. The work holds, and the change is
ready to archive.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`) ran once, on the
branch as it stood, and exited 0: 77 tasks completed in 5 m 38 s.

- 6 tasks were replayed from `.moon/cache/outputs`, because a run that
  passed on this host had the same inputs: `resident:lint` and the five
  tasks of `schema-effect`.
- `resident:typecheck` and `resident:test` ran with `--all-features`. The
  unit tests: 66 passed. The contract tests of `end_to_end`: 21 passed,
  and 1 was ignored, the helper `helper::a_server_in_a_session_of_its_own`,
  which the teardown's test runs as its server. The test binary `cloud`: 1
  was ignored, which is the proof against the cloud that no gate runs.
- `root:specs` read every spec strictly. `root:changes` found 1 open
  change, valid under `openspec validate --strict`, and it archives to
  specs that are valid. `root:changes-cases`: every case holds.
- Each other crate's format, lint, typecheck and tests passed.

## OpenSpec

- `devenv shell -- openspec instructions apply --change
  the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit
  --json` gives the state `all_done`: 23 tasks, 23 complete, 0 remaining.
- `devenv shell -- openspec validate
  the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit
  --strict` gives "Change ... is valid".

## The tasks against the work

| task | what holds it |
|---|---|
| 1.1 | `Cargo.toml` pins process-wrap 11 (`tokio1`, `std`, `process-group`, `kill-on-drop`), nix 0.31 (`signal`, `process`, `fs`), sysinfo 0.37 (`system`), and tokio with `process`, `signal` and `rt-multi-thread`. The feature `kit` takes `tokio/test-util` and tempfile. `moon.yml` runs `lint`, `typecheck` and `test` with `--all-features`. |
| 2.1–2.4 | `src/tasks.rs`: `Tasks` (`scope`, `spawn`, `core`, `stop`), `runtime(blocking)` and `Clock`. The tests are `tests::tasks::{stop,core,runtime,clock}`. |
| 3.1–3.2 | `src/kit/mod.rs`: `run`, `Setup::default()` (`2026-01-01T00:00:00Z`, `LIMIT` of 10 minutes) and `Kit::store`. The tests are `tests::kit::{base,store}`. |
| 4.1–4.2 | `src/wait.rs`: `OpenStore::watch`, `Watch::{seen, changed, until}` and `BACKSTOP`. The tests are `tests::wait::{changed,until}`. |
| 5.1–5.2 | `src/children/record.rs` and `src/children/sweep.rs` (`fate` through the seam `Processes`). The tests are `tests::children::{record,sweep}`. |
| 5.3–5.9 | `src/children/{mod,owner,direct}.rs`. The tests are `end_to_end`'s `children::{start,kit,end,limit,sweep,run,direct}`. |
| 6.1–6.4 | `src/kit/{scripted,mod,watch}.rs`. The tests are `tests::kit::{scripted,past_limit}` and `end_to_end`'s `children::{teardown,past_limit}`. |
| 7.1 | `src/lib.rs` and the `description` in `Cargo.toml` name the store, the wait, the children, the tasks and the kit, each with its claim. No new module's document names a tool. |

## The specs against the work

Each requirement of the four delta specs has code that does what it says,
and each scenario has a test:

- **resident-waits.** A wait keeps its own `watch`. It moves only on
  `send_if_modified` from the subscription of the thing's query, so a read
  never wakes it, and another wait's read at its minute moves only that
  other wait's `watch`. `changed` sleeps `BACKSTOP` from each call, so a
  commit starts the minute again. `until` tests the fact before it waits,
  so it starts no timer where the fact holds. The scenarios are held by
  `wakes_on_a_commit_about_its_thing`,
  `sleeps_through_a_commit_about_another_thing`,
  `sleeps_through_reads_with_no_commit`,
  `sleeps_through_another_waits_read`, `wakes_sixty_times_in_an_idle_hour`,
  `wakes_at_once_for_a_commit_after_seen` and the four `until` tests.
- **resident-children.** The tests hold each of these for a real `sh`
  and its `sleep`: the group, the drop, the grace (the default is
  weir-bounded's `GRACE`, 2 s), what is left of a group, the record before
  the exec (a folder that cannot be written refuses the start), the end at
  the stop, a start refused after the stop, the limit of 2, the sweep, a
  child of an earlier image, the call on the edge, and the process with no
  runtime. The sweep's three choices for a record of another owner (kill,
  remove with no signal, leave) are held as units, with a fake of the seam
  over sysinfo, as task 5.2 names.
- **resident-tasks.** The tests hold one tracker under one root token,
  scopes that stop alone and with their parent, a core call that holds the
  stop and passes its panic on, a runtime bound of 2 among four calls, and
  a clock moved 90 s on a paused tokio clock.
- **resident-test-kit.** The tests hold the paused clock, the state folder
  that goes, the store for the drive `local` with `Backend::None`, the
  scripted call (no `children/` folder is made, and an unscripted call
  names `git fetch`), a forgotten child ended at the kit's end, a panic
  that ends the child's group and keeps the test's own panic, a server in
  a session of its own stopped by its own command, a grace that passes
  only when the test moves the clock, a child's limit of 1 s on the
  system's clock that names `sleeper` and `1s`, and a test's limit of 1 s
  that fails naming `1s`, with its folder gone.

## Notes that block nothing

- The test of a child of an earlier image ends the child at the
  resident's stop. No test has the child end by itself. That end takes the
  same owner path (`Why::Itself`, then `forget`) as a child that this image
  started, which `what_is_left_of_a_group_ends_with_its_leader` holds.
- In the sweep, a record that names this process as its owner, whose pid
  `waitpid` answers with an error (it is not this process's child), is
  left as it is. The specs have no scenario for this case.
