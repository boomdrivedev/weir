# Design

## Context

See proposal.md for why. `crates/weir-kinds/src/kinds.rs` reads a simple
kind's `starts_unready` with `fields::boolean`, which gives false when the
key is left out and refuses any other value with "must be true or false".
`statechart.rs` reads a statechart kind's `lands` with the same function.
Its `KIND_FIELDS` lists the keys that the format names; every other key goes
to `sections`, and from there to the kind's unknown keys.

The claims that bind the files this change touches:

- `a-statechart-kind-is-read-by-read-kinds-and-checked-whole@c6ce0ea81412`
- `a-kind-declaration-is-checked-whole-and-refused-naming-the-field@e2292b606016`
- `the-kind-format-is-weirs-and-read-through-weir-kinds-alone@71994cf7abc8`
- `weir-resolves-no-kind-name-and-checks-no-agent-setting@87440f32ff7a`

## Goals / Non-Goals

**Goals:**

- One meaning, one shape and one refusal of `starts_unready` in both formats.

**Non-Goals:**

- Starting a stage. weir has no place and no readiness, so what a reader
  does with the field is proved in the reader's repository. The proof in a
  place is flume's, in its piece
  `fixes-and-chores-run-as-charts-with-one-commit-for-each-task`
  (boomdrive's planner, 2026-12-27).
- Any change to how a simple kind reads the key.

## Decisions

### D1. A `bool` on `StatechartKind`, read by the function that a simple kind uses

`StatechartKind` gains `pub starts_unready: bool`, read with
`boolean(kind, "starts_unready", at, ..)`, and the key joins `KIND_FIELDS`.
That one list also takes it out of `sections` and the unknown keys, and lets
a misspelling suggest it. Not taken: an `Option<bool>`, since a simple kind
gives the default and two shapes of one key would make a reader choose.

### D2. It is a key of the kind, not of a state

A place is made ready once, before any stage, so the kind says it, as a
simple kind does. Not taken: a key in a state's `params`, which would let two
initial states of one place differ on a fact of the whole place.

### D3. It is read just before `lands`

The walk becomes `version`, `branch`, `title`, `label`, `starts_unready`,
`lands`, then the rest as today. A simple kind also reads it after `branch`
and before `lands`. No other refusal moves, and it is judged against no
other field.

### D4. The tests

The reads and the refusals stand beside their neighbours in
`src/tests/statechart.rs`. The pack's case of every field of a statechart
kind gains the key, and so do both kinds of the case that writes one kind in
both formats, whose test compares them. A kinds case gives `starts_unready`
for a statechart kind, false when it leaves it out, so no other case changes.

No claim is proposed: the claims above already hold the rules, and what is
built here is this change's own.

## Risks / Trade-offs

- [A statechart kind that holds a `starts_unready` of another shape reads
  today and is then refused] → No kind that weir's pack or flume's own kinds
  hold does, and the refusal names the field.
- [A public field added to `StatechartKind` breaks code that builds one by
  its fields] → Only `weir-kinds` builds one.
