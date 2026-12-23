# Tasks

Each check runs in weir's devenv shell. `test-files` runs the tests that the words after `--` name.

## 1. The deliverable `claims`

- [x] 1.1 In `crates/weir-kinds/src/deliverable.rs`, `claims` is the seventh spelling and `plan` is refused, with the seven named in the reason, in a simple stage and in `params`. The fixture `seven-deliverables.toml`, the pack's case `the-seven-deliverables` and the tests that read `plan` follow, `plan-with-path.toml` becomes `claims:docs/claims.md`, a fixture declares `plan`, and each comment that cites `a-deliverable-is-one-of-seven-spellings-plan-among-them` cites `a-deliverable-is-one-of-seven-spellings-claims-among-them`. Verify: `devenv shell -- moon run kinds:test-files -- spelling`, whose tests cover each spelling in a stage, each in a state's `params`, and a spelling not of the seven.

## 2. A simple kind's stage

- [x] 2.1 `Policy`, in a file of its own and exported, is `Auto` by default or `Manual`. `Stage` holds `policy` and `deliverable: Option<Deliverable>` in place of `end` and `wait`, and `End` is gone. A `policy` of another value is refused. An `auto` stage with no deliverable is refused naming `deliverables`, and so is `deliverables = []` at either policy. `conversation` and `wait` are refused by one function that both formats can call, with the reasons in design.md, and the stage's end is then judged no further. Every fixture, pack case and test that held `conversation` or `wait` is in the new form, the pack's case format gives `end` where there is a deliverable and `policy` where it is `manual`, and `crates/weir/src/main.rs` lists `<stage>: <deliverable>`, `<stage>: <deliverable>, manual` and `<stage>: manual`. New tests lie in `crates/weir-kinds/src/tests/policy.rs`. Verify: `devenv shell -- moon run kinds:test-files`, since the type changes every reader in the crate, and `devenv shell -- moon run weir:test-files -- check`.
- [x] 2.2 An `auto` stage that delivers `claims` is refused naming `policy`, a `manual` stage that lists more than one agent naming `agents`, and a `manual` stage that repeats naming `repeat`, once each. A stage whose `policy` or `deliverables` is refused is judged by none of them. Verify: `devenv shell -- moon run kinds:test-files -- tests::policy` and `devenv shell -- moon run kinds:test-files -- tests::repeat`.
- [x] 2.3 `proposes` is refused on a stage, naming `deliverables = ["claims"]`, and stays a section on a kind's table. `Stage` has no `proposes`, and its fixtures, its tests, the helper `names` where `makes` alone still needs it, the pack's case `a-stage-that-proposes` and the case format's `proposes` go or follow. Verify: `devenv shell -- moon run kinds:test-files`, since the field leaves every reader in the crate.
- [x] 2.4 `ending` is refused on a stage by the same function, so a stage that holds all four keys is refused naming each in the order `conversation`, `proposes`, `wait`, `ending`. Verify: `devenv shell -- moon run kinds:test-files -- a_stage_that_holds_each_retired_key`.
- [x] 2.5 The elaboration read refuses `ending` in the section with the reason a stage's has, `read-kinds` still reads that kind, and `Ending` and `Elaboration::ending` are gone. The fixtures `elaboration*.toml`, `endings.toml` and `no-ending.toml` and the pack's case `an-elaboration-kind` follow, and `weir check` prints `  elaboration`. Verify: `devenv shell -- moon run kinds:test-files -- elaboration` and `devenv shell -- moon run weir:test-files -- check`.
- [x] 2.6 A stage reads `repository_rules`, `false` when left out, never among its sections, and any value but a bool is refused naming it. Verify: `devenv shell -- moon run kinds:test-files -- repository_rules`.

## 3. A statechart kind's state

- [x] 3.1 `Params` reads `policy` and `repository_rules` with the defaults of a stage, and refuses another value of each. The pack's case format gives both in `params`. New tests lie in `crates/weir-kinds/src/tests/state_policy.rs`. Verify: `devenv shell -- moon run kinds:test-files -- tests::state_policy`.
- [x] 3.2 In a state's `params`, the four retired keys are refused by the function of 2.1 and end the judging of its end. An `auto` state that gives `agents`, `policy` or `repository_rules` and no deliverable is refused naming `params.deliverables`, and a state that gives none of the three reads. An `auto` state that delivers `claims` is refused naming `params.policy`. A `manual` state is refused naming `params.agents` for several entries or a rule, and `params.repeat` where it holds that key. A field already refused is judged against nothing. Verify: `devenv shell -- moon run kinds:test-files -- tests::state_policy`.

## 4. What a kind's merges land as

- [x] 4.1 `Kind` and `StatechartKind` read `lands_as` through one function, straight after `lands`: a word of ASCII lowercase letters as written, `None` when left out. A wrong shape is refused, and so is one on a kind that does not land, each once, and beside a refused `lands` its shape alone is judged. It is a field that declares a kind, so a table with `agents` and `lands_as` and no `stages` is refused naming `stages`. The pack's case format gives it for each format. New tests lie in `crates/weir-kinds/src/tests/lands_as.rs`. Verify: `devenv shell -- moon run kinds:test-files -- lands_as`.
- [x] 4.2 `weir check` prints `  lands as <type>` before the landing fix's lines, for a kind of either format that gives it. Verify: `devenv shell -- moon run weir:test-files -- a_kind_of_each_format_that_says_what_it_lands_as`.

## 5. The pack's cases

- [x] 5.1 A case whose stage, state or kind differs from what is read in `policy`, `repository_rules` or `lands_as` gives a difference that names the case, the kind and both values, in each format. Verify: `devenv shell -- moon run kinds:test-files -- a_case_that_differs_in_each_key`.
- [x] 5.2 `pack/kinds/one-kind-in-both-formats/case.toml` declares one kind as a simple kind and as a statechart kind, each with `lands_as = "feat"` and the stages `propose`, `rule`, `talk` and `apply` of the spec. A test reads it and compares each stage's policy, deliverable and `repository_rules` with its state's, and the two kinds' `lands` and `lands_as`. Verify: `devenv shell -- moon run kinds:test-files -- one_kind_in_both_formats_reads_alike`.
- [x] 5.3 `pack/kinds/stages-refused-for-their-end/case.toml` and `pack/kinds/states-refused-for-their-end/case.toml` hold one entry for each kind of refusal of groups 2 to 4 in their format, each with its field and a phrase of its reason. Verify: `devenv shell -- moon run kinds:test-files -- every_kinds_case_is_answered_as_it_says`.

## 6. The crates' words and lint

- [x] 6.1 The documentation of `crates/weir-kinds/src/lib.rs`, `kinds.rs` and `statechart.rs` says what a stage, its `params` and a kind now hold and what is refused, each statement with its claim's slug and none of `conversation`, `proposes`, `wait` or `ending` described as a key that is read. Verify: `devenv shell -- moon run kinds:lint`.
- [x] 6.2 The documentation of the listing in `crates/weir/src/main.rs` says the lines that `weir check` prints. Verify: `devenv shell -- moon run weir:lint`.
- [x] 6.3 The documentation of the listing in `crates/weir/src/main.rs` names no tool of the family, a claim's slug among its words (weirs-code-names-no-tool-of-the-family-and-no-source). Verify: `devenv shell -- moon run weir:test`, whole, since the end-to-end tests in `crates/weir/tests/cli` run only once the crate's own pass.
- [x] 6.4 `crates/weir-kinds/tests/fixtures/` holds no `no-deliverable.toml`, which no test reads: `policy::an_auto_stage_with_no_deliverable` holds its case. Verify: `devenv shell -- moon run kinds:test-files -- an_auto_stage_with_no_deliverable`.

## Workflow follow-up

- The check of the whole build runs a second time, since its first run was stopped to give the computer's room to another fix. It had found no fault.
