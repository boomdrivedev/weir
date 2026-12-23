# Proposal

## Why

A kind says who ends a stage in four ways: `conversation`, `proposes`, `wait` on the stage after it, and an elaboration section's `ending`. Boom now holds one way, a stage's `policy` (`a-stages-end-takes-the-policy-auto-or-manual@9efa228121b6`), and weir owns the kind format, so no other tool can take it until weir reads it.

## What Changes

- A stage gives `policy`, `auto` or `manual`, in a simple kind as a key of the stage and in a statechart kind in the state's `params`. Left out, it is `auto`.
- A stage can deliver `claims`. **BREAKING**: `plan` is no deliverable.
- A stage gives `repository_rules`, `true` or `false`, and `false` when left out.
- A kind of either format that lands gives `lands_as`, the Conventional Commits type of its merges.
- **BREAKING**: the formats refuse `conversation`, `proposes`, `wait` and `ending`, each by its name and with the key that now says it.
- **BREAKING**: the formats refuse an `auto` stage with no deliverable, an `auto` stage that delivers `claims`, a `manual` stage that lists several agents or repeats, and a `repository_rules` that is not a bool. Each refusal names the kind, the stage and the key.
- A kind in the new form reads alike in both formats, and the pack holds a case of it and of each refusal.
- `weir check` lists `manual` where a person ends a stage, and what a kind lands as. It lists no elaboration ending.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `kinds`: a simple kind's stage reads `policy`, `claims` and `repository_rules`, its kind `lands_as`; the retired keys and the ends that cannot work are refused; `weir check` and the pack's cases follow.
- `statechart-kinds`: a state's `params` read and refuse the same keys, and the kind `lands_as`.

## Impact

- `crates/weir-kinds`: the types that a reader takes change. A stage has a policy and an optional deliverable in place of its end, and no `proposes` or `wait`; an elaboration has no ending.
- `crates/weir`: the listing of `weir check`.
- `pack/kinds` and the crate's fixtures: each declaration that holds a retired key.
- flume and headwater read kinds through `weir-kinds` at a pinned revision, so each takes the new form when it moves its pin.
