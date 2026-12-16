# Verify: weir-holds-each-stable-schema-version-to-growth

Verified on `change/weir-holds-each-stable-schema-version-to-growth` at
`03421798`, against `bolt/weir-schemas-only-grow-and-name-their-index`.

**Outcome: the checks pass and the work holds, so the change is
archived.**

## Checks

`sluice exec bolt/weir-schemas-only-grow-and-name-their-index`, run once
with no command after it, exits 0: `passed: 16 tasks (3 replayed)`.

| Project | Tasks |
|---|---|
| `root` | `format`, `lint-licenses` (replayed), `lint-toml` (replayed), `lint-yaml` (replayed) |
| `schema` | `format`, `lint`, `typecheck` |
| `weir` | `format`, `lint`, `typecheck` |
| `attach` | `format`, `lint`, `typecheck` |
| `resident` | `format`, `lint`, `typecheck` |

`schema:lint` passes over `crates/weir-schema/src/tests/grown.rs`, where
`event` now names an event's required properties with `filter` then
`map` (task 1.7, commit `e84e3554`).

## OpenSpec

- `openspec instructions apply --change weir-holds-each-stable-schema-version-to-growth --json`:
  `state: all_done`. Each of the 13 tasks, 1.1 to 1.7, 2.1 to 2.4, and
  3.1 to 3.2, is done.
- `openspec validate weir-holds-each-stable-schema-version-to-growth --strict`:
  `Change 'weir-holds-each-stable-schema-version-to-growth' is valid`.

## Requirements and scenarios

I read each requirement and scenario of the three delta specs against
the code and the tests on the branch. I ran no test of my own. The gate
above is the one run of this stage.

### stable-schema-versions

| Requirement | Where the work holds it |
|---|---|
| Each carried version only grows since the stable release | `hold` and `held` in `stable.rs`. `tests::stable_folder::each_kind_of_difference` has one row for each of the 7 scenarios. |
| The check passes exactly where each carried version only grew | `tests::stable_property::any_two_folders`, over the models and the oracle of `tests/grown.rs` |
| Each difference names its file in the terms of the schema | `Change::say`. `tests::stable_names::differences_in_order` changes the value of a definition, which is no growth. |
| A file grows by properties that no event requires and by shared definitions | `event_grown`, `shared_grown` and `grown_by` in `stable.rs`. `tests::stable_growth::each_way_a_file_grows` holds the 7 scenarios. |
| The check gives what each carried version grew by | `Stable::grown`, `Growth` and `Grew`. The tests are `tests::stable_growth::growths_in_order` and `a_growth_beside_a_difference`. |

### schema-sets

| Requirement | Where the work holds it |
|---|---|
| The set compare holds each version of the stable set | `compare_sets`. `tests::set_compare::each_kind_of_difference` has rows for "Stable versions kept…", "A file beside the versions changed" and "A stable event grown". |
| Each change of a stable version is named | The same table has rows for "An event changed", "An event added to a stable version" (no change, one growth), "A file that is no event's added to a stable version", "A stable version dropped" and "A stable schema dropped". |
| The set compare passes exactly where each stable version only grew | `tests::set_property::any_two_sets`, through `tests/grown.rs` |
| A publish onto stable is checked on the tip it lands on | `publish` runs `compare_sets`. `tests/sets.rs` holds `stable_a_stable_version_changed`, `stable_a_stable_version_grown`, `stable_a_version_that_no_beta_set_held` and `stable_a_stable_branch_that_moved`. |
| The set compare gives what each stable version grew by | `SetCompare::grown` and `SetGrowth`. `tests::set_compare::two_schemas_grown` gives `calls/host` before `stores/notes`. |

### weir-command

| Requirement | Where the work holds it |
|---|---|
| weir schema check --stable holds each carried version to the stable release before | `checked` in `main.rs`. `tests::schema::stable_a_carried_event_grown` expects nothing on either stream and exit 0. |
| weir schema compare holds a folder's set to a stable set | `schema_compare` writes `compared <n> versions of the stable set <name>, and none changed other than by growth`, then each `SetGrowth` line. The tests are `compare_each_stable_version_kept`, `compare_a_stable_version_grown` and `compare_a_stable_event_changed`. |
| A refused publish names why and exits 1 | The lines and exits do not change. A version that only grew passes the compare that `publish` runs. |

No file under `crates/` cites `a-released-schema-version-never-changes`.
The docs that cited it now cite `a-released-schema-version-only-grows`.

## Noted, not blocking

- **Same JSON value in a file of an unusual shape.** `held` in
  `stable.rs` calls a file the same as its earlier copy through
  `grown_by`. `grown_by` reads only a JSON object, and only an object
  whose `properties` (for an event) or `$defs` (for
  `shared.schema.json`) is an object or, for an event, is absent. Thus
  a `shared.schema.json` with no object `$defs`, or an event's file
  that is not a JSON object, is changed where its bytes differ, even if
  its JSON value is the same. The first sentence of the requirement "A
  file grows by properties…" calls two such files the same. `weir
  schema check` refuses each such file (`check.rs`: "holds no
  definitions: shared.schema.json holds them in `$defs` at its root",
  and an event's root "is no object"). Thus no stable release or stable
  set holds one, and no input in use can show the difference.
- **The bolt moved.** `sluice exec` read the bolt at `39f0f37`, which
  holds the landed change
  `weir-schema-publish-names-the-index-digest-and-published-answers-json`
  (#75), above this branch's base `467eb1d`. It reports that this
  branch would conflict with the bolt in `crates/weir-schema/Cargo.toml`,
  `crates/weir/Cargo.toml` and `crates/weir/src/main.rs`. Both changes
  edit the `description` of each crate and the usage and docs of
  `main.rs`. #75 also changes `openspec/specs/schema-sets/spec.md` and
  `openspec/specs/weir-command/spec.md`. It changes requirements other
  than those this change's deltas modify or add, and its deltas use no
  term that #75 renames. The merge onto the bolt must resolve these
  conflicts.
