# Proposal

## Why

The accepted rule `a-released-schema-version-only-grows@7420e75352dd`
counts a change to an example, a comment or a description that leaves
the schema the same as no break of a stable version. weir-schema's
stable check, and through it `weir schema compare`'s set compare, hold
each file of a stable version to its JSON value with its notes in it, so
a stable version whose description or example is mended is refused, and
the cloud's gate, its deploy and a publish onto `stable` refuse it with
it.

## What Changes

- The stable check takes each `description`, `examples` and `$comment`
  out of an event's file and of a version's shared definitions, at the
  schema's root and in each schema beneath it, before it compares the
  two files. A change of a note alone passes, and gives no growth.
- A property or a definition is never taken out by its name, so a
  property named `description` that is removed still fails. `title`,
  and every keyword but the three notes, is compared as now.
- The set compare holds each stable version as the stable check does,
  so `weir schema compare` passes a stable version whose notes alone
  changed.
- The property tests of the stable check and of the set compare
  generate notes on events, shared definitions, properties and
  definitions, a property and a definition named as a note, and edits
  that change a note, and hold that a change of a note passes while any
  other change of a stable version is refused.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `stable-schema-versions`: the check compares each schema with its
  notes taken out.
- `schema-sets`: the set compare passes a stable event whose notes alone
  changed, and its property test changes notes.

## Impact

- `crates/weir-schema`: `stable.rs` (the notes taken out before the
  compare), `check.rs` (the keywords whose values are schemas, named
  once for the schema's check and the stable check), `lib.rs`'s docs,
  and the unit tests under `src/tests/` (`grown.rs`, `stable_notes.rs`,
  `stable_growth.rs`, `stable_folder.rs`, `set_compare.rs`).
- `weir schema compare` and `weir schema check --stable` change no
  line of their own.
- No new dependency.
