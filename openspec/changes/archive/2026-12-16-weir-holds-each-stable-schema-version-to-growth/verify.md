# Verify: weir-holds-each-stable-schema-version-to-growth

Verified on `change/weir-holds-each-stable-schema-version-to-growth` at
`12bb5389`, against `bolt/weir-schemas-only-grow-and-name-their-index`
at `39f0f370`, which the branch holds through the merge `7bb20b5e`.

**Outcome: the checks pass and the work holds, so the change is
archived.**

## Checks

`sluice exec bolt/weir-schemas-only-grow-and-name-their-index`, run once
with no command after it, exits 0: `passed: 16 tasks`, recorded under
their keys for `12bb538`.

| Project | Tasks |
|---|---|
| `root` | `format`, `lint-licenses`, `lint-toml`, `lint-yaml` |
| `schema` | `format`, `lint`, `typecheck` |
| `weir` | `format`, `lint`, `typecheck` |
| `attach` | `format`, `lint`, `typecheck` |
| `resident` | `format`, `lint`, `typecheck` |

`root:lint-licenses` warns that the `livestore-sync` and
`livestore-sync-cf` crates state no licence expression, and passes
(`licenses ok`).

## OpenSpec

- `openspec instructions apply --change weir-holds-each-stable-schema-version-to-growth --json`:
  `state: all_done`. Each of the 14 tasks, 1.1 to 1.7, 2.1 to 2.4, and
  3.1 to 3.3, is done.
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

## The merge of the base (task 3.3)

The merge `7bb20b5e` takes in the bolt at `39f0f370`, which lands
`weir-schema-publish-names-the-index-digest-and-published-answers-json`
(#75), and keeps both changes in each file it contested:

- The `description` in `crates/weir-schema/Cargo.toml` and in
  `crates/weir/Cargo.toml` says that each stable version only grows and
  each growth is given, naming `a-released-schema-version-only-grows`,
  and that a publish's commit names the index digest, given as `--index`
  to weir, and that `weir schema published --json` answers in one JSON
  object.
- The module's doc and the usage in `crates/weir/src/main.rs` say the
  same. The usage's lines of `weir schema publish` take `--index` and
  say "onto stable only where each stable version only grew".
- The doc of `publish` in `crates/weir-schema/src/set.rs` names
  `a-released-schema-version-only-grows`.

`openspec/specs/` at `12bb5389` is the bolt's, unchanged. #75 changes
the requirements of `schema-sets` and `weir-command` that name the
index digest and `--json`. It changes no requirement that this change's
deltas modify or rename, and the deltas use no term that #75 renames.
Thus the deltas archive onto the base's requirements and keep each of
them.

No file under `crates/` cites `a-released-schema-version-never-changes`.
No line that the branch adds under `crates/` names a tool of the family.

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
