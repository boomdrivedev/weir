# Verify: weir-writes-rust-and-typescript-from-a-stores-schema

Verified on `change/weir-writes-rust-and-typescript-from-a-stores-schema`
at `83229a2`, cut from `main`.

## Verdict

The whole checks pass, OpenSpec validates the change strictly, every task
is done, and the work meets every requirement and scenario of the
change's three delta specs. The change is ready to archive.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`), run once:

```
Tasks: 68 completed (1 cached)
 Time: 1m 14s 854ms
```

No task failed. The 68 tasks are the four checks (`format`, `lint`,
`typecheck`, `test`) of each of the 14 crate and package projects, the
root's 11 tasks (`format`, `lint-shell`, `lint-nix`, `lint-yaml`,
`lint-toml`, `lint-json`, `hooks`, `toolchain`, `specs`, `changes`,
`changes-cases`), and `schema-effect:bundle`. Among them are the checks
of each project the change touches, as `tasks.md` asks: `root`,
`schema`, `schema-effect` and `weir`.

## OpenSpec

- `openspec validate weir-writes-rust-and-typescript-from-a-stores-schema --strict`:
  `Change 'weir-writes-rust-and-typescript-from-a-stores-schema' is valid`.
- `openspec instructions apply --change weir-writes-rust-and-typescript-from-a-stores-schema --json`:
  `"state": "all_done"`, all 32 tasks `"done": true` (1.1 to 6.5).

## Requirements and scenarios

Each scenario maps to the test that holds it. Each test ran in
`check-fast` above and passed.

### store-schema

| Requirement | Scenario | Test |
|---|---|---|
| A store's schema is a folder of version folders | Two versions | `weir-schema` `tests::versions::two_versions` |
| | An entry that is no version | `tests::versions::an_entry_that_is_no_version` |
| | A version with a leading zero | `tests::versions::a_version_with_a_leading_zero` |
| | No version | `tests::versions::no_version` |
| Each event is one file of its version | An event's name | `tests::events::an_events_name` |
| | A file named for no event | `tests::events::a_file_named_for_no_event` |
| | A version with shared definitions alone | `tests::events::a_version_with_shared_definitions_alone` |
| Each event names the one permission it needs | A permission | `tests::permission::a_permission` |
| | No permission | `tests::permission::no_permission` |
| | A permission that is no name | `tests::permission::a_permission_that_is_no_name` |
| Each file is closed JSON Schema of draft 2020-12 | An open object | `tests::closed::an_open_object` |
| | Another draft | `tests::closed::another_draft` |
| | A file that fails the meta-schema | `tests::closed::a_file_that_fails_the_meta_schema` |
| | A map | `tests::closed::a_map` |
| A file uses only the keywords both sides write | A keyword outside the set | `tests::keywords::a_keyword_outside_the_set` |
| A type is one kind of value, or one kind or null | A value or null | `tests::keywords::a_value_or_null` |
| | Two kinds of value | `tests::keywords::two_kinds_of_value` |
| | A union with no tag | `tests::keywords::a_union_with_no_tag` |
| A reference stays in its version | Definitions in an event's file | `tests::references::definitions_in_an_events_file` |
| | A shared definition | `tests::references::a_shared_definition` |
| | A reference to another version | `tests::references::a_reference_to_another_version` |
| | A definition that is not there | `tests::references::a_definition_that_is_not_there` |
| A shared definition is named apart from each event | A definition named as an event | `tests::references::a_definition_named_as_an_event` |
| A schema holds only the shapes both sides write | A required property not named | `tests::keywords::a_required_property_not_named` |
| | A definition that refers to itself | `tests::references::a_definition_that_refers_to_itself` |
| | An event named as an import | `tests::events::an_event_named_as_an_import` |
| A schema is checked whole | Two refusals in two files | `tests::whole::two_refusals_in_two_files` |

The other refusals of "A schema holds only the shapes both sides write"
have tests too: `properties_of_no_object`, `a_const_of_a_number`,
`a_union_of_no_objects`, `a_definition_named_as_an_import` and
`two_definitions_named_alike`. An `enum` that lists one text twice is
refused by `texts` in `crates/weir-schema/src/check.rs`, which names the
file, `<place>/enum` and the text, and no test holds it. The requirement
gives it no scenario and no task names a test for it, so this is a gap
in coverage, not in behaviour.

### schema-generation

| Requirement | Scenario | Test |
|---|---|---|
| The Rust holds one module for each version | Two versions in Rust | `weir-schema` `tests::rust::rust_holds_one_module_for_each_version` |
| Each event is a LiveStore event in Rust | An event's definition | `tests/livestore.rs` `each_event_defines_its_name`, built against `livestore-schema` at `a5346d4` |
| | An unknown field | `tests/livestore.rs` `an_unknown_field_is_refused` |
| The Rust types carry each value's shape | Each shape, both ways | `tests/livestore.rs` `each_example_reads_and_writes_back` |
| | A property not required, left out | `tests/livestore.rs` `a_property_not_required_is_left_out` |
| Each end's check of its version holds a value's limits | A text past its pattern, in Rust | `tests/livestore.rs` `a_text_past_its_pattern_reads_in_rust` |
| The TypeScript holds each event as LiveStore's synced event | An event in TypeScript | `schema-effect` "writes each event as Events.synced" |
| | The generated TypeScript is typed | `schema-effect:typecheck`, whose `tsconfig.json` includes `test/notes/v1.ts` and `v2.ts` |
| The Effect Schema reads what the JSON Schema reads | The test schema's instances | `schema-effect` "decodes each example and refuses each refused instance" |
| The TypeScript holds each event's permission | The permission map | `schema-effect` "writes the permission map" |
| What the generator writes is fixed by the schema | Two folders, one schema | `weir-schema` `tests::notes::two_folders_one_schema`; `weir` `schema_gen_from_two_folders_writes_the_same_files` |
| | The comment at the top | `tests::rust::each_rust_file_begins_with_its_comment`; `schema-effect` "begins each file with its comment" |
| The check fails where what is committed differs | Alike | `tests::check::check_passes_where_alike` |
| | A file changed by hand | `tests::check::check_names_a_file_changed_by_hand` |
| | A version added to the schema alone | `weir` `schema_check_names_a_version_added_alone` |
| | A version left behind | `tests::check::check_names_a_version_left_behind` (`v3.ts` and `v3.rs`) |
| | A file of the tool's own | `tests::check::check_leaves_a_file_of_the_tools_own` |

The committed Rust, TypeScript and documents are held byte for byte by
`the_rust_is_the_committed_one`, "writes the committed TypeScript",
`the_documents_are_the_committed_ones` and `weir`'s
`schema_gen_writes_both_sides`. The committed bundle is held by
`schema-effect:bundle`.

### weir-command

| Requirement | Scenario | Test |
|---|---|---|
| weir schema gen writes a store's code | Both sides written | `weir` `tests/cli/schema.rs` `schema_gen_writes_both_sides` |
| | The Rust alone | `schema_gen_writes_the_rust_with_no_node` |
| weir schema check runs the generator's check | A committed folder that matches | `schema_check_passes_where_alike` |
| | A committed file that differs | `schema_check_names_a_file_that_differs` (`--typescript` alone, one line naming `v1.ts`, exit 1, file left as it was) |
| A schema refused is written nowhere | A schema with no permission | `src/tests/schema.rs` `schema_gen_writes_nothing_from_a_refused_schema` (gen and check, `<r>` not made) |
| The TypeScript needs Node and says so | No Node | `schema_gen_names_node_where_none_is` (gen and check, neither folder made) |
| The schema commands' usage | No output named | `src/tests/schema.rs` `schema_gen_with_no_output_prints_the_usage` |
| | A schema's folder that is not there | `src/tests/schema.rs` `schema_check_names_a_folder_not_there` |

## Rules the tasks name

- No line the branch adds outside `openspec/` names a tool of the family
  (`weirs-code-names-no-tool-of-the-family-and-no-source`,
  `weirs-test-code-names-no-tool-either`): a search of the added lines
  for each tool's name finds none.
- Each part is a moon project with one task per check
  (`each-part-is-a-moon-project`, `one-task-per-check`): `schema` and
  `schema-effect` are in `.moon/workspace.yml`, each with `format`,
  `lint`, `typecheck` and `test` tagged `check-fast`.
