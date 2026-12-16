# Proposal

## Why

The person chose on 2026-12-15 that a schema version production speaks
only grows, over a new version for each change
(`a-released-schema-version-only-grows@7420e75352dd`). The accepted
decisions `weir-checks-and-publishes-each-schema-set@56adb9f3c08e` and
`weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names@9d3c770ef906`
make `weir schema compare` and weir-schema's stable check hold each
stable version to growth. Both still hold it to its folder byte for
byte, so they refuse a new event, a new optional property or a new
shared definition, and the cloud's gate, its deploy and a publish onto
`stable` would refuse each growth that the rule allows.

## What Changes

- weir-schema's stable check holds each carried version to growth:
  each file and each definition that the stable release held stays the
  same, and the version may gain an event's file, a property of an
  event that the event does not require, or a shared definition. A file
  removed, or any other difference, fails, naming the version and the
  file, as now.
- The set compare holds each version of each schema of a stable set to
  growth in the same way, naming the schema, the version and the file
  of each difference. A publish onto `stable` runs it, so a grown stable
  version lands where the beta check passes.
- The answer of each check lists what each version grew by: each event,
  property and shared definition that it gained, in order.
- **BREAKING** `weir schema compare` writes, where no stable version
  changed other than by growth, a line naming the stable set and how many versions
  it compared, in new words, then one line for each growth. Its exit
  codes and its lines on standard error stay as they are.
- `weir schema check --stable` passes a carried version that only grew,
  and writes nothing on standard output, as now.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `stable-schema-versions`: each carried version is held to growth,
  not to its bytes, and the check gives what each version grew by.
- `schema-sets`: the set compare holds each stable version to growth,
  gives what each version grew by, and a publish onto `stable` lands a
  grown version.
- `weir-command`: `weir schema check --stable` passes a version that
  only grew, and `weir schema compare` lists each growth.

## Impact

- `crates/weir-schema`: `stable.rs` (the growth of a file, the answer's
  growth), `set.rs` (the set compare's growth), `lib.rs`'s exports and
  docs, the crate's description, the unit tests under `src/tests/`
  (`stable_*`, `set_*`) and `tests/sets.rs`.
- `crates/weir`: `main.rs` (`weir schema compare`'s lines, the docs and
  the usage), the crate's description, and `src/tests/schema.rs`.
- No new dependency: weir-schema already takes `serde_json` and
  `proptest`.
- The docs that cite `a-released-schema-version-never-changes`, which
  `a-released-schema-version-only-grows` supersedes, cite the new claim.
- boomdrive-cloud's gate and deploy run `weir schema compare` as they
  do; they need no change of their own for growth to pass.
