# Verify: weir-attach-gives-each-tool-its-drives-registry

The work on `change/weir-attach-gives-each-tool-its-drives-registry` at
`0fe1604de`, against `bolt/weir-attach-is-every-tools-one-sign-in` at
`9e12569a5`. The checks pass and the work meets every requirement and
scenario.

## The checks

`sluice exec bolt/weir-attach-is-every-tools-one-sign-in`, run once in the
place at `0fe1604de`, with no command after it: **passed**, exit 0. 17 tasks
passed, all 17 replayed from the cache. They are the format, lint and test
of `attach`, `resident`, `ledger` and `weir`, and `root:format`,
`root:lint-licenses`, `root:lint-toml`, `root:lint-yaml` and
`root:openspec`. `attach:test` passed 359 tests and `resident:test` 379 of
the crate's own.

Left out, as they run only in the pool, `forge`: `weir:dist-x86_64-linux`,
`weir:dist-aarch64-linux` and `weir:dist-aarch64-darwin`. The tests that
need the cloud in its local stage are ignored in these tasks, as `cloud.sh`
runs them, so nothing here was held against a live cloud.

## OpenSpec

- `openspec instructions apply --change <this change> --json`: 6 of 6 tasks
  done, state `all_done`.
- `openspec validate <this change> --strict`: valid.

## Requirements and scenarios

Each was held against the code and its test by reading both. Each test
named passed in the run above.

### host-sync-tokens, in `crates/weir-attach/src/tests/tokens.rs`

| Requirement | Scenario | Held by |
|---|---|---|
| A sync token keeps the registry that its answer names | A token whose answer names a registry | `a_token_whose_answer_names_a_registry` |
| | A registry that is not the hosted one | `a_registry_that_is_not_the_hosted_one` |
| | A token whose answer names no registry | `a_token_whose_answer_names_no_registry` |
| | A registry of another form | `a_registry_of_another_form` |
| A held token gives its registry back | A held token with a registry, not due | `a_held_token_with_a_registry_not_due` |
| | A registry changed at the renewal | `a_registry_changed_at_the_renewal` |

### store-sync, in `crates/weir-resident/src/tests/registry.rs`

| Requirement | Scenario | Held by |
|---|---|---|
| An open store gives its drive's registry | The registry of the token held | `the_registry_of_the_token_held` |
| | The registry of the next token | `the_registry_of_the_next_token` |
| | A cloud that names no registry | `a_cloud_that_names_no_registry` |
| A store with no backend gives no registry | The registry of a store with no backend | `the_registry_of_a_store_with_no_backend` |
| A registry whose token cannot be had fails in words | A registry's ask that the cloud refuses | `a_registrys_ask_that_the_cloud_refuses` |
| | A registry's ask after a connection's refusal | `a_registrys_ask_after_a_connections_refusal` |
| | A registry's ask that reaches no cloud | `a_registrys_ask_that_reaches_no_cloud` |
| An ask for the registry ends at its bound and at the shut | A token source that never answers | `a_token_source_that_never_answers` |
| | A store shut during the registry's ask | `a_store_shut_during_the_registrys_ask` |
| | The registry of a shut store | `the_registry_of_a_shut_store` |

`no_failure_holds_a_part_of_the_token` holds that no failure's words or
debug form show a part of the token.

## Notes

None of these keeps the change from its archive.

- `src/tests/sync.rs` of weir-resident changes only in the visibility of its
  helpers, which the new tests use. No test in it changes, as task 2.1 asks.
- A store with no backend that is also shut answers that it has no backend,
  not that it is shut. The specs name no order between the two, and neither
  answer asks for a token.
