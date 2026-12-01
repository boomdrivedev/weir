# Design

## Context

`weir-kinds` reads every deliverable through one function,
`Deliverable::from_spelling` in `src/deliverable.rs`. A simple stage's
`deliverables` reaches it through `read_deliverables` in `src/kinds.rs`.
A statechart state's `params.deliverables` reaches it in
`src/statechart.rs`. `Display` spells each form back. No code outside
`deliverable.rs` matches every form: `kinds.rs` picks out `Tasks` for
`repeat` and prints the rest by their spelling, and `weir check` prints
a stage's end by its spelling. So `plan` comes in at one place.

weir's statement spells the form `plan`, with no path. flume's
`each-deliverable-is-one-of-seven-forms-read-where-it-lives` reads it as
the plan that the agent's program records for review. flume finds that
plan through the agent's own record, not at a path that the kind names.

flume reads `weir-kinds` at a pinned revision. Its `map_deliverable`
matches each of the six forms by name, with no wildcard arm.

This design relies on these claims:

- `a-deliverable-is-one-of-seven-spellings-plan-among-them`: the
  decision this change builds.
- `a-kind-declaration-is-checked-whole-and-refused-naming-the-field`:
  a deliverable not of the seven is refused naming its field, and `plan`
  refused breaks the rule.
- `a-statechart-kind-is-read-by-read-kinds-and-checked-whole`: a
  state's deliverable not of the seven is refused naming its field.
- `the-kind-format-is-weirs-and-read-through-weir-kinds-alone`: one
  reader of the format, so both formats share one reading of a
  deliverable.
- `weir-resolves-no-kind-name-and-checks-no-agent-setting`: what a
  stage that delivers a plan does is its reader's. weir reads the
  spelling and nothing else.
- `every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises`:
  the pack's case of every spelling stays one folder that cites 54.
- `weirs-code-names-no-tool-of-the-family-and-no-source` and
  `weirs-test-code-names-no-tool-either`: the docs, tests and fixtures
  name no tool.
- flume's `each-deliverable-is-one-of-seven-forms-read-where-it-lives`:
  the form that `plan` names, read where it lives.

The design departs from none.

## Goals / Non-Goals

**Goals:**

- `plan` reads as a deliverable in a simple stage and in a statechart
  state's `params`, through the one reading both formats share.
- A refusal's reason names the seven spellings.
- The tests, the fixtures and the pack's case hold seven.

**Non-Goals:**

- What a plan is, where it lives, and when a stage that delivers one
  ends. Those are the reader's.
- flume's own reading of `plan`. flume's `map_deliverable` needs an arm
  for `Plan` when flume moves its pin. That is flume's change.
- A check that `plan` sits only on some stages, such as one that is not
  a conversation and does not repeat. The format checks `plan` as it
  checks the other six: one deliverable on a stage that is not a
  conversation, any number in a state's `params`, and `repeat` only
  beside `tasks`.

## Decisions

### 1. `Deliverable::Plan` is a form of its own, spelled `plan`

`Deliverable` gains a unit variant `Plan`, after `Committed`, in the
order of the statement's table. `from_spelling` reads `plan` as `Plan`,
and `Display` spells `Plan` back as `plan`. Its doc says it is a plan,
spelled `plan`. The enum's doc says one of seven forms.

The way not taken is `plan:<path>`, a plan at a path that the kind
names, like `report:<path>`. weir's statement spells `plan` with no
path. flume reads the plan where the agent's program records it, so a
path in the kind would name nothing that its reader reads.

### 2. Both formats take `plan` through `from_spelling` alone

`kinds.rs` and `statechart.rs` do not change. Each reads a spelling
through `from_spelling`, so each takes `plan` once that function does.

The way not taken is a check of `plan` in each format. Two readings of
one spelling could drift apart, and
`the-kind-format-is-weirs-and-read-through-weir-kinds-alone` keeps one
reading of the format.

### 3. A spelling not of the seven is refused with one reason

`plan:docs/plan.md`, `plans` and `commit` are refused as before, naming
the field. The reason names the seven, in the statement's order:
"`<spelling>` is not one of commits, change, tasks, archived,
report:<path>, committed:<path> and plan". `report:` and `committed:`
with no path keep their own reason, that the prefix names no path.

The way not taken is a reason of its own for `plan:` with a path, such
as "`plan` names no path". The one reason already names `plan` as it is
spelled, and a reason of its own adds a case to the reading for one
misspelling.

### 4. `Deliverable` stays exhaustive

`Deliverable` gets no `#[non_exhaustive]`. A reader that matches every
form, as flume's `map_deliverable` does, fails to build at its next pin
move until it reads `plan`.

The way not taken is `#[non_exhaustive]`, which makes each reader add a
wildcard arm. A wildcard arm reads a new form as some other form, or
refuses it, with no notice to the reader's authors. A build that fails
names the new form where the reader must decide what it means.

### 5. The tests, the fixtures and the pack's case name seven

- The fixture `six-deliverables.toml` becomes `seven-deliverables.toml`,
  with a seventh stage, `plan`, that delivers `plan`.
  `each_spelling_reads_as_its_form` reads it and expects seven forms
  and seven spellings.
- `a_spelling_not_of_the_six_is_refused` becomes
  `a_spelling_not_of_the_seven_is_refused`. It reads a new fixture,
  `plan-with-path.toml`, beside `unknown-spelling.toml` and
  `report-without-path.toml`, and asserts the reason for `commit` in
  full, naming the seven.
- `a_stage_that_delivers_a_plan`, in `src/tests/read.rs`, and
  `a_state_whose_params_deliver_a_plan`, in `src/tests/statechart.rs`,
  hold the spec's two scenarios of those names.
- `pack/kinds/the-six-deliverables` becomes
  `pack/kinds/the-seven-deliverables`. It gains a seventh stage,
  `seven`, that delivers `plan`, and its expectation gives `seven` the
  end `plan`. It still cites 54 alone.

A test named for a scenario holds the kinds spec's scenario of that
name.

## Risks / Trade-offs

- [flume's build fails when it moves its pin of weir past this change,
  since `map_deliverable` has no arm for `Plan`] → This is the point of
  decision 4. flume adds the arm in the change that moves its pin. Until
  then flume reads weir at its current revision, which refuses `plan`.
- [The pack's case changes its folder name, and a host that runs the
  pack by case name no longer finds `the-six-deliverables`] → No reader
  names a kinds case by its folder. `weir conform` and the kinds crate's
  tests read every case under `pack/kinds/`.
- [The ADDED requirement lands at the end of the kinds spec when the
  change archives, away from the requirements on a stage] → OpenSpec
  refuses a MODIFIED requirement that drops a scenario's name, and the
  scenario of a spelling outside the set is named for six. The
  requirement is removed and added again. Its place in the file changes
  no behavior.
