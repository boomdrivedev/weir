# Verify

Read at `0c939ebd4` on 2026-12-26, by an agent that did not write the change. The checks pass and the work meets the specs, so the change is archived.

## What was merged

The bolt `weirs-tree-grows-one-event-at-a-time` was in the branch already. `origin/main` at `f107dcc80` was merged in with no conflict. Against main, the branch changes `crates/weir-tree`, `Cargo.toml`, `Cargo.lock` and this change's documents alone.

## The checks

`sluice exec bolt/weirs-tree-grows-one-event-at-a-time`, run once with no command, exits 0: 103 tasks pass, 16 of them replayed from earlier passing runs. `tree:test`, `tree:lint`, `tree:build-wasm` and `root:openspec` are among them. No test was run again.

sluice left out the three `weir:dist-*` tasks, which run only in the pool `forge`. They have not run for this head.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 7 of 7 tasks.
- `openspec validate --strict`: valid.

## The requirements

Read against the code and the tests, which passed in the run above. Each requirement and scenario of `store-tree` is met.

| Scenario | Held by |
|---|---|
| A tree of no event | `tests/edge.rs`: `a_tree_of_no_event` |
| One event at a time | `tests/edge.rs`: `one_event_at_a_time` |
| The hashes to keep | `tests::edge::edge_keeps_the_largest_subtree_first` |
| Going on from any size | `tests::edge::edge_goes_on_from_any_size` |
| One hash too few | `tests::edge::refused_with_its_words` |
| A hash for a tree of no event | `tests::edge::refused_with_its_words` |
| Any other number of hashes | `tests::edge::refused_unless_the_number_fits` |

## The read for faults

The change was read once for work lost or repeated, anything stopped for good, a failed check let through, and leaks. None was found, and nothing was mended.

- `RightEdge::push` panics on a tree of `u64::MAX` leaves, before it changes the edge. `chain_of` cannot reach that panic: it refuses any event after that number first, which `chain_to_a_full_tree_takes_no_leaf` holds.
- `RightEdge::of` cannot tell a wrong hash from a right one. Its doc and the design say so, and a signed head of the store shows it.

## Left as it is

The clone's shared `pre-commit` and `commit-msg` hooks are prek's, from an earlier checkout, and this repository declares no hook. A commit in a place with no `.pre-commit-config.yaml` is refused until `PREK_ALLOW_NO_CONFIG=1` is set. The commits of this stage set it, and it skipped no check.
