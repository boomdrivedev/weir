//! The judge of a store's history against the ledger's head, as one
//! property test over every history, every ledger head over it or over a
//! history with one event changed, at any size up to past the history's
//! length, and every loss entry that names that head or another
//! (restored-histories, "Each judge follows the rule for every history",
//! a-rule-over-every-input-is-one-property-test).

use proptest::prelude::*;
use serde_json::json;
use weir_tree::Event;

use crate::ledger_head::HeadAt;
use crate::restored::{judged, Judged};
use crate::tests::ledger_head::{head_over, logged};

/// A head over a log: its size, and the event whose arguments a changed
/// log changes, where it is over a changed log.
#[derive(Debug, Clone)]
struct Drawn {
    size: usize,
    changed: Option<usize>,
}

fn drawn() -> impl Strategy<Value = Drawn> {
    (0usize..=12, proptest::option::of(0usize..12))
        .prop_map(|(size, changed)| Drawn { size, changed })
}

/// The head `drawn` over `log`, at most its length, of which the changed
/// log changes one event's arguments.
fn head_of(log: &[Event], drawn: &Drawn) -> HeadAt {
    let size = drawn.size.min(log.len());
    let mut over = log.to_vec();
    if let Some(at) = drawn.changed {
        if let Some(event) = over.get_mut(at % log.len().max(1)) {
            event.args = json!({"changed": true});
        }
    }
    head_over(&over, size)
}

proptest! {
    /// For every history, a log that the history begins and that can run
    /// past it, a ledger head over that log or over it with one event
    /// changed, and loss entries that name that head or other heads, the
    /// judge lets the store stand exactly where an entry names the head,
    /// or where the head's size is at most the history's and the history
    /// gives its root; refuses exactly where neither holds and the size is
    /// at most the history's, naming the history's root at that size; and
    /// otherwise answers that the store is behind, at the history's head.
    #[test]
    fn any_history_and_any_ledger_head(
        history in proptest::collection::vec(0u64..4, 0..8),
        after in proptest::collection::vec(0u64..4, 0..5),
        ledger in drawn(),
        others in proptest::collection::vec(drawn(), 0..3),
        names in any::<bool>(),
        at in 0usize..4,
    ) {
        let log: Vec<Event> = history
            .iter()
            .chain(&after)
            .enumerate()
            .map(|(at, args)| logged(at as u64 + 1, *args))
            .collect();
        let history = &log[..history.len()];
        let ledger = head_of(&log, &ledger);
        let mut recorded: Vec<HeadAt> = others.iter().map(|other| head_of(&log, other)).collect();
        if names {
            recorded.insert(at.min(recorded.len()), ledger);
        }
        let size = usize::try_from(ledger.size).unwrap();
        let expected = if recorded.contains(&ledger) {
            Judged::Stands
        } else if size <= history.len() {
            let given = head_over(history, size);
            if given == ledger {
                Judged::Stands
            } else {
                Judged::Refused { root: given.root }
            }
        } else {
            Judged::Behind { restored: head_over(history, history.len()) }
        };
        prop_assert_eq!(judged(history, ledger, &recorded), expected);
    }
}
