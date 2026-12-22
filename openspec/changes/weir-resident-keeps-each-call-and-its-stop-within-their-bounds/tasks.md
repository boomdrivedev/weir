# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. A test named here holds the scenario of that name
in the spec that its task names. Each check runs as written. A project's
`test-files` task passes what follows `--` to `cargo test -p <crate>`, so
`-- <name>` runs the tests whose path holds `<name>`; a run that finds no
test proves nothing, so read that it ran the ones named. Each doc that
rests on a claim names it, and no code, doc or test names a tool of the
family (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`). Each task also brings the docs of
the module that it changes up to what the code now does.

## 1. A group of calls in weir-bounded

- [x] 1.1 `crates/weir-bounded/src/group.rs` holds `grouped`, exported by `lib.rs`, as design decision 1 gives it, with tokio's features unchanged for the crate and `test-util` added to its dev-dependency alone. `src/tests/grouped.rs` holds the scenarios of `remote-limit`, on a paused clock: `three_calls_that_together_pass_the_limit`, `a_group_that_ends_within_its_limit`, `a_halt_during_a_group` and `a_group_begun_with_its_halt_set`. True when `devenv shell -- moon run bounded:test-files -- grouped` passes.

## 2. A child call's limit and halt

- [x] 2.1 `Call::new` takes the limit, `with_limit` goes, and each call in the crate, its kit and its tests names one, `kit::LIMIT` where a test has none of its own (design, decision 2). The owner task and the kit's watch take a limit past the clock's end without a panic. True when `devenv shell -- moon run resident:typecheck` passes.
- [x] 2.2 `Children::start` counts the wait for a place inside the limit, and fails with `TimedOut` where the limit passes first (design, decision 2). `tests/end_to_end/children/limit.rs` holds `a_start_that_finds_no_place_within_its_limit` and `a_wait_for_a_place_counts_inside_the_limit`, moving the kit's clock, and its test of a third child still passes. True when `devenv shell -- moon run resident:test-files -- --test end_to_end children::limit` passes.
- [x] 2.3 `Run::output`, `Children::output` and `Direct::output` take the caller's halt, and answer as the table of design decision 3 says; `Scripted` answers a set halt with no call kept. `tests/end_to_end/children/halt.rs`, a new module, holds `a_child_that_runs_past_its_limit`, `a_call_that_finds_no_place_within_its_limit`, `a_halt_during_a_residents_call`, `a_halt_during_a_call_of_a_process_with_no_runtime`, `a_halt_during_the_wait_for_a_place` and `a_call_begun_with_its_halt_set`, each halt set once its call has begun. True when `devenv shell -- moon run resident:test-files -- --test end_to_end children::halt` passes.
- [x] 2.4 `DirectChild` keeps its call's limit: `try_wait` asks and then kills past it, `wait` takes the halt, and `try_wait`, `wait` and `end` give `Exit` (design, decision 4). `tests/end_to_end/children/direct.rs` holds `a_wait_that_reaches_the_calls_limit`, `a_wait_that_is_halted` and `looks_past_the_calls_limit`, and its earlier tests read the new exit. True when `devenv shell -- moon run resident:test-files -- --test end_to_end children::direct` passes.
- [x] 2.5 The kit's watch holds each real child to the shorter of its call's limit and `kit::LIMIT`, and `Live::stop_each` gives its stop commands the same. `src/kit/watch.rs` gives that choice as one function, and `src/tests/kit.rs` holds `a_call_whose_limit_is_longer_than_the_kits` on it. True when `devenv shell -- moon run resident:test-files -- a_call_whose_limit_is_longer_than_the_kits` passes.

## 3. The stop of the tasks

- [x] 3.1 `Tasks::core` and `Tasks::core_caught` give their call a halt that follows the scope's stop token (design, decision 5), and each core call in the crate's tests takes it. `src/tests/tasks.rs` holds `a_core_call_that_waits_on_its_halt`, `a_stop_of_one_scope_halts_its_calls_alone` and `a_core_call_whose_caller_has_dropped` in a module `halted`. True when `devenv shell -- moon run resident:test-files -- tests::tasks::halted` passes.
- [x] 3.2 `Tasks::stop` takes its bound and answers `StillRunning`, whose count leaves out the halts' own tasks, and the kit's end waits through the crate-private `Tasks::ended` (design, decision 6). `src/tests/tasks.rs` holds `a_core_call_that_ignores_its_halt` and `a_task_that_ignores_its_stop` in the module `stop`, whose earlier tests give a bound. True when `devenv shell -- moon run resident:test-files -- tests::tasks::stop` passes.
- [x] 3.3 `tasks::runtime` gives `ResidentRuntime`, whose drop waits at most `DROPS_WITHIN` (design, decision 7). `src/tests/tasks.rs` holds `a_runtime_dropped_while_a_core_call_is_blocked` in the module `runtime`, which frees the call only after the drop returned, under the module's limit. True when `devenv shell -- moon run resident:test-files -- tests::tasks::runtime` passes.

## 4. The line as the stop begins

- [ ] 4.1 `Run::stop` writes the line and removes the mark, then stops the tasks within the bound, and answers both as `Stop` (design, decision 8). The docs of `run.rs` say that a stop goes through it and a restart in place through `Run::end`. `src/tests/run.rs` holds `stop_that_waits_on_a_task`, `stop_of_a_resident_killed_meanwhile` and `stop_with_a_log_that_does_not_take_the_line`. True when `devenv shell -- moon run resident:test-files -- tests::run::stop` passes.

## 5. The take of a ledger's head

- [ ] 5.1 The kit's fake cloud has `hold_snapshot_ask`, which takes the snapshot ask, keeps it among `gets` and never answers it (design, decision 9). True when `devenv shell -- moon run resident:lint` passes.
- [ ] 5.2 `ledger_head::take` runs as one group through `take_within`, with `HeadError::AtLimit`, and its wait for the copy is the shorter of the tool's bound and what is left (design, decision 9). `src/tests/ledger_head.rs` holds `a_snapshot_ask_that_is_never_answered`, `a_store_shut_during_a_take`, which shuts the store once `gets` holds the ask, and `a_bound_longer_than_what_is_left_of_the_limit`, and its earlier tests of a take still pass. True when `devenv shell -- moon run resident:test-files -- tests::ledger_head` passes.

## 6. The key's read

- [ ] 6.1 `crates/weir-attach/src/runs.rs` holds `StoreRun`, `StoreEnd` and `Runs`; `KeyStore::read` is awaited with a halt; `Keychain::keys` and `SystemdCreds::keys` give the stores of host keys, with `KEY_READ_FOR` on each run; `credential_store`, `credential_store_for`, `key_of`, `key_for_attach` and `socket_upgrade` are async and take what design decision 10 gives; and `KeyError` has `Stopped` and `Halted`. The tests take a `Runs` of their own in `src/tests/runs.rs`, which runs the program and answers from a script. The crate's own tests and `tests/cloud.rs` build on it. weir-resident builds again at 6.4. True when `devenv shell -- moon run attach:typecheck` passes.
- [ ] 6.2 The scenarios of `host-key` that keep and read a key still pass on both stores, with `no_key_kept_under_a_name`, `a_credential_that_is_no_key` and `an_old_or_missing_systemd`, and `src/tests/systemd.rs` holds `a_run_that_prints_more_than_a_key`. True when `devenv shell -- moon run attach:test-files -- tests::systemd` and `devenv shell -- moon run attach:test-files -- tests::keychain` pass.
- [ ] 6.3 `src/tests/tokens.rs` holds `a_halted_key_read_sends_nothing` and `a_key_read_past_its_limit_passes`: with a scripted `Runs` that answers halted, then stopped at its limit, no connection reaches the Worker, the first fails with weir-bounded's words for a halted call, and `is_tried_again` is true of the second, which names the run and `10s`. True when `devenv shell -- moon run attach:test-files -- key_read` passes.
- [ ] 6.4 `Children` is a `weir_attach::Runs`, with no place taken and its output read from a pipe into memory that is wiped (design, decision 11). `zeroize` joins the crate's dependencies with its reason, and `src/sync.rs`, `src/tests/` and `tests/cloud.rs` take the awaited key store. True when `devenv shell -- moon run resident:typecheck` passes.
- [ ] 6.5 `tests/end_to_end/children/key.rs`, a new module, reads a key through the kit's children from a script that stands in for `systemd-creds`, in the test's own folder. It holds `a_key_read_through_a_residents_children`, `a_client_answered_while_the_keys_read_hangs`, `a_read_that_never_ends`, which moves the kit's clock 10 seconds, `a_halt_during_a_read`, through `sync_token` to a listener that counts its connections, `a_read_begun_with_its_halt_set`, `a_key_read_while_every_place_is_taken` and `a_keys_output_is_a_pipe`, whose script says what its standard output is. True when `devenv shell -- moon run resident:test-files -- --test end_to_end children::key` passes.

## 7. The crates' own words

- [ ] 7.1 The crate docs in `crates/weir-resident/src/lib.rs` and `crates/weir-attach/src/lib.rs`, and the `description` of each of the three crates' `Cargo.toml` where it no longer holds, say that a child call has a limit and takes a halt, that a stop has a bound and writes its line first, that a take runs as one group, and that the host's key is read through the caller's child call. True when `devenv shell -- moon run root:lint-toml` passes.

## Workflow follow-up

- The verify stage runs the gate's layers once, after every task is done.
- Archive the change with `openspec archive`, so that the seven specs hold
  its requirements.
