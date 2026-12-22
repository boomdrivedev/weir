# Verify: weir-resident-keeps-each-call-and-its-stop-within-their-bounds

The work on
`change/weir-resident-keeps-each-call-and-its-stop-within-their-bounds` at
`e791ee19`, against `bolt/each-residents-waits-keep-its-bounds` at
`026c594f`, which is the branch's merge base. The work holds, and the
change is fit to archive.

## The checks

`sluice exec bolt/each-residents-waits-keep-its-bounds`, run once in the
place at `e791ee19`, with no command after it: **passed**, 87 tasks, their
results recorded under their keys for `e791ee1`. It left out
`weir:dist-x86_64-linux` and `weir:dist-aarch64-linux`, which run only in
the pool, `forge`. The run holds each affected crate's tests, so each test
named below ran in it and passed. Among them: `bounded:test` 35 passed,
`attach:test` 299, `resident:test` 282 unit and 53 end-to-end.

Six tests are ignored there, as they need the cloud in its local stage and
`cloud.sh` runs them: five in `crates/weir-attach/tests/cloud.rs` and one in
`crates/weir-resident/tests/cloud.rs`. The change moves both files to the
awaited key store. They compile and lint, and were not run here.

## OpenSpec

- `openspec instructions apply --change <this change> --json`: state
  `all_done`, 18 of 18 tasks done.
- `openspec validate <this change> --strict`: valid.
- `root:changes`, in the gate, archives each open change to specs that are
  valid: passed.

## Requirements and scenarios

### remote-limit

Tests in `crates/weir-bounded/src/tests/grouped.rs`; the work is `grouped`
in `src/group.rs`, which polls the halt, then the calls, then the limit's
future, and starts no timer.

| Requirement | Scenario | Held by |
|---|---|---|
| A group of calls runs to one limit | Three calls that together pass the limit | `three_calls_that_together_pass_the_limit` |
| | A group that ends within its limit | `a_group_that_ends_within_its_limit` |
| | A halt during a group | `a_halt_during_a_group` |
| | A group begun with its halt set | `a_group_begun_with_its_halt_set` |

### resident-children

Tests in `crates/weir-resident/tests/end_to_end/children/`; the work is
`src/children/`.

| Requirement | Scenario | Held by |
|---|---|---|
| Each child call has a limit: `Call::new` takes it, and `with_limit` is gone | A child that runs past its limit | `halt::a_child_that_runs_past_its_limit` |
| | A call that finds no place within its limit | `halt::a_call_that_finds_no_place_within_its_limit` |
| | A start that finds no place within its limit | `limit::a_start_that_finds_no_place_within_its_limit` |
| | A wait for a place counts inside the limit | `limit::a_wait_for_a_place_counts_inside_the_limit` |
| A call run to its end ends at its caller's halt: `Run::output` takes it in all three forms | A halt during a resident's call | `halt::a_halt_during_a_residents_call` |
| | A halt during a call of a process with no runtime | `halt::a_halt_during_a_call_of_a_process_with_no_runtime` |
| | A halt during the wait for a place | `halt::a_halt_during_the_wait_for_a_place` |
| | A call begun with its halt set | `halt::a_call_begun_with_its_halt_set`, over `Children`, `Direct` and `Scripted` |
| A wait of a process with no runtime ends at the call's limit | A wait that reaches the call's limit | `direct::a_wait_that_reaches_the_calls_limit` |
| | A wait that is halted | `direct::a_wait_that_is_halted` |
| The run of a credential's read takes no place: `Place::Beside` | A key read while every place is taken | `key::a_key_read_while_every_place_is_taken` |
| The tool's limit holds its children | A third child under a limit of two | `limit::a_third_child_waits_for_one_of_two_to_end` |
| A process with no runtime starts its children the same way | A child of a process with no runtime | `direct::a_dropped_child_ends_with_its_group` |
| | A call with a grace of its own | `direct::a_call_is_given_its_own_grace` |
| A process with no runtime looks at its child with no wait | A look before and after the leader ends | `direct::a_look_before_and_after_the_leader_ends` |
| | Looks past the call's limit | `direct::looks_past_the_calls_limit` |

### resident-tasks

Tests in `crates/weir-resident/src/tests/tasks.rs`; the work is
`src/tasks.rs`.

| Requirement | Scenario | Held by |
|---|---|---|
| A stop waits at most its bound | A core call that ignores its halt | `stop::a_core_call_that_ignores_its_halt` |
| | A task that ignores its stop | `stop::a_task_that_ignores_its_stop` |
| A core call is given the stop's halt | A core call that waits on its halt | `halted::a_core_call_that_waits_on_its_halt` |
| | A stop of one scope | `halted::a_stop_of_one_scope_halts_its_calls_alone` |
| | A core call whose caller has dropped | `halted::a_core_call_whose_caller_has_dropped` |
| The runtime's drop waits for no blocked call: `ResidentRuntime`, `DROPS_WITHIN` of 1 second | A runtime dropped while a core call is blocked | `runtime::a_runtime_dropped_while_a_core_call_is_blocked` |
| Each task runs under its one stop | A stop with three tasks | `stop::ends_every_task_and_waits_for_each` |
| A core call runs on the blocking pool under the tracker | A core call and a stop | `core::holds_the_stop_until_it_answers` |
| | A core call that panics | `core::a_panic_reaches_the_caller` |
| A caught core call gives its panic back as words | Panics with words | `core_caught::gives_a_panic_back_as_its_words_and_the_next_call_runs` |
| | Panics with no words | `core_caught::says_where_a_panic_had_no_words` |
| | A caught core call and a stop | `core_caught::holds_the_stop_until_it_answers` |

### resident-ends

Tests in `crates/weir-resident/src/tests/run.rs`; the work is `Run::stop`,
which calls `Run::end` and then `Tasks::stop`, whatever the end answered.

| Scenario | Held by |
|---|---|
| A stop that waits on a task | `stop_that_waits_on_a_task`, whose task also reads the log as its token is cancelled and finds the line there |
| A resident killed during its stop | `stop_of_a_resident_killed_meanwhile`, which stands for the kill by aborting the stop's task |
| A log that does not take the line | `stop_with_a_log_that_does_not_take_the_line` |

### resident-test-kit

| Scenario | Held by |
|---|---|
| A real child that never ends | `children::past_limit::a_child_that_never_ends_fails_its_test_at_its_limit` |
| A call whose limit is longer than the kit's | `held_to` in `src/kit/watch.rs`; `tests::kit::a_call_whose_limit_is_longer_than_the_kits` |

### ledger-heads

Tests in `crates/weir-resident/src/tests/ledger_head.rs`; the work is
`take_within`, whose three calls run in one `grouped` and whose wait for the
copy is the shorter of the tool's bound and what is left.

| Requirement | Scenario | Held by |
|---|---|---|
| A take of a head runs as one group | A snapshot ask that is never answered | `a_snapshot_ask_that_is_never_answered` |
| | A store shut during a take | `a_store_shut_during_a_take` |
| A take waits for the copy to hold the head's events | A copy that catches up | `a_copy_that_catches_up` |
| | A copy that stays behind | `a_copy_that_stays_behind` |
| | A bound longer than what is left of the limit | `a_bound_longer_than_what_is_left_of_the_limit` |

### host-key

`key::` tests are in `crates/weir-resident/tests/end_to_end/children/`, the
rest in `crates/weir-attach/src/tests/`. The work is `src/runs.rs`,
`KeychainKeys` and `SystemdKeys` in weir-attach, and `src/children/key.rs`
in weir-resident.

| Requirement | Scenario | Held by |
|---|---|---|
| The key is read through the caller's child call | A client answered while the key's read hangs | `key::a_client_answered_while_the_keys_read_hangs` |
| | A key read through a resident's children | `key::a_key_read_through_a_residents_children` |
| A read ends at its limit or its caller's halt: `KEY_READ_FOR`, 10 seconds | A read that never ends | `key::a_read_that_never_ends`; `tokens::a_key_read_past_its_limit_passes` |
| | A halt during a read | `key::a_halt_during_a_read`; `tokens::a_halted_key_read_sends_nothing` |
| | A read begun with its halt set | `key::a_read_begun_with_its_halt_set` |
| The key that a read gives lies in no file | A key's output through a resident's children | `key::a_keys_output_is_a_pipe` |
| | A run that prints more than a key | `systemd::a_run_that_prints_more_than_a_key` |
| On macOS, through /usr/bin/security alone | A key kept and read back | `keychain::a_key_kept_and_read_back` |
| | No key kept under a name | `keychain::no_key_kept_under_a_name` |
| | The key on no command line | `keychain::the_key_on_no_command_line` |
| On Linux, a credential that systemd-creds encrypts | A key kept and read back | `systemd::a_key_kept_and_read_back` |
| | The credential's name and place | `systemd::the_credentials_name_and_place` |
| | The key on no command line and in no clear file | `systemd::the_key_on_no_command_line_and_in_no_clear_file` |
| | No key kept under a name | `systemd::no_key_kept_under_a_name` |
| | A credential that is no key | `systemd::a_credential_that_is_no_key` |

The Linux scenarios run a script in place of `systemd-creds`, on any host,
as they did before. No run of the real `systemd-creds` is part of this
check.

## Beside the tasks

- `socket_upgrade` gives a halted key read as `CallError::Key` with
  `KeyError::Halted`, where the token calls and the follow's read give
  `Failure::Halted`. It sends nothing and `Call` has no form for it. The
  failure is still said to pass, as a halted call's is.
- The crate docs of weir-resident and weir-attach, and the `description` of
  each of the three crates, say what task 7.1 asks.
- `the_crate_starts_no_runtime` still passes in weir-attach, and
  weir-bounded takes tokio's `sync` alone outside its dev-dependencies.
- No code, doc or test of the change names a tool of the family; the
  crates' `names` and `sources` tests pass.
