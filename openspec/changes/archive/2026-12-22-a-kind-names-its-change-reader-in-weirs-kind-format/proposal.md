# Proposal

## Why

A kind's prompts run one task system's commands, so the kind and the
change reader that reads its change belong together. The person decided on
2026-12-20 that a kind names its change reader by the plugin that gives
it, with one key of weir's kind format
(`a-kind-names-its-change-reader-by-the-plugin-that-gives-it@dfdd017f10f8`).
plugin-openspec now gives the first change reader, in its
`flume/change-reader.toml`. weir's format does not know the key yet:
`change_reader = "openspec"` falls into a kind's unread sections, and a
wrong value reads without a word.

## What Changes

- Both formats, the simple kind and the statechart kind, take the key
  `change_reader`: the name of the plugin that gives the kind's change
  reader, as `change_reader = "openspec"`. A read returns it as written,
  and no longer among the kind's unread sections.
- A `change_reader` that is not a plugin's name, such as a path, an empty
  string or a number, is refused naming the field.
- A kind that leaves it out is returned with none, with no default. Such
  a kind reads no change.
- A table that holds `agents` and `change_reader` declares a kind, and is
  no longer read as settings.
- A package may name a change reader. The name is no part of the package:
  it resolves on the host, as a stage's skills do
  (`a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself@376db3fc4bbd`).
- A lock of kinds records nothing of the plugin. The name is held by the
  package's content hash alone, as bytes of its `kind.toml`.
- The conformance pack's kinds cases hold the key in both formats, in a
  package, and refused.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `kinds`: a simple kind reads `change_reader`, refuses one that is no
  plugin's name, and is declared by it beside `agents`; the pack's cases
  hold it.
- `statechart-kinds`: a statechart kind reads and refuses the same key,
  last in its walk. The order within a region becomes a requirement of
  its own, with its meaning unchanged, since the requirement that held it
  has no room for the key under OpenSpec's 500 characters.
- `kind-packages`: a package names its change reader by a plugin's name
  and no part of it.
- `kind-locks`: a lock records a kind that names a change reader by its
  identity and hash alone.

## Impact

- Code: `crates/weir-kinds`, whose `Kind` and `StatechartKind` each gain
  the public field `change_reader`, and `pack/kinds`.
- Readers: flume takes the field to resolve the plugin on the host. A
  kind that already holds a well-formed `change_reader` finds it in the
  field and not in `sections`.
- No dependency, no other crate and no output of `weir check` changes.
