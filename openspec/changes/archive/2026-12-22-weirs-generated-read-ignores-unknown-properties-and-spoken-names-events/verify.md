# Verify: weirs-generated-read-ignores-unknown-properties-and-spoken-names-events

The work on
`change/weirs-generated-read-ignores-unknown-properties-and-spoken-names-events`
at `4f7c2766`, against `bolt/weir-reads-what-its-pinned-set-lacks`, from
their merge base `cc71062d`. The work holds, and the change is fit to
archive.

## The checks

`sluice exec bolt/weir-reads-what-its-pinned-set-lacks`, run once in the
place at `4f7c2766`, with no command after it: **passed**, 89 tasks, their
results recorded under their keys for `4f7c276`. It left out
`weir:dist-x86_64-linux` and `weir:dist-aarch64-linux`, which run only in
the pool, `forge`. Each test named below ran in it and passed. Among them:
`instance:test` 13 passed, `ledger:test` 70, `resident:test` 285 unit and
53 end-to-end, and the generated Rust's tests, `livestore`, among
`schema:test`.

`a_note_reaches_a_second_host` in `crates/weir-resident/tests/cloud.rs` and
five tests in `crates/weir-attach/tests/cloud.rs` are ignored there, as they
need the cloud in its local stage and `cloud.sh` runs them. The change moves
the first file's `Spoken` to `names`. It compiles and lints, and was not run
here.

## OpenSpec

- `openspec instructions apply --change <this change> --json`: 14 of 14
  tasks done.
- `openspec validate <this change> --strict`: valid.

## Requirements and scenarios

### instance-check

Tests in `crates/weir-instance/src/tests/`; the work is `src/read.rs` and
`build` and `Built::hold` in `src/check.rs`, which the check and the read
share.

| Requirement | Scenario | Held by |
|---|---|---|
| The check refuses a property that the file lacks | A property that the file lacks, checked | `check::a_property_that_the_file_lacks_checked`, which also holds the refusal's text and debug form to be without the name |
| A read leaves out each property that the file lacks | A property of the event | `read::a_property_of_the_event` |
| | A property inside a list, a map, a shared definition and a union | `read::a_property_inside_a_list_a_map_a_shared_definition_and_a_union` |
| | Any properties that the file lacks | `read::any_properties_that_the_file_lacks`, a property test |
| A read holds the rest to the file | The rest refused | `read::the_rest_refused` |
| | A union's object that the file does not name | `read::a_unions_object_that_the_file_does_not_name` |
| | A read of a name of no file | `read::a_read_of_a_name_of_no_file` |

### schema-generation

Tests in `crates/weir-schema/tests/livestore.rs`; the work is `open_types`
and `event` in `src/rust.rs`.

| Requirement | Scenario | Held by |
|---|---|---|
| Each event is a LiveStore event in Rust | An event's definition | `each_event_defines_its_name` |
| | An unknown field | `an_unknown_field`, through LiveStore's `def().decode` |
| An event is read only once it passes its check | An example read | `an_example_read` |
| | A property that the version lacks | `a_property_that_the_version_lacks`, over `ignored.json` |
| | A refused instance not read | `a_refused_instance_not_read`, over every event |
| | A name of no event | `a_name_of_no_event` |
| An event's written form is its name and its arguments | Written and read back | `written_and_read_back` |
| | A written form of refused arguments | `a_written_form_of_refused_arguments` |
| | A written form with a third field | `a_written_form_with_a_third_field` |

### commit-checks

The scenarios are rows, each under its scenario's name, of
`the_events_refused` in `crates/weir-resident/src/tests/check.rs`; the work
is `Spoken::names`, `Unfit::Unspoken` and `check` in `src/check.rs`.

| Requirement | Scenario |
|---|---|
| An event is checked in the object's order | An event too large of a version not spoken |
| An event's name is one that the cloud speaks | A version the cloud does not speak |
| | A name of no version |
| | An event that a spoken version gained |
| | Arguments the version refuses |
| | A property the version lacks |
| | An event the version does not hold |

### tool-stores

Tests in `crates/weir-resident/src/tests/`.

| Requirement | Scenario | Held by |
|---|---|---|
| A tool opens its store with the store as the cloud speaks it | The test store as the cloud speaks it | `commit::the_test_store::the_test_store_as_the_cloud_speaks_it` |
| A store takes an event that holds a property its schema lacks | A property that the tool's schema lacks | `new_set::a_property_that_the_tools_schema_lacks` |
| A tool that takes a new set reads what its older set lacked | A set that gains a property | `new_set::a_set_that_gains_a_property`, whose second opening is answered no pull, so the tables come from the copy's own log |

### restored-histories

| Requirement | Scenario | Held by |
|---|---|---|
| A loss entry is checked as weir spells it: `recorded` in `src/restored.rs`, through `OpenStore::takes` | An event that lacks a field of the entry | `restored::loss::an_event_that_lacks_a_field_of_the_entry`, whose maker alone would take the entry |

### ledger-teams

Tests in `crates/weir-ledger/src/tests/`; the work is `spoken` in
`src/opening.rs` and the generated `src/events`.

| Requirement | Scenario | Held by |
|---|---|---|
| weir gives the opening of an account's ledger copy | The copy of an account | `opening::the_copy_of_an_account` |
| | The versions the cloud speaks | `opening::the_versions_the_cloud_speaks` |
| | The makers the cloud names | `opening::the_makers_the_cloud_names` |
| | A host writes no team event | `opening::a_host_writes_no_team_event` |
| | The copy names the tool's build | `opening::the_copy_names_the_tools_build` |
| weir reads a ledger event past a property its definition lacks | A team event with a property that weir's definition lacks | `read::a_team_event_with_a_property_that_weirs_definition_lacks` |

## Beside the tasks

- `SPOKEN` of weir-ledger and `version_of` of weir-resident are gone, and
  no code of the crates names either.
- The generated types of a schema of calls, weir-attach's bodies, keep
  `deny_unknown_fields`.
- The work follows design.md's D1 to D6, and the claims
  `a-reader-ignores-properties-its-pinned-set-lacks@642fda32dab3` and
  `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`.
