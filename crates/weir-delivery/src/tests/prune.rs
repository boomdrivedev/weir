//! `prune` names the done deliveries a deliverer's tables drop, by key and
//! number, drops no event, and refuses a delivery that is not done
//! (a-prune-keeps-each-readers-position-and-the-logs-last-number,
//! a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).

use super::commit;
use crate::{confirm, deliver, pending, prune, record, Confirmed, Delivered, Numbered, Recorded};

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

/// Each delivery `prune` names, by its key and number.
fn named(events: &[Numbered], keys: &[&str]) -> Vec<(String, u64)> {
    prune(events, keys)
        .unwrap()
        .into_iter()
        .map(|pruned| (pruned.key.to_string(), pruned.number.get()))
        .collect()
}

#[test]
fn a_prune_of_a_done_delivery() {
    let mut events = Vec::new();
    for key in ["d1", "d2", "d3", "d4", "d5"] {
        recorded(&mut events, key, &["planner"]);
    }
    confirmed(&mut events, "d4", "planner", "2026-11-08T10:40:12-05:00");
    match deliver(
        &events,
        "d5",
        "planner",
        "notice",
        "2026-11-08T10:41:00-05:00",
        false,
    )
    .unwrap()
    {
        Delivered::Add(add) => commit(&mut events, add),
        passed => panic!("{passed:?}"),
    }
    confirmed(&mut events, "d5", "planner", "2026-11-08T11:00:00-05:00");
    let kept = events.clone();
    assert_eq!(named(&events, &["d5"]), [("d5".to_string(), 5)]);
    assert_eq!(events, kept, "it drops no event");
    let pending = pending(&events, "2026-11-08T12:00:00-05:00").unwrap();
    let [position] = pending.positions.as_slice() else {
        panic!("{pending:?}");
    };
    assert_eq!(
        (position.reader.as_str(), position.number.get()),
        ("planner", 5)
    );
    assert_eq!(
        named(&events, &["d5", "d4", "d5"]),
        [("d4".to_string(), 4), ("d5".to_string(), 5)],
        "in number order, each once"
    );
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
