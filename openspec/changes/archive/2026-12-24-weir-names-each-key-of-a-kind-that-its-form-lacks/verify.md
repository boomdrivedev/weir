# Verify

Read at `51f9066f` on 2026-12-24. The checks pass and the work meets the specs, so the change is archived.

## The checks

`sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form`, run once with no command, exits 0: 71 tasks pass, all of them replayed from earlier passing runs. `kinds:test` (284 tests), `kinds:lint`, `policy:test`, `root:lint-licenses` and `root:openspec` are among the 71.

sluice left out the three `weir:dist-*` tasks, which run only in the pool `forge`. This run says nothing of them.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 8 of 8 tasks.
- `openspec validate --strict`: valid.
- `root:openspec`: passes, over the change as it would archive.

## The requirements

Read against the code and the tests, which passed in the run above. Each requirement and scenario of the three specs is met. The tests are those of `crates/weir-kinds/src/tests/unknown.rs`.

| Spec | Requirement | Held by |
|---|---|---|
| `kinds` | A kind gives each key that the format does not name | `a_simple_kind_gives_its_keys_and_then_each_stages`, `a_simple_kind_of_the_formats_keys_alone_gives_none`, `any_key_in_any_table_is_found_there` |
| `kinds` | An unknown key says where it stands and whether it is a table | `a_simple_kind_says_which_key_is_a_table` |
| `kinds` | An unknown key suggests the closest name of its table | `a_suggestion_is_the_closest_name` |
| `kinds` | A renamed key suggests its new name | `a_simple_kind_suggests_the_new_name_of_a_renamed_key`, `a_statechart_kind_suggests_the_names_of_each_table`, `settings_give_their_unknown_keys` |
| `kinds` | Settings given to a kind give their unknown keys | `settings_give_their_unknown_keys` |
| `kinds` | Reading a kind refuses no unknown key | `a_simple_kind_is_refused_for_no_unknown_key` |
| `statechart-kinds` | A statechart kind gives the unknown keys of each of its tables | `a_statechart_kind_gives_the_keys_of_each_table_in_order`, `a_statechart_kind_suggests_the_names_of_each_table`, `any_key_in_any_table_is_found_there` |
| `statechart-kinds` | An unnamed key of a state's params is no unknown key | `what_is_no_unknown_key` |
| `statechart-kinds` | A guard still holds the keys of its form alone | `what_is_no_unknown_key` |
| `kind-packages` | A package's kind gives its unknown keys | `a_packages_kind_gives_its_unknown_keys` |

- The scenario "A tool's own table beside a kind with an unknown key" is tested in two declarations, one with `profiles` and one with `colour`, and not in one. The code reads the two apart, so it holds.
- The property test leaves out six keys that the read judges itself: `stages` and `regions`, and a stage's retired `conversation`, `proposes`, `wait` and `ending`. Task 4.2 names these exceptions.
- The nine places where the reader keeps the unnamed keys of a kind's tables are the nine that the lists walk.
