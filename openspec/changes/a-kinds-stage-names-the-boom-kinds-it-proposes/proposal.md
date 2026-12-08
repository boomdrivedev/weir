# Proposal

## Why

The person accepted
`an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom`. An
elaboration is a flume kind whose last stage proposes claims to Boom,
and any flume kind may name the Boom kinds that it proposes. A kind's
stage names them with the key `proposes`. flume's
`a-stage-that-proposes-waits-on-the-persons-round-in-boom` makes such a
stage wait on the person's round in Boom.

flume reads its kinds through `weir-kinds` alone
(`the-kind-format-is-weirs-and-read-through-weir-kinds-alone`). Today
`read-kinds` names no `proposes`: it returns the key unread among the
stage's sections and checks nothing of it. So a stage's `proposes` of
the wrong shape reaches flume unrefused, and flume would have to read a
section of the format by itself. `weir-kinds` reads and checks the field
before flume can rely on it.

## What Changes

- `read-kinds` reads a stage's `proposes` into the stage: the kinds of
  claims it proposes, each by its name as written, in the order written,
  none when left out, and never among the stage's sections.
- A `proposes` that is not an array of strings, or that names a kind by
  an empty string, is refused naming the stage's `proposes` field.
- Any stage may declare it: a conversation or a stage with a
  deliverable, one that waits, repeats or hibernates or not. weir checks
  its shape alone. Which kinds of claims there are, and what a stage
  that proposes does, are the reader's.
- `proposes` on a kind's own table is no field the format names, and is
  returned among the kind's sections.
- The pack's kinds cases say a stage's `proposes` where it declares one,
  and a new case reads a stage that proposes and one that does not.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `kinds`: a stage reads the kinds of claims it proposes, a list of
  names returned as written and none when left out, refused naming the
  field when it is of the wrong shape. A declaration's kinds case gives
  a stage's `proposes`, and the pack holds a case of it.

## Impact

- `crates/weir-kinds/src/kinds.rs`: `Stage` gains `proposes:
  Vec<String>`, read by `read_stage` beside `makes`. `STAGE_FIELDS`
  names `proposes`. `Stage::proposes`' doc and the crate's doc in
  `src/lib.rs` say what the field holds.
- `crates/weir-kinds/src/tests`: `read.rs` and `refuse.rs` gain the
  scenarios' tests, with fixtures of their own under `tests/fixtures/`.
  `pack.rs`' `ExpectStage` reads `proposes`, and `kind_differences`
  holds it against the stages read.
- `pack/kinds/a-stage-that-proposes`: a new case citing 53 and 58.
- `crates/weir`: unchanged. `weir check` lists a stage's name and end,
  and no other setting of it.
- `pack/clauses.toml` is unchanged: the case cites clauses the index
  already holds.
- `crates/weir-resident/src/tests/end.rs`: the test
  `livestores_lock_still_held_at_the_bound` waits until LiveStore's lock
  is free before it opens the store again. Another test's child, forked
  while the store was open, can hold a copy of the lock after the test's
  own child lets go
  (`a-stores-end-looks-at-livestores-lock-on-the-blocking-pool`). The
  store's code is unchanged.
- flume reads `Stage::proposes` when it moves its pin of `weir-kinds`
  past this change. That work is flume's.
