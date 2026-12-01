# Proposal

## Why

The person accepted
`a-deliverable-is-one-of-seven-spellings-plan-among-them` on
2026-11-30. A deliverable is one of seven spellings, and `plan` is one
of them. weir's statement spells it `plan`, and flume's
`each-deliverable-is-one-of-seven-forms-read-where-it-lives` reads it.
`weir-kinds` takes six and refuses `plan`, in a simple stage and in a
statechart state's `params`. So a kind of flume's that delivers a plan
is refused by the format that flume reads it through. The kinds spec
and the crate's tests also say six.

## What Changes

- `read-kinds` takes `plan` as a deliverable wherever it takes the other
  six: a simple stage's `deliverables` and a statechart state's
  `params.deliverables`. It reads as a plan and spells back as `plan`.
- `plan` names no path. A spelling that is not one of the seven is
  refused naming the field, as before, and the reason names all seven.
- The kinds spec's requirement on deliverables names seven spellings,
  with a scenario for `plan` in each format. The requirement on a field
  of the wrong shape says "the seven".
- The crate's tests and fixtures follow: the test of a spelling outside
  the set names seven, a test reads `plan` in each format, and the
  fixture of every spelling holds seven stages.
- The pack's case of every spelling holds `plan` and is named for seven.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `kinds`: a deliverable is one of seven spellings, `plan` among them,
  read in a simple stage and in a statechart state's `params`. A
  deliverable not of the seven is refused naming its field.

## Impact

- `crates/weir-kinds/src/deliverable.rs`: `Deliverable` gains `Plan`,
  read from `plan` and spelled back as `plan`. The refusal's reason names
  the seven. `kinds.rs` and `statechart.rs` read every spelling through
  `Deliverable::from_spelling`, so they take `plan` unchanged.
- `crates/weir-kinds/src/tests`: `read.rs`, `refuse.rs` and
  `statechart.rs` hold `plan` and the seven. The fixtures
  `six-deliverables.toml` and `unknown-spelling.toml` follow.
- `pack/kinds/the-six-deliverables` becomes
  `pack/kinds/the-seven-deliverables`, with a stage that delivers
  `plan`.
- `crates/weir`: unchanged. `weir check` prints a stage's deliverable
  by its spelling, so it prints `plan`.
- flume: `map_deliverable` in flume's weir profile matches each of
  `weir-kinds`' deliverables. It needs an arm for `Plan` when flume moves
  its pin of weir past this change. That work is flume's.
