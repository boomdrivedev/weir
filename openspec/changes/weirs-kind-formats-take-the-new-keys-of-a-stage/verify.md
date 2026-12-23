# Verify: weirs-kind-formats-take-the-new-keys-of-a-stage

The work on `change/weirs-kind-formats-take-the-new-keys-of-a-stage` at
`c2c64e95`, against `bolt/a-kind-of-work-says-who-ends-each-stage` at
`4d320ef8`. A check fails, so the change is not archived
and goes back to its apply stage.

## The checks

`sluice exec bolt/a-kind-of-work-says-who-ends-each-stage`, run in the place
at `c2c64e95`, with no command after it: **failed**, exit 1. 21 tasks
passed, 2 of them from the cache, and 1 failed, `weir:test`, 71 passed and 1
failed:

```
---- tests::names::the_commands_code_names_no_tool stdout ----
thread 'tests::names::the_commands_code_names_no_tool' panicked at crates/weir/src/tests/names.rs:68:13:
crates/weir/src/main.rs names ["flume"]
```

The word is in the documentation of `listing`, `crates/weir/src/main.rs:227`,
which cites `flume-lands-a-place-under-its-title-and-its-kinds-type`. The
command's code names no tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`), and the test reads a
claim's slug as it reads any text. To mend: line 227 says what it says
without that slug.

cargo stopped at that failure, so the command's end-to-end tests in
`crates/weir/tests/cli/` did not run, `a_declaration_that_reads` among them.
Every other test named below ran and passed: `kinds:test` 254,
`pack:test` 89.

An earlier start of the same command, from the change's own folder, ended
before any check with exit 3, since sluice opens a repository at its root.
`weir:dist-x86_64-linux` and `weir:dist-aarch64-linux` were left out, as they
run only in the pool, `forge`.

## OpenSpec

- `openspec instructions apply --change <this change> --json`: 16 of 16
  tasks done, state `all_done`.
- `openspec validate <this change> --strict`: valid.

## Requirements and scenarios

Each was held against the code and its test by reading both, and
none falls short in what it does. Tests are in
`crates/weir-kinds/src/tests/` unless a row says otherwise. `check::` is
`crates/weir/src/tests/check.rs`.

### kinds

| Requirement | Scenario | Held by |
|---|---|---|
| A deliverable is one of seven spellings, claims among them | Each spelling reads as its form | `read::each_spelling_reads_as_its_form` |
| | A state whose params deliver each spelling | `statechart::a_state_whose_params_deliver_each_spelling` |
| | Two deliverables are refused | `refuse::two_deliverables_are_refused` |
| | A spelling not of the seven is refused | `refuse::a_spelling_not_of_the_seven_is_refused`, and in `params` `statechart::a_spelling_in_params_not_of_the_seven_is_refused` |
| | Deliverables that name none | `policy::deliverables_that_name_none_at_either_policy` |
| A stage reads its policy | A stage reads who ends it | `policy::a_stage_reads_who_ends_it` |
| | A policy that is neither | `policy::a_policy_that_is_neither` |
| An auto stage delivers what ends it | An auto stage with no deliverable | `policy::an_auto_stage_with_no_deliverable` |
| | An auto stage that delivers claims | `policy::an_auto_stage_that_delivers_claims` |
| | A stage refused once for its end | `policy::a_stage_refused_once_for_its_end` |
| A manual stage has one agent | A manual stage that lists several agents | `policy::a_manual_stage_that_lists_several_agents` |
| | Agents that a stage may list | `policy::agents_that_a_stage_may_list` |
| A stage's retired keys are refused naming the key that says it | A stage that holds each retired key | `policy::a_stage_that_holds_each_retired_key` |
| | A retired key whatever its value | `policy::a_retired_key_whatever_its_value` |
| | A retired key on a kind's table is a section | `read::a_proposes_on_a_kinds_table_is_a_section` |
| A stage reads whether it asks for its repository's rules | A stage that asks and two that do not | `policy::a_stages_repository_rules_read_and_are_false_when_left_out` |
| | A repository_rules that is not a bool | `policy::a_repository_rules_that_is_not_a_bool` |
| A kind that lands reads what its merges land as | A kind reads what it lands as | `lands_as::a_kind_reads_what_its_lands_as_says`, and the property test `any_lands_as_reads_where_it_is_one_lowercase_word` |
| A lands_as the format does not allow is refused | A lands_as that is no word | `lands_as::a_lands_as_that_is_no_word` |
| | A lands_as on a kind that does not land | `lands_as::a_lands_as_on_a_kind_that_does_not_land` |
| | A lands_as beside a lands already refused | `lands_as::a_lands_as_beside_a_lands_already_refused` |
| weir check lists what a kind lands as | A kind of each format that says what it lands as | `check::a_kind_of_each_format_that_says_what_it_lands_as` |
| The pack's kinds cases hold the keys that say a stage's end | One kind in both formats is a case of its own | `pack::one_kind_in_both_formats_reads_alike`, over `pack/kinds/one-kind-in-both-formats` |
| | The refusals of each format | `pack::every_kinds_case_is_answered_as_it_says`, over `stages-refused-for-their-end` and `states-refused-for-their-end` |
| A case whose kind or stage differs in a key of its end is named | A case that differs in each key | `pack::a_case_that_differs_in_each_key_of_a_stages_end_is_named` |
| A stage reads with its name, prompt and end | A stage reads with its settings | `read::a_stage_reads_with_its_settings` |
| | Settings left out are returned left out | `read::settings_left_out_are_returned_left_out` |
| | A stage reads what it makes | `read::a_stage_reads_what_it_makes`, `read::a_stage_that_names_nothing_it_makes_makes_nothing` |
| | A stage reads its standing instructions | `read::a_stage_reads_its_standing_instructions` |
| | Standing instructions of the wrong shape | `refuse::standing_instructions_of_the_wrong_shape` |
| An elaboration kind's section is read only by whoever runs elaborations | Both readers read one elaboration kind | `elaboration::both_readers_read_one_elaboration_kind` |
| | A malformed elaboration section | `elaboration::a_malformed_elaboration_section` |
| | An elaboration section with no ending | `elaboration::an_elaboration_section_with_no_ending` |
| | An elaboration section that names its ending | `elaboration::an_elaboration_section_that_names_its_ending` |
| | A kind with no elaboration section | `elaboration::a_kind_with_no_elaboration_section` |
| weir check reads a declaration | A declaration that reads | `a_declaration_that_reads` in `crates/weir/tests/cli/check.rs`, not run here |
| | Stages that a person ends are listed | `check::stages_that_a_person_ends_are_listed` |
| | An elaboration kind is listed | `check::an_elaboration_kind_is_listed` |
| | A kind that lands with no stages is listed | `check::a_kind_that_lands_with_no_stages_is_listed` |
| | A kind that names its fix is listed | `check::a_kind_that_names_its_fix_is_listed` |
| | A declaration that is refused | `check::a_declaration_that_is_refused` |
| | Checking changes nothing | the helper `check` of both files, which compares the bytes on every run |
| A repeat the format does not allow is refused | Another value of repeat | `repeat::another_value_or_shape_of_repeat_is_refused` |
| | Repeat on a stage that does not deliver tasks | `repeat::repeat_on_a_stage_that_does_not_deliver_tasks_or_is_manual` |
| | Repeat beside an end already refused | `repeat::repeat_beside_an_end_already_refused` |
| | Repeat on a manual stage | `repeat::repeat_on_a_stage_that_does_not_deliver_tasks_or_is_manual` |
| A kind's table holding agents and no stages gives settings | Settings for a kind the declaration does not declare | `agents::settings_read_for_every_stage_and_for_stages_named` |
| | Settings carry every field as written | `agents::settings_carry_every_field_as_written` |
| | A table with neither agents nor stages | `agents::a_table_with_neither_agents_nor_stages_is_still_a_kind_with_no_stage` |
| | Agents beside stages declared as none | `agents::agents_beside_stages_declared_as_none` |
| | Agents beside a fix with no stages | `agents::agents_beside_a_fix_with_no_stages` |
| | Agents beside a lands_as with no stages | `lands_as::agents_beside_a_lands_as_with_no_stages` |
| A declaration's kinds case gives each kind's version, stages and landing fix | A kind that names its fix, and one with stages that may not | `pack::a_kind_that_names_its_fix_and_one_with_stages_that_may_not` |
| Any stage may declare that it hibernates | Any stage may hibernate | `read::any_stage_may_hibernate` |
| The pack's kinds cases hold a stage that hibernates | A stage that hibernates is a case of its own | `pack::a_stage_that_hibernates_is_a_case_of_its_own` |
| A case whose stage differs in its hibernate is named | A case whose stage differs in its hibernate is named | `pack::a_case_whose_stage_differs_in_its_hibernate_is_named` |

The requirements removed, on `proposes` and the old seven spellings, have
no code left: `Stage::proposes`, `Stage::wait`, `End`, `Ending`,
`Deliverable::Plan` and the pack's case `a-stage-that-proposes` are gone.

### statechart-kinds

| Requirement | Scenario | Held by |
|---|---|---|
| A state's params read who ends its stage | A state's policy and rules read | `state_policy::a_states_policy_and_rules_read` |
| | A policy or rules of the wrong shape | `state_policy::a_policy_or_rules_of_the_wrong_shape` |
| An auto state with an agent delivers what ends it | An auto state with no deliverable | `state_policy::an_auto_state_with_no_deliverable`; beside a refused field, `a_field_already_refused_is_judged_against_nothing` |
| | A state that runs no agent | `state_policy::a_state_that_runs_no_agent` |
| An auto state delivers no claims | An auto state that delivers claims | `state_policy::an_auto_state_that_delivers_claims` |
| | A manual state that delivers claims | `state_policy::a_manual_state_that_delivers_claims` |
| A manual state has one agent and does not repeat | A manual state with several agents | `state_policy::a_manual_state_with_several_agents` |
| | A manual state that repeats | `state_policy::a_manual_state_that_repeats` |
| A state's retired keys are refused naming the key that says it | A state that holds each retired key | `state_policy::a_state_that_holds_each_retired_key`, and `a_retired_key_whatever_the_states_machine` |
| A statechart kind that lands reads what its merges land as | A statechart kind's lands_as refused | `lands_as::a_statechart_kinds_lands_as_refused` |
| A kind reads alike in both formats | One kind written in each format | `pack::one_kind_in_both_formats_reads_alike` |
| A statechart kind reads its own fields | A statechart kind reads with every field | `statechart::a_statechart_kind_reads_with_every_field` |
| | A statechart kind's fields left out | `statechart::a_statechart_kinds_fields_left_out` |
| A state's params read the stage template's parameters | A state's params read as the stage template's | `statechart::a_states_params_read_as_the_stage_templates` |
| A statechart kind is checked whole | A statechart kind checked whole | `statechart::a_statechart_kind_checked_whole`; `lands_as` straight after `lands` is read in `read_statechart_kind` |
| A declaration's kinds case expects its statechart kinds | A case whose statechart differs is named | `pack::a_case_whose_statechart_differs_is_named` |

## Beside the tasks

- The fixture `crates/weir-kinds/tests/fixtures/no-deliverable.toml` is
  read by no test: the case it held is now in
  `policy::an_auto_stage_with_no_deliverable`. It fails nothing.
- The work follows design.md, and the claims
  `a-stages-end-takes-the-policy-auto-or-manual@9efa228121b6`,
  `a-deliverable-is-one-of-seven-spellings-claims-among-them@0b843fa846ee`,
  `a-kind-declaration-is-checked-whole-and-refused-naming-the-field@e2292b606016`,
  `a-statechart-kind-is-read-by-read-kinds-and-checked-whole@c6ce0ea81412`
  and `flume-lands-a-place-under-its-title-and-its-kinds-type@85227f7e8b07`.
