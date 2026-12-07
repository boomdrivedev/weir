//! `deliver` returns a handover record, which confirms nothing by itself. A
//! reader that confirms on receipt does so in the call that delivers to it.
//! `deliver` adds nothing for a delivery at or before the reader's position,
//! and refuses a reader the delivery does not name
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).

use crate::{confirm, deliver, pending, record, Confirmed, Delivered, Record, Recorded};

const KEY: &str = "place/7f3a/end/2";
const AT: &str = "2026-11-08T10:02:00-05:00";
const DELIVERED_AT: &str = "2026-11-08T10:02:05-05:00";

/// A delivery for `readers` under `KEY`, numbered 1.
fn recorded(readers: &[&str]) -> Vec<Record> {
    match record(&[], KEY, "construct ended.", readers, AT, 604800).unwrap() {
        Recorded::Add(records) => records,
        held => panic!("{held:?}"),
    }
}

fn added(delivered: Delivered) -> Vec<Record> {
    match delivered {
        Delivered::Add(records) => records,
        passed => panic!("{passed:?}"),
    }
}

#[test]
fn a_delivery_by_a_notice() {
    let mut records = recorded(&["planner"]);
    let add = added(deliver(&records, KEY, "planner", "notice", DELIVERED_AT, false).unwrap());
    let [Record::Handover(handover)] = add.as_slice() else {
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
    records.extend(add.clone());
    let pending = pending(&records, "2026-11-08T11:00:00-05:00").unwrap();
    let [planner] = pending.readers.as_slice() else {
        panic!("{pending:?}");
    };
    assert_eq!(planner.reader.as_str(), "planner");
    assert_eq!(
        planner.deliveries[0].handovers,
        std::slice::from_ref(handover),
        "still pending, with that handover record"
    );
    assert!(pending.done.is_empty());
    assert!(
        pending.positions.is_empty(),
        "the handover record moves no position"
    );
}

#[test]
fn a_reader_that_confirms_on_receipt() {
    let records = recorded(&["planner", "reviewer"]);
    let add = added(
        deliver(
            &records,
            KEY,
            "reviewer",
            "session-start",
            DELIVERED_AT,
            true,
        )
        .unwrap(),
    );
    let formats: Vec<&str> = add.iter().map(Record::format).collect();
    assert_eq!(
        formats,
        ["weir-handover/1", "weir-confirmation/2", "weir-known/1"]
    );
    let Record::Confirmation(confirmation) = &add[1] else {
        panic!("{add:?}");
    };
    assert_eq!(confirmation.number.get(), 1);
    let Confirmed::Add(confirmed) = confirm(&records, KEY, "reviewer", DELIVERED_AT).unwrap()
    else {
        panic!("a confirmation to add");
    };
    assert_eq!(
        add[1..],
        confirmed[..],
        "what confirm gives, after the handover record"
    );
}

#[test]
fn a_delivery_at_or_before_the_position() {
    let mut records = recorded(&["planner"]);
    let confirmed_at = "2026-11-08T10:40:12-05:00";
    let Confirmed::Add(add) = confirm(&records, KEY, "planner", confirmed_at).unwrap() else {
        panic!("a confirmation to add");
    };
    records.extend(add);
    for confirms in [false, true] {
        let delivered = deliver(
            &records,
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
    let records = recorded(&["planner"]);
    let refused = deliver(&records, KEY, "stranger", "notice", DELIVERED_AT, false).unwrap_err();
    assert_eq!(refused.field, "reader");
    assert!(refused.reason.contains("stranger"), "{refused}");
    let no_key = deliver(
        &records,
        "place/0000/end/1",
        "planner",
        "notice",
        DELIVERED_AT,
        false,
    )
    .unwrap_err();
    assert_eq!(no_key.field, "key");
    let no_way = deliver(&records, KEY, "planner", " notice", DELIVERED_AT, false).unwrap_err();
    assert_eq!(no_way.field, "by");
}
