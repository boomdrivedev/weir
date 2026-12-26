# Proposal

## New names

- `weir_tree::RightEdge`: the few hashes from which a store's tree grows, with the tree's size. The type stands in weir today as `Edge`, private to its crate.
- `RightEdge::of`, `RightEdge::push` and `RightEdge::root`: its three calls of today, public. `of` takes a size and the hashes kept, `push` adds the next event's hash, and `root` gives the tree's root.
- `RightEdge::size` and `RightEdge::subtrees`: two new calls, which read back what a tool keeps between two reads.

## Why

A tool that keeps a store's log grows its hash tree by one event at each write, from the few hashes that it kept. weir has this code and keeps it private, so Boom holds a copy of its own. One capability has one owner (`a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`, `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`), and weir already owns the tree.

## What Changes

- A tool gives weir the tree's size and the hashes that it kept, adds the next event's hash, and reads back the hashes to keep and the tree's root. A tree of no event has a root too.
- weir refuses a size that does not fit its hashes, and says how many hashes the size needs and how many it was given.
- weir's own proofs go on using the same code, and every answer that weir gives today stays as it is.

Nothing breaks. Boom drops its copy in a change of its own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-tree`: a tool grows a store's tree one event at a time from what it kept, and a size that does not fit its hashes is refused.

## Impact

- Code: `crates/weir-tree` alone. `proptest`, which the workspace already holds, becomes a dev-dependency of it.
- Tools: a tool that needs the edge takes `weir-tree` at a revision that holds this change. Nothing changes for a tool that does not.
- Data: no record, no wire form and no leaf changes.
