# Verify

The change `a-kinds-stage-names-the-boom-kinds-it-proposes`, on
`change/a-kinds-stage-names-the-boom-kinds-it-proposes` at `a69483fb`,
which merges `bolt/a-stage-names-the-boom-kinds-it-proposes` at
`f8c1eb81`. The whole checks pass. OpenSpec finds every task done and
the change valid under `--strict`. Read against the code, and by the
tests that the checks ran, the work meets every requirement and scenario
of the change's delta spec. The change is ready to archive.

## The whole checks

Each layer ran once, as CLAUDE.md names it, on the commit above. Nothing
was fixed and nothing ran a second time.

### check-static: passes

`devenv shell -- moon run :#check-static`: exit 0. 58 tasks completed
(6 from the cache). Each project's `format`, `lint` and `typecheck`
passes, `kinds:format`, `kinds:lint` and `kinds:typecheck` among them.

### check-fast: passes

`devenv shell -- check-fast`: exit 0. 81 tasks completed (6 from the
cache). No test failed and no test panicked.

- `root`: `format`, `lint-shell`, `lint-nix`, `lint-yaml`, `lint-toml`,
  `lint-json`, `hooks`, `toolchain`, `specs`, `changes` and
  `changes-cases` pass. `lint-shell`, `lint-nix` and `lint-json` replayed
  a passed run whose inputs are the same.
- `kinds:test`: 227 passed, none failed.
- `pack:test`: 85 passed, none failed.
- Every other crate's tests pass: `adapters`, `attach` (144 passed, and
  the 5 cloud tests ignored), `bounded`, `branch`, `cadence`, `capture`,
  `delivery`, `engine`, `instance`, `policy`, `resident` (120 and 35
  passed, 3 ignored), `schema`, `signals` and `weir`.

## OpenSpec

- `openspec instructions apply --change
  a-kinds-stage-names-the-boom-kinds-it-proposes --json` gives the state
  `all_done`. All 10 tasks, 1.1 to 1.7 and 2.1 to 2.3, are done.
- `openspec validate a-kinds-stage-names-the-boom-kinds-it-proposes
  --strict`: the change is valid.
- `root:changes` and `root:changes-cases`, in `check-fast` above, pass:
  the change archives cleanly into specs that validate.

## The spec against the work

Each scenario of `specs/kinds/spec.md` has a test of its name in
`crates/weir-kinds`, and `kinds:test` passed each in the run above.

| Requirement | Scenario | Test, and what the code does |
|---|---|---|
| A stage reads the kinds of claims it proposes | A stage reads the kinds it proposes | `tests::read::a_stage_reads_the_kinds_it_proposes`, over `proposes.toml`: passes. `read_stage` reads `proposes` through `fields::names`, and `STAGE_FIELDS` names it, so `proposes` is never among a stage's sections. |
| Any stage may name the kinds it proposes, and what they are is the reader's | Any stage may propose | `tests::read::any_stage_may_propose`, over `proposes-on-any-stage.toml`: passes. No other field of a stage is checked against `proposes`. |
| | A kind of claim the format does not know | `tests::read::a_kind_of_claim_the_format_does_not_know`, and the property test `any_kind_of_claim_named_reads_as_written`: both pass. Each name is kept as written, and weir checks it against no list. |
| A proposes on a kind's table is a section | A proposes on a kind's table is a section | `tests::read::a_proposes_on_a_kinds_table_is_a_section`, over `proposes-on-a-kind.toml`: passes. `KIND_FIELDS` and `DECLARING_FIELDS` do not name `proposes`. |
| A stage's proposes of the wrong shape is refused | A proposes of the wrong shape | `tests::refuse::a_proposes_of_the_wrong_shape`, over `proposes-shapes.toml`: passes. It names `stages[0..2].proposes` in stage order, with each reason as the spec gives it. |
| The pack's kinds cases hold a stage that proposes | A stage that proposes is a case of its own | `tests::pack::a_stage_that_proposes_is_a_case_of_its_own`, over `pack/kinds/a-stage-that-proposes/case.toml`, which cites 53 and 58: passes. `tests::pack::every_kinds_case_is_answered_as_it_says` passes for every kinds case. |
| A case whose stage differs in what it proposes is named | A case whose stage differs in what it proposes is named | `tests::pack::a_case_whose_stage_differs_in_what_it_proposes_is_named`: passes. `ExpectStage::proposes` is `#[serde(default)]`, and `kind_differences` gives the difference in its own words. |

The change touches `crates/weir-kinds` and `pack/kinds` alone, as its
proposal says. No line it adds names a tool of the family.

## Outcome

The whole checks pass and the work meets the change. The change is
archived with `openspec archive
a-kinds-stage-names-the-boom-kinds-it-proposes --yes`.
