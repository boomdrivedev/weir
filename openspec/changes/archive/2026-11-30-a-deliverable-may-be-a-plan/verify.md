# Verify

The work on `change/a-deliverable-may-be-a-plan` at 7491757, cut from
main at 0889c80, passes the whole checks. Every task is done, and the
change validates strictly. Each of the 9 scenarios of its kinds delta
holds. It is archived.

## Checks

- `devenv shell -- check-fast`, run once on 7491757: 58 tasks
  completed, 42 from cache, none failed. check-fast runs every task
  tagged `check-fast`. Among them are the four tasks of
  `crates/weir-kinds` and the root project's `format`, `specs`,
  `changes` and `changes-cases`. `pack:test` passed 83 tests.
  `weir:test` passed 27 unit tests and 7 command tests.
- `openspec instructions apply --change a-deliverable-may-be-a-plan
  --json`: state `all_done`, with all 7 tasks done.
- `openspec validate a-deliverable-may-be-a-plan --strict`: "Change
  'a-deliverable-may-be-a-plan' is valid". check-fast's `changes` task
  passed, so the change archives cleanly and every spec it leaves is
  valid under `--strict` (`open-changes-archive-cleanly`).

## Tasks

All seven tasks, 1.1 to 1.5, 2.1 and 2.2, are ticked. The condition of
each task holds: each test it names exists as described and passes in
the checks above.

- 1.1: `Deliverable::Plan` follows `Committed`, with the doc "A plan,
  spelled `plan`." `from_spelling` reads `plan`, and `Display` writes
  it. The enum's doc says one of seven forms. `a_stage_that_delivers_a_plan`
  is in `src/tests/read.rs`.
- 1.2: `src/statechart.rs` is unchanged. The test
  `a_state_whose_params_deliver_a_plan` follows
  `a_deliverable_in_params_not_of_the_forms`.
- 1.3: `six-deliverables.toml` is renamed `seven-deliverables.toml`. Its
  comment counts seven, and its seventh stage, `plan`, follows
  `committed`.
- 1.4: the reason names the seven in the statement's order.
  `plan-with-path.toml` is as described, and the comment of
  `unknown-spelling.toml` says seven. The test is renamed
  `a_spelling_not_of_the_seven_is_refused` and asserts the full reason
  for `commit`. `repeat_beside_an_end_already_refused` in
  `src/tests/repeat.rs` also expects the new reason.
- 1.5: no doc in `crates/weir-kinds` counts six spellings. `kinds:lint`
  passes with `Plan` documented.
- 2.1: `pack/kinds/the-six-deliverables` is renamed
  `pack/kinds/the-seven-deliverables`. Its comment counts seven. Stage
  `seven` delivers `plan`, its expectation is `end = "plan"`, and it
  cites 54 alone.
- 2.2: the comment of `pack/kinds/a-declaration-checked-whole/case.toml`
  says "a deliverable not of the seven" and still cites 53, 54 and 57.
  Its declaration and expectations are unchanged.
  `every_kinds_case_is_answered_as_it_says` passes.

## Specs

### kinds

*A deliverable is one of six spellings* is removed, and *A deliverable
is one of seven spellings* is added:

- *Each spelling reads as its form*: `each_spelling_reads_as_its_form`
  (`tests/read.rs`) reads `seven-deliverables.toml`. Its seven stages
  give the six ends of the base, then
  `End::Deliverable(Deliverable::Plan)`. Each end spells back as
  declared, with `plan` last. The pack's case `the-seven-deliverables`
  gives the same answer through `every_kinds_case_is_answered_as_it_says`.
- *A stage that delivers a plan*: `a_stage_that_delivers_a_plan` reads
  kind `draft` through `read_kinds`. Its one stage, `plan`, declares
  `deliverables = ["plan"]`. The stage's end is `Deliverable::Plan`,
  which spells back as `plan`.
- *A state whose params deliver a plan*:
  `a_state_whose_params_deliver_a_plan` (`tests/statechart.rs`) reads
  `params = { deliverables = ["plan"] }` on `main.s0`. Its deliverables
  are `Some(vec![Deliverable::Plan])`, which spells back as `plan`.
- *Two deliverables are refused*: `two_deliverables_are_refused`
  (`tests/refuse.rs`) is unchanged and passes.
- *A spelling not of the seven is refused*:
  `a_spelling_not_of_the_seven_is_refused` refuses `commit`, `report:`
  and `plan:docs/plan.md`. Each refusal names the one field
  `kinds.bump.stages[0].deliverables`. The reason for `commit` is
  "`commit` is not one of commits, change, tasks, archived,
  report:<path>, committed:<path> and plan".
- *A stage with neither a deliverable nor a conversation*:
  `a_stage_with_neither_a_deliverable_nor_a_conversation` is unchanged
  and passes.
- *A conversation with a deliverable*: `a_conversation_with_a_deliverable`
  is unchanged and passes.

*A declaration is refused for a field of the wrong shape* is modified.
Its body now says "not of the seven". Its two scenarios are the same as
in the base:

- *A field of the wrong shape is refused*:
  `a_field_of_the_wrong_shape_is_refused` is unchanged and passes.
- *A fix of the wrong shape beside stages*:
  `a_fix_of_the_wrong_shape_beside_stages` is unchanged and passes.

## The code

`Deliverable::from_spelling` is the one reading of a spelling. Both
formats use it, so `plan` enters in one place (design 2,
`the-kind-format-is-weirs-and-read-through-weir-kinds-alone`).
`Deliverable` has no `#[non_exhaustive]` (design 4). `plan:<path>`
matches no arm and gets the one reason (design 3). No doc, test,
fixture or case that the change touches names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

Outside the change's own documents, the archived changes and
`openspec/specs/kinds/spec.md`, no file counts six deliverables or
names `six-deliverables` or `the-six-deliverables`. The archive
replaces the requirement in `openspec/specs/kinds/spec.md`. The other
"not of the six" in `crates/` and `pack/` count the six move words of
the inbox, not deliverables.
