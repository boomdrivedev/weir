//! A host's take of its account ledger's head: the judge of each head
//! against the copy's synced events and the last head taken, as one
//! property test (ledger-heads,
//! a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
//! a-rule-over-every-input-is-one-property-test).

use proptest::prelude::*;
use serde_json::json;
use weir_tree::{leaf, Event, TreeHash};

use crate::ledger_head::{judged, HeadAt, Judged};

/// The event `number` of a ledger's log, with the arguments `args`.
fn logged(number: u64, args: u64) -> Event {
    Event {
        number,
        parent: number - 1,
        name: "v1.NoteWritten".into(),
        args: json!({"id": format!("note-{number}"), "text": args}),
        client: "client-1".into(),
        session: "session-1".into(),
    }
}

/// The root of the tree over `leaves`, as RFC 9162's MTH defines it,
/// written apart from the tree's crate's edge.
fn mth(leaves: &[TreeHash]) -> TreeHash {
    match leaves {
        [] => TreeHash(sha256(&[])),
        [one] => *one,
        _ => {
            let k = 1 << (leaves.len() - 1).ilog2();
            let (left, right) = (mth(&leaves[..k]), mth(&leaves[k..]));
            TreeHash(sha256(&[&[1u8][..], &left.0, &right.0].concat()))
        }
    }
}

/// The SHA-256 of `bytes`.
fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::{Digest as _, Sha256};
    Sha256::digest(bytes).into()
}

/// The head at `size` over `log`.
fn head_over(log: &[Event], size: usize) -> HeadAt {
    let leaves: Vec<TreeHash> = log[..size].iter().map(leaf).collect();
    HeadAt {
        size: size as u64,
        root: mth(&leaves),
    }
}

/// A head over a log: the size, whether it is over the log with one event
/// changed, and which event.
#[derive(Debug, Clone)]
struct Drawn {
    size: usize,
    changed: Option<usize>,
}

/// The head `drawn` over `log`, of which the changed log changes one
/// event's arguments.
fn head_of(log: &[Event], drawn: &Drawn) -> HeadAt {
    let size = drawn.size.min(log.len());
    match drawn.changed {
        None => head_over(log, size),
        Some(at) => {
            let mut changed = log.to_vec();
            if let Some(event) = changed.get_mut(at % log.len().max(1)) {
                event.args = json!({"changed": true});
            }
            head_over(&changed, size)
        }
    }
}

fn drawn() -> impl Strategy<Value = Drawn> {
    (0usize..=8, proptest::option::of(0usize..8))
        .prop_map(|(size, changed)| Drawn { size, changed })
}

proptest! {
    /// For every log, every last head or none and every new head, each over
    /// the log or over a log with one event changed, at any size up to the
    /// log's, the judge takes the new head exactly where the copy's events
    /// give both roots and the new head is the larger, keeps the last
    /// exactly where they give both and the new head is no larger, and
    /// refuses otherwise, naming each root they do not give.
    #[test]
    fn any_log_and_any_two_heads(
        args in proptest::collection::vec(0u64..4, 0..8),
        last in proptest::option::of(drawn()),
        new in drawn(),
    ) {
        let log: Vec<Event> = args
            .iter()
            .enumerate()
            .map(|(at, args)| logged(at as u64 + 1, *args))
            .collect();
        let last = last.map(|last| head_of(&log, &last));
        let new = head_of(&log, &new);
        let gives = |head: &HeadAt| head_over(&log, head.size as usize) == *head;
        let mut unproduced = Vec::new();
        if !gives(&new) {
            unproduced.push(new);
        }
        if let Some(last) = last.filter(|last| !gives(last)) {
            unproduced.push(last);
        }
        let expected = if !unproduced.is_empty() {
            Judged::Refused { unproduced }
        } else if last.is_some_and(|last| new.size <= last.size) {
            Judged::Kept
        } else {
            Judged::Taken
        };
        prop_assert_eq!(judged(&log, last, new), expected);
    }
}
