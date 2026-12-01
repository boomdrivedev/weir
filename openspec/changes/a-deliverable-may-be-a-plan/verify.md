# Verify

The work on `change/a-deliverable-may-be-a-plan` at 0b58ba9, cut from
main at 63c9959, passes the whole checks, ticks every task, validates
strictly and meets each of the 9 scenarios of its kinds delta. It is
not archived: the conformance pack's case
`pack/kinds/a-declaration-checked-whole` still describes itself as
refusing "a deliverable not of the six", and no task of the change
covers that comment.

## Checks

- `devenv shell -- check-fast`, run once on 0b58ba9: 58 tasks
  completed, 37 from cache, none failed. check-fast runs every task
  tagged `check-fast`, among them the four of `crates/weir-kinds` and
  the root project's `format`, `specs`, `changes` and `changes-cases`.
  `weir:test`, run uncached, passed 27 unit tests and 7 command tests.
- `openspec instructions apply --change a-deliverable-may-be-a-plan
  --json`: state `all_done`, 6 of 6 tasks done, 0 remaining.
- `openspec validate a-deliverable-may-be-a-plan --strict`: "Change
  'a-deliverable-may-be-a-plan' is valid". check-fast's `changes` task
  passing means the change would archive cleanly and leave every spec
  valid under `--strict` (`open-changes-archive-cleanly`).

## Tasks

All six tasks, 1.1 to 1.5 and 2.1, are ticked, and each one's condition
holds: each test it names exists, as it describes, and passes in the
checks above.

- 1.1: `Deliverable::Plan` follows `Committed`, documented "A plan,
  spelled `plan`." `from_spelling` reads `plan` and `Display` writes
  it. The enum's doc says one of seven forms.
- 1.2: `src/statechart.rs` is unchanged. The test
  `a_state_whose_params_deliver_a_plan` follows
  `a_deliverable_in_params_not_of_the_forms`.
- 1.3: `six-deliverables.toml` is renamed `seven-deliverables.toml`. Its
  comment counts seven, and its seventh stage `plan` follows
  `committed`.
- 1.4: the reason names the seven in the statement's order.
  `plan-with-path.toml` is as described. The test is renamed
  `a_spelling_not_of_the_seven_is_refused` and asserts the reason for
  `commit` in full. `repeat_beside_an_end_already_refused` in
  `src/tests/repeat.rs` expects the new reason too.
- 1.5: no doc in `crates/weir-kinds` counts six spellings, and
  `kinds:lint` passes with `Plan` documented.
- 2.1: `pack/kinds/the-six-deliverables` is renamed
  `pack/kinds/the-seven-deliverables`. Its comment counts seven. Stage
  `seven` delivers `plan`, its expectation is `end = "plan"`, and it
  cites 54 alone.

## Specs

### kinds

*A deliverable is one of six spellings* is removed, and *A deliverable
is one of seven spellings* is added:

- *Each spelling reads as its form*: `each_spelling_reads_as_its_form`
  (`tests/read.rs`) reads `seven-deliverables.toml`. Its seven stages
  give the six ends of the base, then `End::Deliverable(Deliverable::Plan)`,
  and each spells back as declared, `plan` last. The pack's case
  `the-seven-deliverables` gives the same answer through
  `every_kinds_case_is_answered_as_it_says`.
- *A stage that delivers a plan*: `a_stage_that_delivers_a_plan` reads
  kind `draft`, whose one stage `plan` declares `deliverables =
  ["plan"]`, through `read_kinds`. The stage's end is
  `Deliverable::Plan`, which spells back as `plan`.
- *A state whose params deliver a plan*:
  `a_state_whose_params_deliver_a_plan` (`tests/statechart.rs`) reads
  `params = { deliverables = ["plan"] }` on `main.s0`. Its deliverables
  are `Some(vec![Deliverable::Plan])`, which spells back as `plan`.
- *Two deliverables are refused*: `two_deliverables_are_refused`
  (`tests/refuse.rs`) is unchanged and passes.
- *A spelling not of the seven is refused*:
  `a_spelling_not_of_the_seven_is_refused` refuses `commit`, `report:`
  and `plan:docs/plan.md`, each with the one field
  `kinds.bump.stages[0].deliverables`. The reason for `commit` reads
  "`commit` is not one of commits, change, tasks, archived,
  report:<path>, committed:<path> and plan".
- *A stage with neither a deliverable nor a conversation*:
  `a_stage_with_neither_a_deliverable_nor_a_conversation` is unchanged
  and passes.
- *A conversation with a deliverable*: `a_conversation_with_a_deliverable`
  is unchanged and passes.

*A declaration is refused for a field of the wrong shape* is modified:
its body now says "not of the seven", and its two scenarios are kept as
the base has them:

- *A field of the wrong shape is refused*:
  `a_field_of_the_wrong_shape_is_refused` is unchanged and passes.
- *A fix of the wrong shape beside stages*:
  `a_fix_of_the_wrong_shape_beside_stages` is unchanged and passes.

Once the delta is applied, no requirement or scenario of
`openspec/specs/kinds/spec.md` counts six deliverables.

## The code

`Deliverable::from_spelling` is the one reading of a spelling. Both
formats reach it, so `plan` enters in one place (design 2,
`the-kind-format-is-weirs-and-read-through-weir-kinds-alone`).
`Deliverable` keeps no `#[non_exhaustive]` (design 4). `plan:<path>`
fails every arm and falls through to the one reason (design 3). No doc,
test, fixture or case the change touches names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`). No file outside the change's
own documents still names `six-deliverables` or `the-six-deliverables`.

## What holds the archive

`pack/kinds/a-declaration-checked-whole/case.toml` begins:

> A declaration is checked whole: a stage with no prompt, a deliverable
> not of the six, and a field of the wrong shape, each refused naming
> its field in one refusal (53, 54, 57).

With this change a deliverable is one of seven, so this comment no
longer says what the case exercises. The case still passes: its
`reason_holds` is "`commit` is not one of commits, change, tasks,
archived", which the new reason begins with. The conformance pack is
what a host reads when it runs `weir conform`, and the claim
`every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises`
makes each case say what it exercises. Task 1.5 checks only the docs of
`crates/weir-kinds`, and task 2.1 only `the-seven-deliverables`, so no
task covers this case. The plan needs a task, under group 2, that
changes the comment to "a deliverable not of the seven", and the case
checked again by `every_kinds_case_is_answered_as_it_says`.

The other cases under `pack/` that say "not of the six" count the six
move words of the inbox, not deliverables, and this change leaves them
as they are.
