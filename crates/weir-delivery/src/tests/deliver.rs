//! `deliver` returns a handover, which confirms nothing by itself. A
//! reader that confirms on receipt does so in the call that delivers to it.
//! `deliver` adds nothing for a delivery at or before the reader's position,
//! and refuses a reader the delivery does not name
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).

use super::{commit, numbered};
use crate::{confirm, deliver, pending, record, Confirmed, Delivered, Event, Numbered, Recorded};

const KEY: &str = "place/7f3a/end/2";
const AT: &str = "2026-11-08T10:02:00-05:00";
const DELIVERED_AT: &str = "2026-11-08T10:02:05-05:00";

/// A delivery for `readers` under `KEY`, numbered 1.
fn recorded(readers: &[&str]) -> Vec<Numbered> {
    match record(&[], KEY, "construct ended.", readers, AT, 604800).unwrap() {
        Recorded::Add(delivery) => numbered([delivery.into()]),
        held => panic!("{held:?}"),
    }
}

fn added(delivered: Delivered) -> Vec<Event> {
    match delivered {
        Delivered::Add(events) => events,
        passed => panic!("{passed:?}"),
    }
}

#[test]
fn a_delivery_by_a_notice() {
    let mut events = recorded(&["planner"]);
    let add = added(deliver(&events, KEY, "planner", "notice", DELIVERED_AT, false).unwrap());
    let [Event::Handover(handover)] = add.as_slice() else {
        panic!("{add:?}");
    };
    assert_eq!(
        (
            handover.key.as_str(),
            handover.reader.as_str(),
            handover.by.as_str(),
            handover.at.as_str()
        ),
        (KEY, "planner", "notice", DELIVERED_AT)
    );
    commit(&mut events, add.clone());
    let pending = pending(&events, "2026-11-08T11:00:00-05:00").unwrap();
    let [planner] = pending.readers.as_slice() else {
        panic!("{pending:?}");
    };
    assert_eq!(planner.reader.as_str(), "planner");
    assert_eq!(
        planner.deliveries[0].handovers,
        std::slice::from_ref(handover),
        "still pending, with that handover"
    );
    assert!(pending.done.is_empty());
    assert!(
        pending.positions.is_empty(),
        "the handover moves no position"
    );
}

#[test]
fn a_reader_that_confirms_on_receipt() {
    let events = recorded(&["planner", "reviewer"]);
    let add = added(
        deliver(
            &events,
            KEY,
            "reviewer",
            "session-start",
            DELIVERED_AT,
            true,
        )
        .unwrap(),
    );
    let formats: Vec<&str> = add.iter().map(Event::format).collect();
    assert_eq!(
        formats,
        ["weir-handover/1", "weir-confirmation/3", "weir-known/1"]
    );
    let Event::Confirmation(confirmation) = &add[1] else {
        panic!("{add:?}");
    };
    assert_eq!(confirmation.key.as_str(), KEY, "the delivery's key");
    let Confirmed::Add(confirmed) = confirm(&events, KEY, "reviewer", DELIVERED_AT).unwrap() else {
        panic!("a confirmation to add");
    };
    assert_eq!(
        add[1..],
        confirmed[..],
        "what confirm gives, after the handover"
    );
}

#[test]
fn a_delivery_at_or_before_the_position() {
    let mut events = recorded(&["planner"]);
    let confirmed_at = "2026-11-08T10:40:12-05:00";
    let Confirmed::Add(add) = confirm(&events, KEY, "planner", confirmed_at).unwrap() else {
        panic!("a confirmation to add");
    };
    commit(&mut events, add);
    for confirms in [false, true] {
        let delivered = deliver(
            &events,
            KEY,
            "planner",
            "wait",
            "2026-11-09T08:00:00-05:00",
            confirms,
        )
        .unwrap();
        let Delivered::AlreadyConfirmed(position) = delivered else {
            panic!("{delivered:?}");
        };
        assert_eq!(
            (
                position.number.get(),
                position.key.as_str(),
                position.at.as_str()
            ),
            (1, KEY, confirmed_at),
            "where the position is"
        );
    }
}

#[test]
fn a_delivery_to_a_reader_it_does_not_name() {
    let events = recorded(&["planner"]);
    let refused = deliver(&events, KEY, "stranger", "notice", DELIVERED_AT, false).unwrap_err();
    assert_eq!(refused.field, "reader");
    assert!(refused.reason.contains("stranger"), "{refused}");
    let no_key = deliver(
        &events,
        "place/0000/end/1",
        "planner",
        "notice",
        DELIVERED_AT,
        false,
    )
    .unwrap_err();
    assert_eq!(no_key.field, "key");
    let no_way = deliver(&events, KEY, "planner", " notice", DELIVERED_AT, false).unwrap_err();
    assert_eq!(no_way.field, "by");
}
