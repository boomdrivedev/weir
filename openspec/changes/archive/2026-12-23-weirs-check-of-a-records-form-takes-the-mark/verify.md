# Verify: weirs-check-of-a-records-form-takes-the-mark

The work on `change/weirs-check-of-a-records-form-takes-the-mark` at
`032f44d4`, against `bolt/a-record-can-be-marked-safe-to-skip` at
`98e8beb7`. The checks pass and the work meets every requirement and
scenario.

## The checks

`sluice exec bolt/a-record-can-be-marked-safe-to-skip`, run once in the
place at `032f44d4`, with no command after it: **passed**, exit 0, 26
tasks. sluice ran `schema-effect:bundle` and `schema-effect:typecheck`
again itself, within that run, since moon replayed them with no result
that sluice had recorded.

`weir:dist-x86_64-linux`, `weir:dist-aarch64-linux` and
`weir:dist-aarch64-darwin` were left out, as they run only in the pool,
`forge`.

## OpenSpec

- `openspec instructions apply --change <this change> --json`: 16 of 16
  tasks done, state `all_done`.
- `openspec validate <this change> --strict`: valid.

## Requirements and scenarios

Each was held against the code and its test by reading both, and each
test named passed in the run above. Tests are in
`crates/weir-schema/src/tests/` unless a row says otherwise. `sets.rs`
and `livestore.rs` are in `crates/weir-schema/tests/`.

### store-schema

| Requirement | Scenario | Held by |
|---|---|---|
| An event's file can mark the event skippable | An event marked skippable | `skippable::an_event_marked_skippable` |
| | An event with no mark | `skippable::an_event_with_no_mark` |
| | A mark that is not true | `skippable::a_mark_that_is_not_true` |
| | One name marked in one version alone | `skippable::one_name_marked_in_one_version_alone` |
| A file uses only the keywords both sides write | A keyword outside the set | `keywords::a_keyword_outside_the_set` |
| | A mark beneath the root | `skippable::a_mark_beneath_the_root` |
| | A mark in the shared definitions | `skippable::a_mark_in_the_shared_definitions` |
| A copy is compared by its shape | The store's own notes and permission | `records::the_stores_own_notes_and_permission` |
| | A definition given in place | `records::a_definition_given_in_place` |
| | Required in another order | `records::required_in_another_order` |
| | A reference beside a limit | `records::a_reference_beside_a_limit` |
| | The store's own mark | `records::the_stores_own_mark` |

### call-schema

| Requirement | Scenario | Held by |
|---|---|---|
| A schema of calls has a store's schema's form, with no permission | A body read | `calls::a_body_read` |
| | A body that names a permission | `calls::a_body_that_names_a_permission` |
| | A store's schema read as a schema of calls | `calls::a_stores_schema_read_as_a_schema_of_calls` |
| | A body marked skippable | `calls::a_body_marked_skippable` |

### schema-generation

| Requirement | Scenario | Held by |
|---|---|---|
| The Rust lists the events marked skippable | The test schema's marked events | `the_test_schemas_marked_events` in `livestore.rs` |
| | No event marked | `rust::no_event_marked` |
| | A mark put on alone | `rust::a_mark_put_on_alone` |
| The TypeScript holds each event's mark | The map of marks | "writes the map of marks" in `packages/schema-effect/test/emit.test.ts` |

### stable-schema-versions

| Requirement | Scenario | Held by |
|---|---|---|
| A stable event's mark never changes | All five scenarios | `stable_mark::each_way_a_mark_changes`, a case under each scenario's name |
| The check passes exactly where each carried version only grew | Any two folders | `stable_property::any_two_folders`, whose model in `grown.rs` holds the mark, the edit `ChangeMark` and the oracle's rule of it |

### schema-sets

| Requirement | Scenario | Held by |
|---|---|---|
| Each change of a stable version is named | All seven scenarios | `set_compare::each_kind_of_difference`, a case under each scenario's name |
| The set compare passes exactly where each stable version only grew | Any two sets | `set_property::any_two_sets`, over the same model |
| A publish is one commit whose tree is the set | A set replaces the set before | `publish_a_set_replaces_the_set_before` in `sets.rs` |
| | The first set of a branch | `publish_the_first_set_of_a_branch` in `sets.rs` |
| | A set that holds a marked event | `publish_a_set_that_holds_a_marked_event` in `sets.rs` |
| A publish onto stable is checked on the tip it lands on | A stable version changed | `stable_a_stable_version_changed` in `sets.rs` |
| | A stable version grown | `stable_a_stable_version_grown` in `sets.rs` |
| | A version that no beta set held | `stable_a_version_that_no_beta_set_held` in `sets.rs` |
| | A stable branch that moved | `stable_a_stable_branch_that_moved` in `sets.rs` |
| | A beta version changes | `publish_a_beta_version_changes` in `sets.rs` |
| | A mark put on a stable event | `stable_a_mark_put_on_a_stable_event` in `sets.rs` |

## Beside the tasks

- The work follows design.md, D1 to D5. `set.rs` is unchanged, and
  `stable.rs` changes in its docs alone (D3). The generated Rust and
  documents of the test schema of calls are unchanged (D2, D5).
- The work agrees with
  `each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`,
  `a-stores-schema-holds-one-file-for-each-event-with-its-permission@eb0b0d58c48e`
  and `a-released-schema-version-only-grows@0255d45b5e20`.
- No code, doc or test that the change adds names a tool of the family.
