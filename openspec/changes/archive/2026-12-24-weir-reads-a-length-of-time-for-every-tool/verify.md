# Verify

Read at `150b3e57` on 2026-12-24. The checks pass and the work meets the specs, so the change is archived.

## The checks

`sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form`, run once with no command, exits 0: 88 tasks pass, 85 of them replayed from earlier passing runs. `engine:test`, `duration:test`, `duration:build-wasm`, `kinds:test`, `policy:test` and `root:openspec` are among the 88.

sluice left out the three `weir:dist-*` tasks, which run only in the pool `forge`. They have not run for this head.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 13 of 13 tasks.
- `openspec validate --strict`: valid.
- `root:openspec`: the change archives to specs that pass.

## The requirements

Read against the code and the tests, which passed in the run above. Each requirement and scenario of the four specs is met.

| Spec | Requirement | Held by |
|---|---|---|
| `duration` | A length of time is a whole number and one unit | `tests::form`: `each_unit`, `no_time_at_all`, `every_whole_number_of_every_unit` |
| `duration` | Any other text is refused with what is wrong | `tests::refusals`: `a_text_of_no_known_form`, `a_text_over_two_lines` |
| `duration` | A refusal gives the right form of what was written | `tests::refusals`: `a_time_of_several_parts`, `a_needless_zero`, `a_form_given_reads` |
| `duration` | A number with no unit is refused | `tests::refusals`: `a_key_that_counted_seconds`, `a_key_that_counted_nothing_before`, `a_bare_nought` |
| `duration` | A key can set a least and a greatest time | `tests::form`: `a_time_out_of_range`, `one_limit_alone`, `a_limit_itself`, `a_time_longer_than_the_reader_holds`; `tests::refusals`: `a_wrong_form_whose_time_is_out_of_range` |
| `duration` | The reader of a length of time is taken alone | `duration:build-wasm`; `tests::names`: `no_other_package` |
| `kinds` | A stage's quiet time is a length of time | `a_stages_quiet_time_reads_as_a_duration`, `a_quiet_time_of_more_than_one_part_is_refused`, `a_quiet_time_with_no_unit_is_refused` |
| `statechart-kinds` | An older is a duration | `an_older_that_is_no_duration`, `an_older_of_days`, `an_older_of_more_than_one_part` |
| `policy` | An age and a soak time are lengths of time | `each_unit_in_a_match`, `a_length_of_time_in_another_form` |
| `policy` | A soak's form is read whole and refused naming the field | `a_soak_read`, `a_soak_out_of_its_form` |

`each_row` holds the design's table of refusals word for word. weir's two older readers, `quiet.rs` and `Span`, are gone, and every `moon.yml` that lists `weir-kinds` or `weir-policy` among its inputs lists `weir-duration` too.
