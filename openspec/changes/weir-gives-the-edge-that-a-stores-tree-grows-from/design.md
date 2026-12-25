# Design

## Context

See proposal.md for the motivation. `Edge` stands private in `crates/weir-tree/src/lib.rs`, with `of`, `push` and `root`. `chain_of` alone uses it, and `proved` reads its roots through `chain_of`.

Boom's copy is `crates/judge/src/tree.rs`, read at its `origin/main`, 51b7e5fc. It keeps a row for each subtree, its level and its hash, and for each event it reads the rows, adds the leaf, and writes the rows and the head. It does not check that the rows fit the size.

Claims this design relies on:

- `a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6` and `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: weir's edge is the one edge.
- `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments@de1d4c36d8d4`: a leaf, and a node over two hashes. `leaf` is public already and does not change.
- `no-crate-keeps-state-or-outlives-its-call@0d4a60ac6bb9`: the tool keeps the size and the hashes, and weir keeps nothing.
- `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`: no new doc, message or test names a tool.
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`: the two rules over every size are property tests.

## Goals / Non-Goals

**Goals:**
- One edge, which weir's chain and a tool's store both grow.

**Non-Goals:**
- A change in Boom, which moves its pin and drops its copy in its own change.
- A form in which a tool stores the edge. The tool keeps a number and some hashes in its own tables.
- A check that the hashes are the right ones. See the risks.

## Decisions

### 1. The private type becomes public, as `RightEdge`

```rust
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RightEdge { /* private fields */ }

impl RightEdge {
    pub fn of(size: u64, subtrees: &[TreeHash]) -> Result<RightEdge, String>;
    pub fn push(&mut self, leaf: TreeHash);
    pub fn size(&self) -> u64;
    pub fn subtrees(&self) -> &[TreeHash];
    pub fn root(&self) -> TreeHash;
}
```

- The fields stay private, so an edge whose size does not fit its hashes cannot be made.
- The hashes stand along the right edge of RFC 9162's tree, where each new leaf joins, and the name says so outside the crate. RFC 9162 itself has no name for them. `Edge` goes, and `chain_of` uses `RightEdge`, so there is one type.
- `RightEdge::default()` is the tree of no event, equal to `RightEdge::of(0, &[])`.
- `push` takes a leaf, which `leaf` gives for an event. The edge knows no event, so the caller holds the events to their order, as `chain_of` does.
- The hashes go largest first, the order that a document's `before` has. A tool that keeps them by level reads them from the highest level down. The levels are the bits set in the size.

Not taken: a function that takes a size, hashes and a leaf and gives all three answers at once. It would be a second way in beside the type that the chain uses, and would not give the root of an empty tree. Not taken: hashes with their levels, since the size gives the levels.

### 2. The refusal is words

`of` gives `Err(String)`, as `TreeHash::parse` and `HeadKey::parse` do in the same crate: "a tree of 5 leaves is kept as 2 hashes, not 1". The word is `hash` for one: "a tree of 4 leaves is kept as 1 hash, not 2".

`chain_of` keeps its own words for a document whose subtrees do not fit, since they name the event, and today's answers stay. It reads only that `of` refused.

### 3. A full tree

A tree holds at most `u64::MAX` leaves. `push` onto a tree of that size panics before it changes the edge, in every build, and its doc says so under `# Panics`. Without the check, a release build would wrap the size to 0 and keep a hash beside it. No store reaches that size, so a result that every caller has to handle is not taken.

### 4. Where the tests stand

`crates/weir-tree/tests/edge.rs` is compiled outside the crate, so it proves that a tool can reach the calls. The rest stand in `crates/weir-tree/src/tests/edge.rs`, beside `mth`, RFC 9162's root written apart from the edge. The tests of the chain and the proofs that stand today pass with no edit but the type's name in `src/tests/chain.rs`, which proves that today's answers stay. Among them, `chain_root_at_each_size_is_rfc_9162s` holds the edge to the published vectors of RFC 9162's tree, one leaf at a time, from no leaf and from each size.

## Risks / Trade-offs

- [A tool gives the right number of hashes, but wrong ones or in the wrong order] → weir cannot see it from the size, and `of`'s doc says so. The root is then wrong, and the store's signed head shows it, as a document's subtrees are held to a head.
- [`proptest` brings a random source] → it is a dev-dependency, which `tree:build-wasm` does not build. `weir-duration` has the same two.
