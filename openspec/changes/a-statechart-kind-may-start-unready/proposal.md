# Proposal

## Why

A simple kind says with `starts_unready = true` that its first stage starts
in a place that could not be made ready, as a fix must when the fault is in
the readiness itself. A statechart kind cannot say so: the format leaves the
key among its unread sections. Each next version of a family kind is a
statechart kind (`each-next-version-of-a-family-kind-is-a-statechart-kind@cd599be228f4`),
so a kind that starts unready would lose that with its next version.

## What Changes

- The statechart format takes the key `starts_unready`, with a simple
  kind's meaning and shape: true or false, and false when left out.
- `read-kinds` gives it as a field of the statechart kind, and no longer
  among its sections or its unknown keys. A reader takes it from there and
  parses nothing of the format itself.
- **BREAKING**: a statechart kind whose `starts_unready` is not true or
  false is refused naming the field. Until now it read, the key unread.
- The conformance pack's kinds cases hold the key on a statechart kind.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `statechart-kinds`: a statechart kind reads `starts_unready`, refuses one
  of the wrong shape in its place in the walk, and reads it as a simple kind
  does; a kinds case expects it.

## Impact

- Code: `crates/weir-kinds`, whose `StatechartKind` gains the public field
  `starts_unready`, and `pack/kinds`.
- Readers: weir gives the field and starts no stage. flume, which holds
  places and their readiness, maps every statechart kind as starting ready
  today. It must move its pin of weir and take the field before such a kind
  starts its first stage in a place whose readiness failed. That is a change
  of flume's repository.
- No dependency, no other crate and no kind's content hash changes.
