# Verify

The change `a-kinds-stage-names-the-boom-kinds-it-proposes`, on
`change/a-kinds-stage-names-the-boom-kinds-it-proposes` at `48675392`,
cut from `bolt/a-stage-names-the-boom-kinds-it-proposes` at `76604699`.
The change is not archived: the whole checks fail. `check-static`
passes, and `check-fast` fails on one test of `resident:test`. OpenSpec
finds every task done and the change valid under `--strict`. Read
against the code, the work meets every requirement and scenario of the
change's delta spec.

## The whole checks

Each layer ran once, as CLAUDE.md names it. Nothing was fixed and
nothing ran a second time.

### check-static: passes

`devenv shell -- moon run :#check-static`: exit 0. 58 tasks completed
(6 from the cache) in 1 m 11 s. Each project's `format`, `lint` and
`typecheck` passes, `kinds`' tasks among them.

### check-fast: fails

`devenv shell -- check-fast`: exit 1, on `resident:test`:

```
---- tests::end::livestores_lock_still_held_at_the_bound stdout ----

thread 'tests::end::livestores_lock_still_held_at_the_bound' panicked at crates/weir-resident/src/kit/mod.rs:207:33:
the kit's store did not open: LiveStore could not open the store at /var/folders/w3/xz7c6dtn6jddd5pmlm6wb4gc0000gn/T/.tmpU9TXXV/stores/kit_local: UnknownError: UnknownError: data folder in use: another leader holds /var/folders/w3/xz7c6dtn6jddd5pmlm6wb4gc0000gn/T/.tmpU9TXXV/stores/kit_local/eventlog.db.lock

test result: FAILED. 116 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.53s
error: test failed, to rerun pass `-p weir-resident --lib`
```

- `weir-resident` is not among this change's files. It depends on
  `weir-attach`, `weir-bounded`, `weir-instance` and `weir-schema`, and
  not on `weir-kinds`. Its 116 other tests passed.
- After the failure, moon stopped the run. These tasks either finished
  without a result or never ran:
  - `kinds:lint` and `kinds:test` (no test result was printed).
  - `pack:test`.
  - `capture`'s, `policy`'s, `schema-effect`'s and `weir`'s tasks.
  - Every task of `root`: `format`, `lint-shell`, `lint-nix`,
    `lint-yaml`, `lint-toml`, `lint-json`, `hooks`, `toolchain`,
    `specs`, `changes` and `changes-cases`.
- These crates' tests finished with none failed: `adapters`, `attach`
  (144 passed, and the 5 cloud tests ignored), `bounded`, `branch`,
  `cadence`, `delivery`, `engine`, `instance`, `schema` and `signals`.

## OpenSpec

- `openspec instructions apply --change
  a-kinds-stage-names-the-boom-kinds-it-proposes --json` gives the state
  `all_done`. All 10 tasks, 1.1 to 1.7 and 2.1 to 2.3, are done.
- `openspec validate a-kinds-stage-names-the-boom-kinds-it-proposes
  --strict`: the change is valid.

## The spec against the work

Each scenario of `specs/kinds/spec.md` has a test of its name in
`crates/weir-kinds`, and the code meets it as read below. The test run
above did not reach a result for `kinds:test`, so this table does not
show any of these tests passing.

| Requirement | Scenario | Test, and what the code does |
|---|---|---|
| A stage reads the kinds of claims it proposes | A stage reads the kinds it proposes | `tests::read::a_stage_reads_the_kinds_it_proposes`, over `proposes.toml`. `read_stage` reads `proposes` through `fields::names`, and `STAGE_FIELDS` names it, so `proposes` is never among a stage's sections. |
| Any stage may name the kinds it proposes, and what they are is the reader's | Any stage may propose | `tests::read::any_stage_may_propose`, over `proposes-on-any-stage.toml`. No other field of a stage is checked against `proposes`. |
| | A kind of claim the format does not know | `tests::read::a_kind_of_claim_the_format_does_not_know`, with the property test `any_kind_of_claim_named_reads_as_written`. Each name is kept as written, and weir checks it against no list. |
| A proposes on a kind's table is a section | A proposes on a kind's table is a section | `tests::read::a_proposes_on_a_kinds_table_is_a_section`, over `proposes-on-a-kind.toml`. `KIND_FIELDS` and `DECLARING_FIELDS` do not name `proposes`. |
| A stage's proposes of the wrong shape is refused | A proposes of the wrong shape | `tests::refuse::a_proposes_of_the_wrong_shape`, over `proposes-shapes.toml`. It names `stages[0..2].proposes` in stage order, with each reason as the spec gives it. |
| The pack's kinds cases hold a stage that proposes | A stage that proposes is a case of its own | `tests::pack::a_stage_that_proposes_is_a_case_of_its_own`, over `pack/kinds/a-stage-that-proposes/case.toml`, which cites 53 and 58. |
| A case whose stage differs in what it proposes is named | A case whose stage differs in what it proposes is named | `tests::pack::a_case_whose_stage_differs_in_what_it_proposes_is_named`. `ExpectStage::proposes` is `#[serde(default)]`, and `kind_differences` gives the difference in its own words. |

In the change's crate, fixtures and pack case, no new code or test
names a tool of the family.

## Outcome

The change is not archived. The whole checks fail on
`resident:test`'s `tests::end::livestores_lock_still_held_at_the_bound`,
and the change goes back to its code stage. After that test passes,
`check-fast` must run again in full, because its `kinds`, `pack` and
`root` tasks did not reach a result in this run.
