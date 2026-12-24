# Proposal

## New names

- `UnknownKey`: one key of a kind that the kind format does not name, and where it stands.
- `UnknownKey.table`: the path of the table that holds the key, such as `kinds.bump.stages[0]`.
- `UnknownKey.key`: the key as the file writes it.
- `UnknownKey.is_table`: whether the key's value is a table.
- `UnknownKey.suggestion`: the key to write in its place, where the format has one that is close or that took the old key's place.
- `unknown_keys()`: the list of a kind's unknown keys, from a simple kind, a statechart kind, settings given to a kind, or a package's kind.

## Why

A misspelled key in a kind says nothing of itself: with `polcy = "manual"` in place of `policy`, the stage ends without the person that it was to wait for. The tool that runs a kind must refuse such a key (`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a`), and today weir hands it the key among other unread values, with no path and no name to write in its place.

## What Changes

- weir gives, for each kind that it reads, one list of the keys that the kind format does not name. Each entry says which table holds the key, and whether its value is a table.
- An entry names the key to write in its place: the new name of a renamed key, or the format's closest name for that table.
- The list covers every table of the format: a simple kind's own table and its stages, settings given to a kind, and a statechart kind's own table with its regions, states, decisions, effects and transitions.
- weir refuses nothing more than it did. The tool that runs the kind refuses a key of the list. `doc` and `note` are on the list, and the tool lets them stand.
- A key of a state's `params` that the format does not name comes back as written, and is not on the list.
- The values that weir returns unread today stay where they are.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `kinds`: a simple kind, and settings given to a kind, give their unknown keys, each with its table and a suggestion.
- `statechart-kinds`: a statechart kind gives the unknown keys of each of its tables.
- `kind-packages`: a package's kind gives its unknown keys, whichever format it is in.

## Impact

- `crates/weir-kinds`: a new type and a method on four types. No type that a tool reads today changes.
- `crates/weir-policy`: its function `closest` becomes public, and `weir-kinds` depends on the crate, which it already builds through `weir-capture`.
- Flume takes this weir and refuses the keys, in its own change `flume-refuses-a-key-that-a-kind-does-not-have`. design.md lists the other repositories, the files to mend and the order.
