# Verification

The work meets the change. Its head was `a5d0f8408`, against `bolt/weir-next`.

## The checks

`sluice exec bolt/weir-next`, run once with no command after it, passed: 87 tasks, recorded for `a5d0f84`. No test failed.

## OpenSpec

- `openspec instructions apply --change weir-builds-each-checker-of-an-events-form-once --json` reads the state `all_done`, with all 16 tasks done.
- `openspec validate weir-builds-each-checker-of-an-events-form-once --strict` says that the change is valid.

## The requirements

Each test below ran and passed in the run above.

| Capability | Scenario | Test |
|---|---|---|
| `instance-check` | One checker, many values | `one_checker_many_values` |
| `instance-check` | A checker of no file | `a_checker_of_no_file` |
| `instance-check` | A checker of a file that is not JSON | `a_checker_of_a_file_that_is_not_json` |
| `instance-check` | The same words both ways | `the_same_words_both_ways` |
| `instance-check` | Any value | `any_value_is_answered_alike` |
| `schema-generation` | The test schema's instances, by built checkers | `built_checkers_answer_as_the_check` |
| `schema-generation` | A checker of a name of no event | `a_checker_of_a_name_of_no_event` |
| `schema-generation` | Both ways alike | `held_checkers_answer_alike` |
| `schema-generation` | No checker built by the event | `one_checker_for_a_hundred_reads` |
| `tool-stores` | The test store as the cloud speaks it | `the_test_store_as_the_cloud_speaks_it` |
| `tool-stores` | A thousand events of three kinds, read twice | `a_thousand_events_build_three_checkers` |
| `tool-stores` | Two open stores | `two_open_stores` |
| `tool-stores` | A first use by many threads | `a_first_use_by_many_threads` |
| `tool-stores` | A name of no event | `checkers::a_name_of_no_event` |
| `tool-stores` | A refusal at the commit | `a_refusal_at_the_commit` |
| `ledger-read` | A copy of many entries | `a_copy_of_many_entries_builds_two_checkers` |
| `ledger-read` | A fold that refuses an entry | `a_fold_names_the_refused_entry` |

What the requirements say beyond their scenarios, read in the code:

- weir-instance holds no static and no implementation of `Checkers`. Its free `check`, `read` and `write` each build a `Checker` and call its method, so both ways have one body.
- The generated Rust holds no static, by `no_static_in_the_generated_rust`. A schema of calls gains no new call, by `only_a_stores_rust_builds_a_checker`, and `crates/weir-attach` does not differ from the bolt.
- `OpenStore::fits` and `OpenStore::takes` both use the store's own `HeldCheckers`, which builds under its lock and holds nothing for a refused name. `OpenStore::checkers` gives it to the tool.
- `Ledger::read` and `Teams::fold` each make a `HeldCheckers` over weir's generated builder and let it go at their end. A fold's count is held by `a_fold_of_many_entries_builds_two_checkers`.

## Not run here

The times in the design's decision 7 are the apply stage's figures. Their test is ignored in the gate, and this stage did not run it again.
