# Verify

Read at `48d8af3c6` on 2026-12-27, by an agent that did not write the change. The checks pass and the work meets the specs.

## The checks

`sluice exec bolt/weir-next`, run once with no command, exits 0: 21 tasks pass, 2 of them replayed from earlier passing runs. `kinds:test` (288 tests), `kinds:lint`, `pack:test`, `root:lint-toml` and `root:openspec` are among them.

sluice left out the three `weir:dist-*` tasks, which run only in the pool `forge`. They were not run here for this head.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 7 of 7 tasks.
- `openspec validate --strict`: valid.

## The requirements

Read against the code and the tests, which passed in the run above. Each requirement and scenario of the delta to `statechart-kinds` is met. The tests are of `crates/weir-kinds/src/tests/`.

| Scenario | Held by |
|---|---|
| A statechart kind that starts unready | `statechart::a_statechart_kind_that_starts_unready` |
| A starts_unready of the wrong shape | `statechart::a_starts_unready_of_the_wrong_shape` |
| A statechart kind reads with every field | `statechart::a_statechart_kind_reads_with_every_field` |
| A statechart kind's fields left out | `statechart::a_statechart_kinds_fields_left_out` |
| A statechart kind checked whole | `statechart::a_statechart_kind_checked_whole` |
| A statechart kind's change reader is refused last | `change_reader::statechart::a_statechart_kinds_change_reader_is_refused_last` |
| A starts_unready refused in its place | `statechart::a_starts_unready_refused_in_its_place` |
| A case whose statechart differs is named | `pack::a_case_whose_statechart_differs_is_named` |
| A case whose statechart differs in how it starts is named | `pack::a_case_whose_statechart_differs_in_how_it_starts_is_named` |
| One kind written in each format | `pack::one_kind_in_both_formats_reads_alike` |

The code follows the design: one public `bool`, read by the function that a simple kind uses (D1), a key of the kind (D2), read between `label` and `lands` (D3). The MODIFIED requirements keep every scenario that the spec holds today.

## Left to others

weir gives the field and starts no stage. That such a kind starts its first stage in a place whose readiness failed is flume's to prove, once it moves its pin of weir, as the design says.
