# Verify: weir-schema-holds-each-copy-of-a-weir-record-shape-to-one-definition

The work on
`change/weir-schema-holds-each-copy-of-a-weir-record-shape-to-one-definition`
at `4d850434`, against `bolt/weir-reads-what-its-pinned-set-lacks` at
`cc71062d`, which is the branch's merge base. The work holds, and the
change is fit to archive.

## The checks

`sluice exec bolt/weir-reads-what-its-pinned-set-lacks`, run once in the
place at `4d850434`, with no command after it: **passed**, 88 tasks, their
results recorded under their keys for `4d85043`. It left out
`weir:dist-x86_64-linux` and `weir:dist-aarch64-linux`, which run only in
the pool, `forge`. Each test named below ran in it and passed, in
`delivery:test` or `schema:test`.

Six tests were not run, since they need the cloud in its local stage and
`cloud.sh` runs them: five of weir-attach and one of weir-resident. The
change touches none of their files.

## OpenSpec

- `openspec instructions apply --change <this change> --json`: 8 of 8
  tasks done.
- `openspec validate <this change> --strict`: valid.
- `root:changes`, in the gate, archives each open change to specs that are
  valid: passed.

## Requirements and scenarios

### store-schema

Tests in `crates/weir-schema/src/tests/records.rs`; the work is `hold` in
`src/records.rs`, which `check_schema` calls for a store's schema alone.

| Requirement | Scenario | Held by |
|---|---|---|
| A store's newest copy of a weir record is held to weir's definition | A copy of weir's definition | `a_copy_of_weirs_definition` |
| | A copy that limits the message | `a_copy_that_limits_the_message` |
| | A copy that lacks a limit | `a_copy_that_lacks_a_limit` |
| | A field that weir's definition lacks | `a_field_that_weirs_definition_lacks` |
| | An older copy that a later version replaces | `an_older_copy_that_a_later_version_replaces` |
| | A newer copy that differs | `a_newer_copy_that_differs` |
| | An event of no weir format | `an_event_of_no_weir_format` |
| | A body of a schema of calls | `a_body_of_a_schema_of_calls` |
| A copy is compared by its shape | The store's own notes and permission | `the_stores_own_notes_and_permission` |
| | A definition given in place | `a_definition_given_in_place` |
| | Required in another order | `required_in_another_order` |
| | A reference beside a limit | `a_reference_beside_a_limit` |
| A copy names a weir format that weir defines | A major that weir does not define | `a_major_that_weir_does_not_define` |
| A copy is held once its version keeps the form | A refusal of the form and a copy that differs | `a_refusal_of_the_form_and_a_copy_that_differs` |
| | A copy in a version that breaks the form | `a_copy_in_a_version_that_breaks_the_form` |

### delivery-records

Tests in `crates/weir-delivery/src/tests/definitions.rs`, but the one
marked, which is in weir-schema's `records.rs`. The work is the four files
of `crates/weir-delivery/definitions/`, `DEFINITIONS`, and `Time::parse`.

| Requirement | Scenario | Held by |
|---|---|---|
| Each record has one definition in JSON Schema | The definition of a delivery | `the_definition_of_a_delivery` |
| | Each definition names its format | `each_definition_names_its_format` |
| | A store can hold each definition | `a_store_can_hold_each_definition`, in weir-schema |
| The records' reads agree with their definitions | Each record spelled passes its definition | `each_record_spelled_passes_its_definition` |
| | One line in both | `one_line_in_both`, a property test |
| | A time with no offset in both | `a_time_with_no_offset_in_both` |
| | A time with a space for its T in both | `a_time_with_a_space_for_its_t_in_both` |
| | A leap second on no month's last day | `a_leap_second_on_no_months_last_day` |
| | An empty message in both | `an_empty_message_in_both` |
| | A delivery for no reader in both | `a_delivery_for_no_reader_in_both` |

The requirement's reader named twice, which no scenario gives, is held by
`a_reader_named_twice_is_refused_by_the_read_alone`.

## Beside the tasks

- The change rests on a proposed version of
  `each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition`,
  `@6ae524ec1f3f`, which holds each event's newest copy alone. Boom's
  accepted version, `@7eace0ca9bce`, holds every copy. design.md D4 names
  the departure and why, and the new version waits on the person.
- Every project whose crate builds weir-schema takes weir-delivery and the
  three crates it builds among its inputs. `crates/weir/moon.yml` took them
  before this change.
- `deny.toml` is unchanged, and the new files name no tool of the family.
