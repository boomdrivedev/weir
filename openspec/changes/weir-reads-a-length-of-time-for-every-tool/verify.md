# Verify

Read at `b17d999f` on 2026-12-24. The change is not archived: one check fails.

## The checks

`sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form`, run once with no command, exits 1: 88 tasks pass and `engine:test` fails, with 56 tests passed and 1 failed.

```
thread 'tests::boundary::the_engine_names_no_readers_object' panicked at crates/weir-engine/src/tests/boundary.rs:76:5:
assertion `left == right` failed
  left: ["crates/weir-engine/src/guard.rs: unit"]
 right: []
```

(The path is shortened to the repository's.) The change caused it. The doc of `Test::Older`, `crates/weir-engine/src/guard.rs:73-74`, now says "a whole number and one unit", and `unit` is among the readers' objects that no file under the engine's `src` may name as a whole word (`the-engines-tick-is-one-pure-function`). Task 3.2 asks that doc to name the five units, which it can do without that word, such as "a whole number and one of `s`, `m`, `h`, `d` or `w`". Task 3.2's own check runs `kinds:test-files` alone, so it did not show this.

sluice left out the three `weir:dist-*` tasks, which run only in the pool `forge`.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 12 of 12 tasks.
- `openspec validate --strict`: valid.
- `root:openspec` passes: the change would archive to specs that pass.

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

The design's table of refusals is held word for word by `each_row`. weir's two older readers, `quiet.rs` and `Span`, are gone, and every `moon.yml` that lists `weir-kinds` or `weir-policy` among its inputs lists `weir-duration` too.

## What is left

Reword the doc at `crates/weir-engine/src/guard.rs:73-74` so that it does not hold the word `unit`, and see `engine:test` pass.
