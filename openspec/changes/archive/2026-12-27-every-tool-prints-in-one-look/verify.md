# Verify

Read at `b015ef9a1` on 2026-12-27, by an agent that did not write the change. The checks pass and the work meets both specs, so the change can be archived.

## The checks

`sluice exec bolt/weir-next`, run once with no command, exits 0: 106 tasks pass, and sluice recorded their 106 results for this head. `terminal:format`, `terminal:lint`, `terminal:test` (69 tests, none ignored), `root:lint-licenses`, `root:commits` and `root:openspec` are among them.

sluice left out the three `weir:dist-*` tasks, which run only in the pool `forge`. They have not run for this head.

## OpenSpec

- `openspec instructions apply --change every-tool-prints-in-one-look --json`: `all_done`, 18 of 18 tasks.
- `openspec validate every-tool-prints-in-one-look --strict`: valid.

## The requirements

Each requirement and scenario was read against the code and the tests, which passed in the run above. All are met. The tests are in `crates/weir-terminal/src/tests/`.

### `terminal-look`

| Scenario | Held by |
|---|---|
| The five marks | `item::the_five_marks`, `wrap::the_codes_of_each_state_and_weight` |
| Empty words | `item::empty_words`, `line::a_state_with_no_words` |
| The weights of a list | `item::the_weights_of_a_list` |
| Any page | `any_page::only_the_looks_codes` |
| Widths | `look::widths` |
| A name with hyphens | `wrap::a_name_with_hyphens` |
| Any words | `wrap::any_words` |
| A heading at two widths | `heading::a_heading_at_two_widths` |
| A title that wraps | `item::a_title_that_wraps` |
| Either side of 70 columns | `item::either_side_of_70_columns` |
| A run | `line::a_run` |
| A command over two lines | `command::a_command_over_two_lines` |
| Any command | `command::any_command` |
| Labels at two widths | `command::labels_at_two_widths` |
| Each cause of plain output | `look::each_cause_of_plain_output` |
| A list for a script | `item::a_list_for_a_script` |
| Words that would steer the terminal | `clean::words_that_would_steer_the_terminal` |
| Any text in any part | `any_page::any_text_in_any_part` |
| The three pages | `wide`, `narrow`, `wide_plain` and `narrow_plain` in each of `pages::plan`, `pages::follow` and `pages::list` |

### `terminal-live-line`

| Scenario | Held by |
|---|---|
| The time goes on | `screen::the_time_goes_on` |
| Each form | `live_line::each_form` |
| A narrow terminal | `live_line::a_narrow_terminal` |
| Where it shows | `screen::where_it_shows` |
| A page while work goes on | `screen::a_page_while_work_goes_on` |
| Both ends | `screen::both_ends` |

## What the tests do not reach

None of these departs from the specs or the design.

- `Screen::new`, which asks the real streams and the terminal's width, has no test. It was read, not run: it hands what it finds to `Look::decide` and `Screen::over`, which are tested.
- The width is read once, when the screen is made. A terminal made narrower during a run can wrap the live line until the tool's next run, as can one under 20 columns, which counts as 20.
- The examples in the docs are not compiled, since the crate has `doctest = false`, as the tasks ask.
