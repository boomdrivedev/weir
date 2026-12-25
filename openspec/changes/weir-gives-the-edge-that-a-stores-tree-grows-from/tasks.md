# Tasks

One agent works these in order, reading this change (proposal, design, specs). `tree:test-files` passes what follows `--` to `cargo test -p weir-tree`, so `-- <name>` runs the tests whose path holds `<name>`, and a check passes only where it ran at least one test. Each check runs in weir's devenv shell, as written, one at a time, and waits while `uptime` shows a load above 45. No doc, message or test names a tool of the family.

## 1. The edge

- [x] 1.1 `Edge` in `crates/weir-tree/src/lib.rs` becomes the public `RightEdge`, its fields private, with the five calls of the design's decision 1, each with its doc. `of` refuses with the words of decision 2, and its doc says that it cannot tell a wrong hash. `chain_of` uses the same type and keeps its own words, and no `Edge` is left. Today's tests change in the type's name alone, in `src/tests/chain.rs`, where `chain_root_at_each_size_is_rfc_9162s` holds the type to RFC 9162's published vectors, one leaf at a time. True when `devenv shell -- sluice exec bolt/weirs-tree-grows-one-event-at-a-time -- moon run tree:test-files -- tests::chain` passes.
- [x] 1.2 A tool outside the crate grows a tree from what it kept. `crates/weir-tree/tests/edge.rs` holds `a_tree_of_no_event` and `one_event_at_a_time`, the two scenarios of those names, through the crate's public names alone: the second makes a new `RightEdge` from the size and the hashes for each event, and holds each root to `chain_of`'s. True when `devenv shell -- sluice exec bolt/weirs-tree-grows-one-event-at-a-time -- moon run tree:test-files -- --test edge` passes.
- [x] 1.3 The hashes read back are those to keep, at every size. `proptest` is a dev-dependency of `weir-tree`, from the workspace, and `Cargo.lock` follows. `crates/weir-tree/src/tests/edge.rs`, named in `src/tests/mod.rs`, holds `edge_keeps_the_largest_subtree_first`, the scenario "The hashes to keep", and the property test `edge_goes_on_from_any_size`, over any leaves and any size to stop at, which holds each root to `mth`. True when `devenv shell -- sluice exec bolt/weirs-tree-grows-one-event-at-a-time -- moon run tree:test-files -- tests::edge` passes.
- [x] 1.4 A size that does not fit its hashes is refused. `src/tests/edge.rs` also holds `refused_with_its_words`, the whole words for size 5 with one hash, size 0 with one and size 4 with two, and the property test `refused_unless_the_number_fits`, over any size and any number of hashes from 0 to 65. True when `devenv shell -- sluice exec bolt/weirs-tree-grows-one-event-at-a-time -- moon run tree:test-files -- tests::edge::refused` passes.
- [x] 1.5 `push` onto a tree of `u64::MAX` leaves panics before it changes the edge, in every build, and its doc says so (design, decision 3). `src/tests/edge.rs` holds `full_tree_takes_no_leaf`, which catches the panic and finds the edge as it was. True when `devenv shell -- sluice exec bolt/weirs-tree-grows-one-event-at-a-time -- moon run tree:test-files -- full_tree_takes_no_leaf` passes.
- [ ] 1.6 The crate still builds for wasm32-unknown-unknown, with `proptest` a dev-dependency alone. True when `devenv shell -- sluice exec bolt/weirs-tree-grows-one-event-at-a-time -- moon run tree:build-wasm` passes.

## 2. The words about the crate

- [ ] 2.1 The doc at the top of `crates/weir-tree/src/lib.rs`, the `description` in `crates/weir-tree/Cargo.toml` and the crate's lines in the comment of the root `Cargo.toml` say that a tool grows a store's tree from its edge, one event at a time. `devenv shell -- treefmt` has run over the files touched, and clippy finds nothing in the crate. True when `devenv shell -- sluice exec bolt/weirs-tree-grows-one-event-at-a-time -- moon run tree:lint` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that `store-tree` holds its requirements.
- Boom moves its pin of weir, takes `weir-tree` and drops its own copy, in a change of its own.
