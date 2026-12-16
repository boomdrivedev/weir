# Verify: weir-holds-each-stable-schema-version-to-growth

Verified on `change/weir-holds-each-stable-schema-version-to-growth` at
`93577b6e`, against `bolt/weir-schemas-only-grow-and-name-their-index`.

**Outcome: not archived.** The gate's checks fail on `schema:lint`, so
the change goes back to its apply stage.

## Checks

`sluice exec bolt/weir-schemas-only-grow-and-name-their-index`, run once
with no command after it: 16 tasks, 15 passed and 1 failed.

- **Failed: `schema:lint`.** Clippy refuses the test module
  `crates/weir-schema/src/tests/grown.rs`, which this change adds:

  ```text
  error: usage of `bool::then` in `filter_map`
     --> crates/weir-schema/src/tests/grown.rs:207:18
      |
  207 |                 .filter_map(|(name, required)| required.then(|| name.to_string()))
      |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: use `filter` then `map` instead: `filter(|&(name, required)| required).map(|(name, required)| name.to_string())`
      |
      = note: `-D clippy::filter-map-bool-then` implied by `-D warnings`
  error: could not compile `weir-schema` (lib test) due to 1 previous error
  ```

- Passed: `schema:typecheck`, `weir:lint`, `resident:lint`,
  `resident:typecheck` and the rest of the 16.

## OpenSpec

- `openspec instructions apply --change weir-holds-each-stable-schema-version-to-growth --json`:
  `state: all_done`. Each of the 12 tasks, 1.1 to 3.2, is done.
- `openspec validate weir-holds-each-stable-schema-version-to-growth --strict`:
  `Change 'weir-holds-each-stable-schema-version-to-growth' is valid`.

## Requirements and scenarios

I read each requirement and scenario of the three delta specs against
the code and the tests on the branch. I ran no test of my own: the gate
above is the one run of this stage.

### stable-schema-versions

| Requirement | Where the work holds it |
|---|---|
| Each carried version only grows since the stable release | `hold` and `held` in `stable.rs`. `tests::stable_folder::each_kind_of_difference` has one row for each of the 7 scenarios. |
| The check passes exactly where each carried version only grew | `tests::stable_property::any_two_folders`, over the models and the oracle of `tests/grown.rs` |
| Each difference names its file in the terms of the schema | `Change::say`. `tests::stable_names::differences_in_order` changes the value of a definition, which is no growth. |
| A file grows by properties that no event requires and by shared definitions | `event_grown`, `shared_grown` and `grown_by` in `stable.rs`. `tests::stable_growth::each_way_a_file_grows` holds the 7 scenarios in 8 rows, with "A file that is no JSON object" in two rows, one for each side. |
| The check gives what each carried version grew by | `Stable::grown`, `Growth` and `Grew`. The tests are `tests::stable_growth::growths_in_order` and `a_growth_beside_a_difference`. |

### schema-sets

| Requirement | Where the work holds it |
|---|---|
| The set compare holds each version of the stable set | `compare_sets`. `tests::set_compare::each_kind_of_difference` has rows for "Stable versions kept…", "A file beside the versions changed" and "A stable event grown". |
| Each change of a stable version is named | The same table has rows for "An event changed", "An event added to a stable version" (no change, one growth), "A file that is no event's added…", "A stable version dropped" and "A stable schema dropped". |
| The set compare passes exactly where each stable version only grew | `tests::set_property::any_two_sets`, through `tests/grown.rs` |
| A publish onto stable is checked on the tip it lands on | `publish` runs `compare_sets`. `tests/sets.rs` holds `stable_a_stable_version_changed`, `stable_a_stable_version_grown`, `stable_a_version_that_no_beta_set_held` and `stable_a_stable_branch_that_moved`. In the last of these, `v2` changes its `type`, which is no growth. The beta scenario is held as before. |
| The set compare gives what each stable version grew by | `SetCompare::grown` and `SetGrowth`. `tests::set_compare::two_schemas_grown` gives `calls/host` before `stores/notes`. |

### weir-command

| Requirement | Where the work holds it |
|---|---|
| weir schema check --stable holds each carried version to the stable release before | `checked` in `main.rs`. `tests::schema::stable_a_carried_event_grown` expects nothing on either stream and exit 0. The other scenarios are held as before. |
| weir schema compare holds a folder's set to a stable set | `schema_compare` writes the new pass line, then each `SetGrowth` line. The tests are `compare_each_stable_version_kept`, `compare_a_stable_version_grown` and `compare_a_stable_event_changed`. |
| A refused publish names why and exits 1 | Unchanged lines and exits. A version that only grew passes the compare that `publish` runs. |

The docs that cited `a-released-schema-version-never-changes` now cite
`a-released-schema-version-only-grows`. These are the modules, `Stable`,
`Change`, `Changed`, `hold`, `stable`, `SetCompare`, `SetChange`,
`compare_sets`, `SetBranch::Stable`, `publish`, `Mark::Stable`, the
paragraphs of `lib.rs`, both crates' `description`s, and `main.rs`'s
usage and docs.

## Found

1. **The gate fails on `schema:lint`.** It refuses
   `crates/weir-schema/src/tests/grown.rs:207` with
   `clippy::filter_map_bool_then`, as quoted above. The apply stage
   fixes the line, for example as clippy suggests, and runs
   `schema:lint` until it passes.

## Noted, not blocking

- `held` in `stable.rs` decides whether two files are the same through
  `grown_by`. That code reads a file's value only where it is an object
  whose `properties` or `$defs` is an object. So an event's file or a
  `shared.schema.json` that does not have that shape is changed whenever
  its bytes differ, even where its JSON value is the same. Design
  decision 1, and the first sentence of the requirement "A file grows by
  properties…", call two such files the same. `weir schema check`
  refuses every such file. A stable release or a stable set never holds
  one, so no input that the check or the compare meets in use can show
  this. If the apply stage wants `held` to follow the line exactly while
  it fixes the lint, it can compare the parsed values first.
