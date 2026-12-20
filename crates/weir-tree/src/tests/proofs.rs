//! Each head held to the events or tied by a consistency proof to a head
//! that holds, and each event held alone tied by an inclusion proof
//! (each-stores-log-is-proved-by-a-hash-tree).

use serde_json::json;

use super::{consistency, eight, head_over, mth, stage, timber, DOMAIN};
use crate::{leaf, proved, Answer, HeadVerified, Included, IncludedVerified, TreeHash};

#[test]
fn proof_head_over_the_held_events_holds() {
    let (events, leaves, _) = eight();
    let document = timber(
        events[..5].to_vec(),
        Vec::new(),
        vec![head_over(&leaves[..3]), head_over(&leaves[..5])],
    );
    let proved = proved(&document, DOMAIN, &[stage()]);
    assert_eq!(proved.chain.answer, Answer::Holds);
    assert_eq!(
        proved.heads,
        [
            HeadVerified {
                size: Some(3),
                root: Some(mth(&leaves[..3])),
                answer: Answer::Holds
            },
            HeadVerified {
                size: Some(5),
                root: Some(mth(&leaves[..5])),
                answer: Answer::Holds
            },
        ]
    );
    let json = serde_json::to_value(&proved.heads[0]).unwrap();
    assert_eq!(json["answer"], "holds", "{json}");
    assert_eq!(json["size"], 3, "{json}");
}

#[test]
fn proof_head_after_an_altered_event_fails() {
    let (mut events, leaves, _) = eight();
    events[1].args = json!({"n": "altered"});
    let altered: Vec<TreeHash> = events.iter().map(leaf).collect();
    let document = timber(
        events[..5].to_vec(),
        Vec::new(),
        vec![head_over(&leaves[..3])],
    );
    let proved = proved(&document, DOMAIN, &[stage()]);
    assert_eq!(proved.chain.answer, Answer::Holds);
    assert_eq!(
        proved.heads[0].answer,
        Answer::Fails(format!(
            "its root is {}, and the events give {} at size 3",
            mth(&leaves[..3]),
            mth(&altered[..3])
        ))
    );
}

#[test]
fn proof_earlier_head_holds_by_consistency() {
    let (events, leaves, stored) = eight();
    // Events 5 to 8 from a head at size 4, a head at size 2 before it
    // and one at size 8 after.
    let mut document = timber(
        events[4..].to_vec(),
        vec![mth(&leaves[..4])],
        vec![head_over(&leaves[..2]), head_over(&leaves[..4])],
    );
    document.consistency = vec![consistency(&stored, 2, 4)];
    let answer = proved(&document, DOMAIN, &[stage()]);
    assert_eq!(answer.chain.answer, Answer::Holds);
    assert_eq!(answer.heads[0].answer, Answer::Holds);
    assert_eq!(answer.heads[1].answer, Answer::Holds);
    // Either way round, and through a head that a proof tied.
    let mut document = timber(
        events[..2].to_vec(),
        Vec::new(),
        vec![
            head_over(&leaves[..6]),
            head_over(&leaves[..2]),
            head_over(&leaves[..8]),
        ],
    );
    document.consistency = vec![consistency(&stored, 6, 8), consistency(&stored, 2, 6)];
    let answer = proved(&document, DOMAIN, &[stage()]);
    assert!(answer.heads.iter().all(|h| h.answer.holds()), "{answer:?}");
}

#[test]
fn proof_head_with_no_proof_is_unproved() {
    let (events, leaves, stored) = eight();
    let mut document = timber(
        events[4..].to_vec(),
        vec![mth(&leaves[..4])],
        vec![head_over(&leaves[..2]), head_over(&leaves[..4])],
    );
    document.consistency = vec![consistency(&stored, 3, 4)];
    let answer = proved(&document, DOMAIN, &[stage()]);
    assert_eq!(answer.heads[0].size, Some(2));
    assert_eq!(
        answer.heads[0].answer,
        Answer::Unproved("no consistency proof ties it to a head that holds".into())
    );
    assert_eq!(answer.heads[1].answer, Answer::Holds);
    let json = serde_json::to_value(&answer.heads[0]).unwrap();
    assert_eq!(json["answer"], "unproved", "{json}");
}

#[test]
fn proof_changed_consistency_hash_fails() {
    let (events, leaves, stored) = eight();
    let mut document = timber(
        events[4..].to_vec(),
        vec![mth(&leaves[..4])],
        vec![head_over(&leaves[..2]), head_over(&leaves[..4])],
    );
    let mut changed = consistency(&stored, 2, 4);
    changed.proof[0].0[0] ^= 1;
    document.consistency = vec![changed];
    let answer = proved(&document, DOMAIN, &[stage()]);
    assert_eq!(
        answer.heads[0].answer,
        Answer::Fails(
            "the consistency proof from size 2 to size 4 does not check: invalid transparency proof"
                .into()
        )
    );
    assert_eq!(answer.heads[1].answer, Answer::Holds);
}

#[test]
fn proof_event_held_alone_holds() {
    let (events, leaves, stored) = eight();
    let mut document = timber(
        events[4..].to_vec(),
        vec![mth(&leaves[..4])],
        vec![head_over(&leaves[..4])],
    );
    let path = tlog_tiles::prove_record(4, 1, &stored).unwrap();
    document.included = vec![Included {
        event: events[1].clone(),
        size: 4,
        path: path.into_iter().map(TreeHash::from).collect(),
    }];
    let answer = proved(&document, DOMAIN, &[stage()]);
    assert_eq!(
        answer.included,
        [IncludedVerified {
            event: 2,
            size: 4,
            answer: Answer::Holds
        }]
    );
    // The same proof for another event does not check.
    document.included[0].event = events[2].clone();
    let answer = proved(&document, DOMAIN, &[stage()]);
    assert_eq!(
        answer.included[0].answer,
        Answer::Fails(
            "its inclusion proof at size 4 does not check: invalid transparency proof".into()
        )
    );
}

#[test]
fn proof_event_at_a_size_with_no_head_fails() {
    let (events, leaves, stored) = eight();
    let mut document = timber(
        events[4..].to_vec(),
        vec![mth(&leaves[..4])],
        vec![head_over(&leaves[..4])],
    );
    let path = tlog_tiles::prove_record(6, 1, &stored).unwrap();
    document.included = vec![Included {
        event: events[1].clone(),
        size: 6,
        path: path.into_iter().map(TreeHash::from).collect(),
    }];
    let answer = proved(&document, DOMAIN, &[stage()]);
    assert_eq!(
        answer.included,
        [IncludedVerified {
            event: 2,
            size: 6,
            answer: Answer::Fails("no head that holds is at size 6".into())
        }]
    );
}

#[test]
fn proof_subtrees_that_no_head_gives_fail_the_chain() {
    let (events, leaves, _) = eight();
    let other = TreeHash([1; 32]);
    let document = timber(
        events[4..].to_vec(),
        vec![other],
        vec![head_over(&leaves[..4])],
    );
    let answer = proved(&document, DOMAIN, &[stage()]);
    assert_eq!(answer.chain.at, Some(5));
    assert_eq!(
        answer.chain.answer,
        Answer::Fails(format!(
            "no head that holds at size 4 has the root {other} of the subtrees before it"
        ))
    );
    assert!(!answer.heads[0].answer.holds());
    // With no head at their size at all.
    let document = timber(events[4..].to_vec(), vec![mth(&leaves[..4])], Vec::new());
    assert_eq!(proved(&document, DOMAIN, &[stage()]).chain.at, Some(5));
}
