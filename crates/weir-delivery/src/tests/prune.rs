//! `prune` names the done deliveries a deliverer's tables drop, and refuses
//! a delivery that is not done
//! (a-prune-keeps-each-readers-position-and-the-logs-last-number,
//! a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).

use super::commit;
use crate::{confirm, prune, record, Confirmed, Numbered, Recorded};

const AT: &str = "2026-11-08T10:02:00-05:00";

/// `events` with a delivery for `readers` under `key` committed.
fn recorded(events: &mut Vec<Numbered>, key: &str, readers: &[&str]) {
    match record(events, key, "m", readers, AT, 604800).unwrap() {
        Recorded::Add(delivery) => commit(events, [delivery.into()]),
        held => panic!("{held:?}"),
    }
}

/// `events` with `reader`'s confirmation of `key` committed.
fn confirmed(events: &mut Vec<Numbered>, key: &str, reader: &str, at: &str) {
    match confirm(events, key, reader, at).unwrap() {
        Confirmed::Add(add) => commit(events, add),
        passed => panic!("{passed:?}"),
    }
}

#[test]
fn a_prune_of_a_delivery_a_reader_has_not_confirmed() {
    let mut events = Vec::new();
    recorded(&mut events, "place/7f3a/end/1", &["planner", "reviewer"]);
    recorded(&mut events, "place/7f3a/end/2", &["planner", "reviewer"]);
    confirmed(
        &mut events,
        "place/7f3a/end/1",
        "reviewer",
        "2026-11-08T10:40:12-05:00",
    );
    confirmed(
        &mut events,
        "place/7f3a/end/2",
        "planner",
        "2026-11-08T10:41:00-05:00",
    );
    let refused = prune(&events, &["place/7f3a/end/2"]).unwrap_err();
    assert_eq!(refused.field, "keys", "{refused}");
    assert!(refused.reason.contains("place/7f3a/end/2"), "{refused}");
    assert!(refused.reason.contains("`reviewer`"), "{refused}");
    for (key, says) in [
        ("place/0000/end/1", "place/0000/end/1"),
        ("place/7f3a/end/1 ", "place/7f3a/end/1 "),
    ] {
        let refused = prune(&events, &[key]).unwrap_err();
        assert_eq!(refused.field, "keys", "{refused}");
        assert!(refused.reason.contains(says), "{refused}");
    }
    assert!(prune(&events, &["place/7f3a/end/1"]).is_ok(), "done");
}
