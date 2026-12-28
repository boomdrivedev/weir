//! The right edge of a store's tree: the hashes to keep, and the tree
//! grown from them (each-stores-log-is-proved-by-a-hash-tree).

use std::panic::{catch_unwind, AssertUnwindSafe};

use proptest::prelude::*;
use serde_json::Value;

use super::{document, event, mth, run};
use crate::{chain_of, leaf, Answer, RightEdge, TreeHash};

#[test]
fn edge_keeps_the_largest_subtree_first() {
    let leaves: Vec<TreeHash> = run(1, 5).iter().map(leaf).collect();
    let mut edge = RightEdge::default();
    for leaf in &leaves {
        edge.push(*leaf);
    }
    assert_eq!(edge.size(), 5);
    assert_eq!(edge.subtrees(), [mth(&leaves[..4]), leaves[4]]);
}

#[test]
fn refused_with_its_words() {
    let hash = TreeHash([1; 32]);
    for (size, given, words) in [
        (5, 1, "a tree of 5 leaves is kept as 2 hashes, not 1"),
        (0, 1, "a tree of 0 leaves is kept as 0 hashes, not 1"),
        (4, 2, "a tree of 4 leaves is kept as 1 hash, not 2"),
    ] {
        assert_eq!(
            RightEdge::of(size, &vec![hash; given]),
            Err(words.to_string())
        );
    }
}

#[test]
fn full_tree_takes_no_leaf() {
    let hash = TreeHash([1; 32]);
    let mut edge = RightEdge::of(u64::MAX, &[hash; 64]).unwrap();
    let before = edge.clone();
    let pushed = catch_unwind(AssertUnwindSafe(|| edge.push(hash)));
    assert!(pushed.is_err());
    assert_eq!(edge, before);
}

/// A document whose events go on past the last number fails at the event
/// after it, and never pushes onto a full tree.
#[test]
fn chain_to_a_full_tree_takes_no_leaf() {
    let last = event(u64::MAX, Value::Null);
    let mut wrapped = event(1, Value::Null);
    wrapped.number = 0;
    wrapped.parent = u64::MAX;
    let before = vec![TreeHash([1; 32]); 63];
    let chained = chain_of(&document(vec![last, wrapped], before));
    assert_eq!(chained.chain.last, u64::MAX);
    assert_eq!(chained.chain.at, Some(0));
    assert_eq!(
        chained.chain.answer,
        Answer::Fails("event 0 follows event 18446744073709551615".into())
    );
}

/// The number of perfect subtrees that RFC 9162 splits `size` into, the
/// largest that fits taken first.
fn split(mut size: u64) -> usize {
    let mut subtrees = 0;
    while size > 0 {
        size -= 1 << size.ilog2();
        subtrees += 1;
    }
    subtrees
}

proptest! {
    // Any leaves, stopped at any size from none to all of them
    // (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn edge_goes_on_from_any_size(
        (leaves, stop) in prop::collection::vec(any::<[u8; 32]>().prop_map(TreeHash), 0..=70)
            .prop_flat_map(|leaves| {
                let sizes = 0..=leaves.len();
                (Just(leaves), sizes)
            }),
    ) {
        let mut whole = RightEdge::default();
        for leaf in &leaves[..stop] {
            whole.push(*leaf);
        }
        let mut again = RightEdge::of(whole.size(), whole.subtrees()).unwrap();
        prop_assert_eq!(again.size(), stop as u64);
        prop_assert_eq!(whole.root(), mth(&leaves[..stop]));
        prop_assert_eq!(again.root(), mth(&leaves[..stop]));
        for size in stop + 1..=leaves.len() {
            whole.push(leaves[size - 1]);
            again.push(leaves[size - 1]);
            prop_assert_eq!(whole.root(), mth(&leaves[..size]));
            prop_assert_eq!(again.root(), mth(&leaves[..size]));
        }
        prop_assert_eq!(again, whole);
    }

    // Any size, small ones and the greatest among them, with any number of
    // hashes, the one that fits among them
    // (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn refused_unless_the_number_fits(
        (size, given) in prop_oneof![0..=70_u64, any::<u64>(), Just(u64::MAX)]
            .prop_flat_map(|size| (Just(size), prop_oneof![0..=65_usize, Just(split(size))])),
    ) {
        let hashes = vec![TreeHash([1; 32]); given];
        match RightEdge::of(size, &hashes) {
            Ok(edge) => {
                prop_assert_eq!(given, split(size));
                prop_assert_eq!(edge.size(), size);
                prop_assert_eq!(edge.subtrees(), hashes);
            }
            Err(_) => prop_assert_ne!(given, split(size)),
        }
    }
}
