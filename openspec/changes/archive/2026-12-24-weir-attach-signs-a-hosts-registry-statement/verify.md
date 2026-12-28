# Verify: weir-attach-signs-a-hosts-registry-statement

The work on `change/weir-attach-signs-a-hosts-registry-statement` at
`af039bf82`, against `bolt/weir-attach-is-every-tools-one-sign-in` at
`cf97e8a0b`. The checks pass and the work meets every requirement and
scenario.

## The checks

`sluice exec bolt/weir-attach-is-every-tools-one-sign-in`, run once in the
place at `af039bf82`, with no command after it: **passed**, exit 0. 17 tasks
passed, all 17 replayed from the cache. They are the format, lint and test
of `attach`, `resident`, `ledger` and `weir`, and `root:format`,
`root:lint-licenses`, `root:lint-toml`, `root:lint-yaml` and
`root:openspec`. `attach:test` passed 367 tests and `resident:test` 385 of
the crate's own.

Left out, as they run only in the pool, `forge`: `weir:dist-x86_64-linux`,
`weir:dist-aarch64-linux` and `weir:dist-aarch64-darwin`. Thirteen tests of
`attach:test` and `resident:test` are ignored in these tasks, none of them
this change's. Nothing here was held against a live cloud.

## OpenSpec

- `openspec instructions apply --change <this change> --json`: 9 of 9 tasks
  done, state `all_done`.
- `openspec validate <this change> --strict`: valid.

## Requirements and scenarios

Each was held against the code and its test by reading both. Each test
named passed in the run above. The first requirement's tests are in
`crates/weir-attach/src/tests/statement.rs`, the next three's in
`crates/weir-attach/src/tests/registry_statement.rs`, and the last three's
in `crates/weir-resident/src/tests/registry_statement.rs`.

| Requirement | Scenario | Held by |
|---|---|---|
| A registry statement is the key's signature of the origin and the time | A registry statement's bytes | `a_registry_statements_bytes` |
| | Another origin, time or word | `another_origin_time_or_word` |
| A registry statement is for the origin that its caller names | An origin that is not the file's | `an_origin_that_is_not_the_files` |
| | A host attached to two accounts | `a_host_attached_to_two_accounts` |
| A registry statement is refused where the host has no key for the file | A host that is not attached | `a_host_that_is_not_attached` |
| | No key kept, and another host's key | `no_key_kept_and_another_hosts_key` |
| No word of a registry statement holds its credential | A registry statement's debug form | `a_registry_statements_debug_form` |
| | A refused ask's error | `a_refused_asks_error` |
| A resident gives the registry statement to the program that asks on its socket | An ask on a tool's socket | `an_ask_on_a_tools_socket` |
| | An ask of a resident on a host not attached | `an_ask_of_a_resident_on_a_host_not_attached` |
| A resident's registry statement is signed at the time of its ask | Two asks | `two_asks` |
| | The system's time | `the_systems_time` |
| An ask for a registry statement ends at its caller's halt | A halt while the key is read | `a_halt_while_the_key_is_read` |
| | Another task during the read | `another_task_during_the_read` |

The `names` tests of both crates passed, and the new modules and their
tests name no tool of the family.
