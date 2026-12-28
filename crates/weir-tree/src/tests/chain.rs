//! A store's chain of events, and the tree's root at each size
//! (each-stores-log-is-proved-by-a-hash-tree).

use serde_json::json;

use super::{document, mth, run};
use crate::{chain_of, leaf, Answer, ChainVerified, RightEdge, TreeHash};

#[test]
fn chain_of_five_events_holds() {
    let events = run(1, 5);
    let leaves: Vec<_> = events.iter().map(leaf).collect();
    let chained = chain_of(&document(events, Vec::new()));
    assert_eq!(
        chained.chain,
        ChainVerified {
            before: 0,
            last: 5,
            at: None,
            answer: Answer::Holds
        }
    );
    for size in 0..=5 {
        assert_eq!(
            chained.roots[&size],
            mth(&leaves[..size as usize]),
            "{size}"
        );
    }
    let json = serde_json::to_value(&chained.chain).unwrap();
    assert_eq!(json, json!({"before": 0, "last": 5, "answer": "holds"}));
}

#[test]
fn chain_with_a_missing_event_fails_at_it() {
    let mut events = run(1, 5);
    events.remove(2);
    events[2].parent = 2;
    let chained = chain_of(&document(events, Vec::new()));
    assert_eq!(chained.chain.at, Some(4));
    assert_eq!(chained.chain.last, 2);
    assert_eq!(
        chained.chain.answer,
        Answer::Fails("event 4 follows event 2".into())
    );
    assert_eq!(chained.roots.keys().copied().collect::<Vec<_>>(), [0, 1, 2]);
    let json = serde_json::to_value(&chained.chain).unwrap();
    assert_eq!(json["answer"], "fails", "{json}");
    assert_eq!(json["why"], "event 4 follows event 2", "{json}");
}

#[test]
fn chain_with_a_wrong_parent_fails_at_it() {
    let mut events = run(1, 5);
    events[2].parent = 1;
    let chained = chain_of(&document(events, Vec::new()));
    assert_eq!(chained.chain.at, Some(3));
    assert_eq!(
        chained.chain.answer,
        Answer::Fails("event 3 names 1 as its parent, not 2".into())
    );
    let first = chain_of(&document(run(5, 6), Vec::new()));
    assert_eq!(first.chain.at, Some(5));
    assert_eq!(
        first.chain.answer,
        Answer::Fails(
            "it holds 0 subtrees before event 5, and the 4 events before it split into 1".into()
        )
    );
}

#[test]
fn chain_from_a_snapshot_holds_from_its_subtrees() {
    let all = run(1, 8);
    let leaves: Vec<_> = all.iter().map(leaf).collect();
    // Events 6 to 8 from the subtrees of the first five, of four
    // leaves and of one.
    let before = vec![mth(&leaves[..4]), leaves[4]];
    let chained = chain_of(&document(all[5..].to_vec(), before.clone()));
    assert_eq!(chained.chain.answer, Answer::Holds);
    assert_eq!(chained.chain.before, 5);
    assert_eq!(chained.chain.last, 8);
    for size in 5..=8 {
        assert_eq!(
            chained.roots[&size],
            mth(&leaves[..size as usize]),
            "{size}"
        );
    }
    assert!(!chained.roots.contains_key(&4));
    // Subtrees that do not fit the size fail the chain at its first
    // event.
    let short = chain_of(&document(all[5..].to_vec(), before[..1].to_vec()));
    assert_eq!(short.chain.at, Some(6));
    assert!(!short.chain.answer.holds());
    let from_one = chain_of(&document(all.clone(), vec![leaves[0]]));
    assert_eq!(from_one.chain.at, Some(1));
    assert!(!from_one.chain.answer.holds());
}

#[test]
fn chain_root_at_each_size_is_rfc_9162s() {
    // transparency-dev/merkle at 29b90f24a06d3f3fc564771b568414cb76227931,
    // testonly/constants.go (Apache-2.0): `LeafInputs`, and
    // `RootHashes` by size from 0, as the cloud's test
    // workers/control-plane/test/store/tree.test.ts copies them.
    let leaf_inputs = [
        "",
        "00",
        "10",
        "2021",
        "3031",
        "40414243",
        "5051525354555657",
        "606162636465666768696a6b6c6d6e6f",
    ];
    let root_hashes = [
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d",
        "fac54203e7cc696cf0dfcb42c92a1d9dbaf70ad9e621f4bd8d98662f00e3c125",
        "aeb6bcfe274b70a14fb067a5e5578264db0fa9b51af5e0ba159158f329e06e77",
        "d37ee418976dd95753c1c73862b9398fa2a2cf9b4ff0fdfe8b30cd95209614b7",
        "4e3bbb1f7b478dcfe71fb631631519a3bca12c9aefca1612bfce4c13a86264d4",
        "76e67dadbcdf1e10e1b74ddc608abd2f98dfb16fbce75277b5232a127f2087ef",
        "ddb89be403809e325750d3d263cd78929c2942b7942a34b77e122c9594a74c8c",
        "5dc9da79a70659a9ad559cb701ded9a2ab9d823aad2f4960cfe370eff4604328",
    ];
    let bytes = |hex: &str| -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    };
    let leaves: Vec<TreeHash> = leaf_inputs
        .iter()
        .map(|input| tlog_tiles::record_hash(&bytes(input)).into())
        .collect();
    let mut edge = RightEdge::default();
    assert_eq!(edge.root().to_string(), root_hashes[0]);
    for (size, leaf) in leaves.iter().enumerate() {
        edge.push(*leaf);
        assert_eq!(edge.root().to_string(), root_hashes[size + 1], "{size}");
    }
    // The edge of each size, given by its subtrees, gives the same
    // root and the same roots after it.
    for size in 0..=leaves.len() {
        let mut subtrees = Vec::new();
        let mut at = 0;
        for bit in (0..u64::BITS).rev() {
            let width = 1usize << bit;
            if size & width != 0 {
                subtrees.push(mth(&leaves[at..at + width]));
                at += width;
            }
        }
        let mut edge = RightEdge::of(size as u64, &subtrees).unwrap();
        assert_eq!(edge.root().to_string(), root_hashes[size], "{size}");
        for (later, leaf) in leaves.iter().enumerate().skip(size) {
            edge.push(*leaf);
            assert_eq!(edge.root().to_string(), root_hashes[later + 1], "{size}");
        }
    }
}
