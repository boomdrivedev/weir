# Proposal

## Why

A host on an older schema set stops at an event that it does not know,
unless the event's schema marks it as one that the host may pass over
(`each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`).
weir's check of a store's schema refuses that mark today, as a keyword
outside its set, so no store can use it.

## What Changes

- An event's file can hold `x-skippable: true` at its root
  (`a-stores-schema-holds-one-file-for-each-event-with-its-permission@eb0b0d58c48e`).
  An event with no mark is critical, as every event is today. weir
  refuses any other value of the mark, the mark in any other place, and
  the mark on a body of a schema of calls.
- The code that weir generates from a store's schema keeps the mark: the
  Rust lists the events that are marked, and the TypeScript maps each
  event to its mark.
- The stable check and the set compare refuse a mark that is put on or
  taken off an event of a version that production speaks
  (`a-released-schema-version-only-grows@0255d45b5e20`). An event that
  joins such a version can come with the mark.
- A published set holds each file with its mark
  (`weir-checks-and-publishes-each-schema-set@1cb3ae96ca24`).
- A store's copy of a weir record can hold the mark: the mark is the
  store's own, as its permission is.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-schema`: an event's file can mark the event skippable, and a
  copy of a weir record is compared without the mark.
- `call-schema`: a body holds no mark.
- `schema-generation`: the Rust and the TypeScript of a store give each
  event's mark.
- `stable-schema-versions`: a stable event's mark never changes.
- `schema-sets`: the set compare and a publish onto `stable` refuse a
  changed mark, and a publish keeps the mark.

## Impact

- `crates/weir-schema`: the check of the form, the hold of a weir
  record's copies, the documents, the Rust, the emitter's bundle, the
  test schema and the tests.
- `packages/schema-effect`: the emitter, its committed output and its
  tests.
- `crates/weir-ledger` and `crates/weir-resident`: their generated Rust,
  written again.
- `README.md`: its line of `weir-schema`.
- Each tool that generates code from a store's schema writes it again
  when it takes this weir, since `mod.rs` and each `v<N>.ts` gain the
  marks. That work is each tool's, in its own repository.
- No dependency changes.
