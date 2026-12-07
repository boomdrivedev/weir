# Verify: weir-generates-a-tools-event-list-and-its-checker

The branch `change/weir-generates-a-tools-event-list-and-its-checker`
at `94b482d`, checked on 2026-12-07. The work holds: each check passes,
each task is done, the change validates, and a passing test holds each
requirement and scenario of its four delta specs.

## The whole checks

Each layer ran once, through the shell, as CLAUDE.md names them.

| Command | Outcome |
|---|---|
| `devenv shell -- check-fast` | passed, exit 0: 81 tasks completed |
| `devenv shell -- moon run :#check-static` | passed, exit 0: 58 tasks completed, each a task `check-fast` had just passed |

In `check-fast`, every crate's `cargo test` reports `0 failed`.
`instance:test` passed 6 tests, `schema:test` 90, 4 and 17,
`attach:test` 125, with the live tier's 5 ignored, and
`resident:test` 80 and 35, with 3 ignored. The new project `instance`
ran its `format`, `lint`, `typecheck` and `test`. `specs`, `changes`
and `changes-cases` passed: the change archives cleanly.

## OpenSpec

| Command | Outcome |
|---|---|
| `openspec instructions apply --change weir-generates-a-tools-event-list-and-its-checker --json` | `state: all_done`: 9 of 9 tasks done (1.1, 1.2, 2.1 to 2.5, 3.1, 3.2) |
| `openspec validate weir-generates-a-tools-event-list-and-its-checker --strict` | `Change 'weir-generates-a-tools-event-list-and-its-checker' is valid` |

## instance-check

Each test is in `crates/weir-instance/src/tests/check.rs`. The table
`the_values_refused` compares each refusal whole.

| Requirement | Scenario | Held by |
|---|---|---|
| A value is held to its version's file | A value the file takes | `a_value_the_file_takes` |
| | A text past its length | `the_values_refused`, its case of that name |
| A name of no file is refused | A version the schema does not hold | `the_values_refused`, its case of that name: `Refused::Unknown` |
| A version's shared definitions are its own | A value past a shared definition's pattern | `the_values_refused`, its case of that name |
| | Two versions with one definition's name | `the_values_refused`, its case of that name |
| Each format is checked | A date that is no date | `the_values_refused`, its case of that name |
| A refusal names each place and its keyword alone | Two failures | `the_values_refused`, its case of that name |
| | The value's text kept out | `the_values_text_kept_out`: neither `Display` nor `Debug` holds `secret` |
| A file that does not build is a refusal, not a panic | A file that is not JSON | `the_values_refused`, its case of that name, and its words |
| A check is a function of its files, its name and its value | One value checked twice | `one_value_checked_twice` |

`check` builds its validator at each call with draft 2020-12, format
checks on, and a registry that holds the version's own
`shared.schema.json` at `json-schema:///v<N>/shared.schema.json`.
`Cargo.toml` takes jsonschema with no default feature, so no reference
is fetched from a network or a disk. Failures are sorted and each kept
once. The crate depends on `jsonschema` and `serde_json` alone, and
`the_crates_whole_source_names_no_tool` passes.

## schema-generation

Each test is in `crates/weir-schema/tests/livestore.rs` unless it
names another file.

| Requirement | Scenario | Held by |
|---|---|---|
| Each end's check of its version holds a value's limits | A text past its pattern, in Rust | `a_text_past_its_pattern_reads_in_rust`, unchanged |
| | A text past its pattern, checked | `a_text_past_its_pattern_checked` |
| Each version's module holds its files | A limit changed alone | `src/tests/rust.rs`: `a_limit_changed_alone`, whose check names `v1.rs` alone, as `Differs` |
| The Rust lists the schema's versions and its events | The test schema's lists | `the_test_schemas_lists` |
| The Rust checks a value against its version | The test schema's instances, in Rust | `the_test_schemas_instances_in_rust`, which reads `tests/fixtures/notes/refused.json` |
| A store's Rust holds each event in one enum | The test schema's variants | `the_test_schemas_variants` |
| | A version added | `src/tests/rust.rs`: `a_version_added` |
| An event gives its name, its version and its arguments | An event's parts | `an_events_parts` |
| An event is read only once it passes its check | An example read | `an_example_read` |
| | A refused instance not read | `a_refused_instance_not_read`: each refusal equals the check's |
| | A name of no event | `a_name_of_no_event` |
| An event's LiveStore input is given only once it passes its check | An event made past its limit | `an_event_made_past_its_limit` |
| | An event that passes | `an_event_that_passes` |
| An event's written form is its name and its arguments | Written and read back | `written_and_read_back` |
| | A written form of refused arguments | `a_written_form_of_refused_arguments` |

Each `v<N>.rs` ends with `pub const SCHEMA: ::weir_instance::Version`,
each file's text as the folder holds it. `mod.rs` holds its allowed
lints, `VERSIONS`, `NAMES`, `SCHEMA` and `check`, and a store's
`mod.rs` holds `Event` with its `From`s, `NAMES`, `name`, `version`,
`args`, `check`, `read`, `input`, `PartialEq` by name and arguments,
and `Serialize` and `Deserialize` of `{"name", "args"}` through `read`,
as design decisions 3 to 6 give them. `read` gives `Unread`, with no
word of serde's, where a type does not read what its check passed.
`the_rust_is_the_committed_one` passes, so the fixtures' Rust under
`tests/fixtures/notes/rust` and `tests/fixtures/greetings/rust` is what
the generator writes.

## store-schema

Each test is in `crates/weir-schema/src/tests/events.rs`.

| Requirement | Scenario | Held by |
|---|---|---|
| Each event takes a variant of its own | Two events of one variant | `two_events_of_one_variant`: one refusal, at `v2/NoteWritten.schema.json`, naming `v1.V2NoteWritten` and `v2.NoteWritten` |
| | One name in three versions | `one_name_in_three_versions` |

`check_schema` holds only a store's schema to the rule. The variants
it gives are those `Event` is written with, through one function,
`check::variants`.

## call-schema

| Requirement | Scenario | Held by |
|---|---|---|
| Each body is a plain Rust type | A body in Rust | `tests/greetings.rs`: `a_body_reads_its_example_and_writes_it_back`; `src/tests/greetings.rs`: `the_rust_of_calls_names_no_livestore_item` |
| | An unknown field in a body | `tests/greetings.rs`: `an_unknown_field_in_a_body_is_refused` |
| The Rust of calls lists its bodies and checks each | The test schema of calls' lists | `tests/greetings.rs`: `the_test_schema_of_calls_lists`; `src/tests/greetings.rs`: `the_rust_of_calls_declares_no_event` |
| | The bodies' instances, in Rust | `tests/greetings.rs`: `the_bodies_instances_in_rust` |

## weir's own callers

- `weir-attach`: `src/bodies/` is what the generator writes
  (`the_committed_rust` passes). `src/bodies.rs` holds no `SHARED`, no
  `Body::schema` and no checker: `check` calls the generated `check`
  with `v1.<Name>` and gives the words it gave before: the body's name,
  that it is not of its schema of version 1, and each place with the
  keyword that fails there.
  `tests::bodies` passes. jsonschema stays a dev-dependency, for
  `src/tests/schema.rs` alone.
- `weir-resident`: the test store's Rust is what the generator writes
  (`the_test_stores_committed_rust` passes), and the crate takes
  `weir-instance` as a dev-dependency.
- `weir-schema`: `holds_its_instances` holds each example and refused
  instance through `weir_instance::check`, with each version's files
  read from the fixture's folder.
- The `format`, `lint`, `typecheck` and `test` tasks of `schema`,
  `attach` and `resident` take `/crates/weir-instance/**/*` among their
  inputs. `instance` is listed in `.moon/workspace.yml`, the crate in
  `members`, the crate list of `Cargo.toml` and README's table.

## Claims

The code names the accepted claims
`each-stores-events-have-one-schema-and-one-generator`,
`each-stores-schema-is-closed-json-schema-one-folder-per-version`,
`a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins`,
`no-crate-keeps-state-or-outlives-its-call` and
`no-record-of-weirs-holds-a-secret`. It names two decisions that this
change's design proposed and that wait on the person in Boom:
`weir-instance-holds-the-one-check-of-a-value-against-its-version` and
`a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant`.
Each exists in Boom under that name.
