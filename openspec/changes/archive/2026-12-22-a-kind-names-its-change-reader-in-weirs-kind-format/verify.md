# Verify: a-kind-names-its-change-reader-in-weirs-kind-format

The work on `change/a-kind-names-its-change-reader-in-weirs-kind-format` at
`c667962b`, against `bolt/weirs-kinds-name-their-change-reader` at
`14a63bb7`, the change's own commits being those after `69cb5c1c`, `main`.
The work holds against its specs, and the change is fit to archive: every
check that this host can run passed, and the two that it cannot, the dist
checks, do not count here, by the ruling below.

## The checks

`sluice exec bolt/weirs-kinds-name-their-change-reader`, run once in the
place at `c667962b`, with no command after it: **failed**, exit 1, 104 tasks
completed and 2 failed. The two dist checks, `weir:dist-aarch64-linux` and
`weir:dist-x86_64-linux`, did not run on this host: each was started,
refused the host before it built anything, and so counts as failed in that
run, in its own words:

- `dist: the archive for aarch64-linux is built on aarch64-linux alone, and this host is aarch64-darwin; it packed nothing`
- `dist: the archive for x86_64-linux is built on x86_64-linux alone, and this host is aarch64-darwin; it packed nothing`

No other task failed. `kinds:test` passed 246 tests, every test named below
among them.

The cause, as read from the two policies and not tried: the run is held to
the bolt's `.config/sluice.toml`. At `14a63bb7` it requires both tasks and
has no `[place]` table. `main`'s, which this branch holds, has one that sends
both to the pool, `forge`, and a run held to such a policy leaves them out.
The bolt is behind `main`. Nothing in this change's work touches the policy,
`crates/weir/dist.sh` or the two tasks. Neither archive was built here.

The ruling, boomdrive-planner's on boomdrive-ops' reading: "These two
failures do not count here: a Linux archive is built on GitHub's machines
alone, and both are built and checked there at the merge into the bolt."

## OpenSpec

- `openspec instructions apply --change <this change> --json`: `all_done`,
  9 of 9 tasks.
- `openspec validate <this change> --strict`: valid.
- `openspec archive <this change> --yes`: run after this report, on the
  ruling above.

## Requirements and scenarios

Tests are in `crates/weir-kinds/src/tests/`. The work is
`read_change_reader` in `src/kinds.rs`, which both formats call.

### kinds

| Requirement | Scenario | Held by |
|---|---|---|
| A kind may name its change reader | A kind with stages names its change reader | `change_reader::simple::a_kind_with_stages_names_its_change_reader` |
| | A kind that lands with no stages names its change reader | `change_reader::simple::a_kind_that_lands_with_no_stages_names_its_change_reader` |
| | A plugin that no host holds | `change_reader::simple::a_plugin_that_no_host_holds` |
| A change reader left out is returned left out | A kind that names no change reader | `change_reader::simple::a_kind_that_names_no_change_reader` |
| A change reader is a plugin's name | A change reader that is no plugin's name | `change_reader::simple::a_change_reader_that_is_no_plugins_name` |
| | A change reader that is not a string | `change_reader::simple::a_change_reader_that_is_not_a_string` |
| | Any text is read or refused by the one rule of a name | `change_reader::any_text_is_read_or_refused_by_the_one_rule_of_a_name`, a property test over both formats |
| The pack's kinds cases hold a change reader | The cases of a change reader | `pack::the_cases_of_a_change_reader` |
| A case whose kind differs in its change reader is named | The scenario of that name | `pack::a_case_whose_kind_differs_in_its_change_reader_is_named` |
| A declaration is checked whole and refused naming the field | A change reader refused after the kind's other fields | `change_reader::simple::a_change_reader_refused_after_the_kinds_other_fields` |
| A kind's table holding agents and no stages gives settings | Agents beside a change reader with no stages | `change_reader::simple::agents_beside_a_change_reader_with_no_stages` |

The two modified requirements keep every scenario that the spec has now.

### statechart-kinds

| Requirement | Scenario | Held by |
|---|---|---|
| A statechart kind names its change reader by a plugin's name | A statechart kind that does not land names its change reader | `change_reader::statechart::a_statechart_kind_that_does_not_land_names_its_change_reader` |
| | A statechart kind's change reader that is no plugin's name | `change_reader::statechart::a_statechart_kinds_change_reader_that_is_no_plugins_name` |
| A region's failing fields are named in the region's walk | A region's states refused beside its initial | `statechart::a_regions_states_refused_beside_its_initial` |
| A statechart kind reads its own fields | A statechart kind reads with every field | `statechart::a_statechart_kind_reads_with_every_field` |
| | A statechart kind's fields left out | `statechart::a_statechart_kinds_fields_left_out` |
| A statechart kind is checked whole | A statechart kind's change reader is refused last | `change_reader::statechart::a_statechart_kinds_change_reader_is_refused_last` |

### kind-packages and kind-locks

| Requirement | Scenario | Held by |
|---|---|---|
| A package names its change reader by a plugin's name and no part of it | A package of a kind that names its change reader | `package_dir::a_package_of_a_kind_that_names_its_change_reader`, over both formats |
| | A package that names a change reader by a path | `package_dir::a_package_that_names_a_change_reader_by_a_path` |
| A lock records nothing of a kind's change reader | A locked kind that names its change reader | `lock::a_locked_kind_that_names_its_change_reader` |
| | A change reader changed in a locked package | `lock::a_change_reader_changed_in_a_locked_package` |

## Beside the tasks

- The content hash that the pack's new package case expects was computed
  again here, apart from the crate, by kind-packages' rule: the same.
- The work follows design.md's D1 to D6 and the claim
  `a-kind-names-its-change-reader-by-the-plugin-that-gives-it@dfdd017f10f8`.
