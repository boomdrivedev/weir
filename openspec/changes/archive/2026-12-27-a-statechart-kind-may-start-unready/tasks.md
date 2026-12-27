# Tasks

One agent works these in order, after reading this change: its proposal, its design and its specs. Each new test is named for its scenario in snake case. `kinds:test-files` passes what follows `--` to `cargo test -p weir-kinds`, and a run that finds no test proves nothing, so read that it ran the ones named. Each doc that rests on a claim names it, and no code, doc or test names a tool of the family.

## 1. The key in the statechart format

- [x] 1.1 `crates/weir-kinds/src/statechart.rs` reads `starts_unready` as design D1 and D3 say: the public field on `StatechartKind`, the key in `KIND_FIELDS`, read between `label` and `lands`. In `src/tests/statechart.rs`, `a_statechart_kind_that_starts_unready` is new and also reads no unknown key, `a_statechart_kind_reads_with_every_field` declares and reads the key, and `a_statechart_kinds_fields_left_out` reads false. True when `devenv shell -- sluice exec main -- moon run kinds:test-files -- tests::statechart::a_statechart_kind` passes.
- [x] 1.2 `src/tests/statechart.rs` holds the two scenarios of its refusal, `a_starts_unready_of_the_wrong_shape`, over a kind of each format, and `a_starts_unready_refused_in_its_place`. True when `devenv shell -- sluice exec main -- moon run kinds:test-files -- tests::statechart::a_starts_unready` passes.
- [x] 1.3 The docs in `crates/weir-kinds/src/statechart.rs` say what the code does: the field's says what a simple kind's says and that starting the stage is the reader's, the walk's order in `read_statechart_kind` holds the key, and the doc of `sections` no longer names it. True when `devenv shell -- sluice exec main -- moon run kinds:lint` passes.

## 2. The pack's cases

- [x] 2.1 In `crates/weir-kinds/src/tests/pack.rs`, `ExpectStatechart` takes `starts_unready`, false when left out, and `statechart_differences` holds the kind read to it. `a_case_whose_statechart_differs_in_how_it_starts_is_named` holds the scenario of that name. True when `devenv shell -- sluice exec main -- moon run kinds:test-files -- a_case_whose_statechart_differs_in_how_it_starts_is_named` passes.
- [x] 2.2 `pack/kinds/every-field-of-a-statechart-kind/case.toml` declares `starts_unready = true` and expects it, its opening comment naming it. True when `devenv shell -- sluice exec main -- moon run kinds:test-files -- every_kinds_case_is_answered_as_it_says` passes.
- [x] 2.3 In `pack/kinds/one-kind-in-both-formats/case.toml`, `change` and `change-chart` each declare `starts_unready = true`, the statechart's expected, and the opening comment says so. `one_kind_in_both_formats_reads_alike` holds that both kinds start unready. True when `devenv shell -- sluice exec main -- moon run kinds:test-files -- one_kind_in_both_formats_reads_alike` passes.
- [x] 2.4 Both case files are formatted and lint clean. True when, with both staged, `devenv shell -- sluice exec main -- moon run root:lint-toml` passes.

## Workflow follow-up

- The verify stage runs the gate's layers once, after every task is done.
- Archive the change with `openspec archive`, so that `statechart-kinds` holds its requirements.
- flume moves its pin of weir and takes the field for a statechart kind, in its piece `fixes-and-chores-run-as-charts-with-one-commit-for-each-task`, which waits for this version of weir and proves that such a kind starts its first stage in a place whose readiness failed.
