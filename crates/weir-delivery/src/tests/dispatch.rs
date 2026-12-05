//! `dispatch`, held to delivery-calls' "dispatch returns its record, which
//! confirms nothing by itself", "A reader confirms on receipt in the call
//! that dispatches it" and "dispatch adds nothing at or before a position,
//! and refuses a reader not named"
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).

use crate::{confirm, dispatch, pending, record, Confirmed, Dispatched, Record, Recorded};

const KEY: &str = "place/7f3a/end/2";
const AT: &str = "2026-11-08T10:02:00-05:00";
const DISPATCHED_AT: &str = "2026-11-08T10:02:05-05:00";

/// A delivery for `readers` under `KEY`, numbered 1.
fn recorded(readers: &[&str]) -> Vec<Record> {
    match record(&[], KEY, "construct ended.", readers, AT, 604800).unwrap() {
        Recorded::Add(records) => records,
        held => panic!("{held:?}"),
    }
}

fn added(dispatched: Dispatched) -> Vec<Record> {
    match dispatched {
        Dispatched::Add(records) => records,
        passed => panic!("{passed:?}"),
    }
}

#[test]
fn a_dispatch_by_a_notice() {
    let mut records = recorded(&["planner"]);
    let add = added(dispatch(&records, KEY, "planner", "notice", DISPATCHED_AT, false).unwrap());
    let [Record::Dispatch(dispatch)] = add.as_slice() else {
        panic!("{add:?}");
    };
    assert_eq!(
        (
            dispatch.key.as_str(),
            dispatch.reader.as_str(),
            dispatch.by.as_str(),
            dispatch.at.as_str()
        ),
        (KEY, "planner", "notice", DISPATCHED_AT)
    );
    records.extend(add.clone());
    let pending = pending(&records, "2026-11-08T11:00:00-05:00").unwrap();
    let [planner] = pending.readers.as_slice() else {
        panic!("{pending:?}");
    };
    assert_eq!(planner.reader.as_str(), "planner");
    assert_eq!(
        planner.deliveries[0].dispatches,
        std::slice::from_ref(dispatch),
        "still pending, with that dispatch"
    );
    assert!(pending.complete.is_empty());
    assert!(
        pending.positions.is_empty(),
        "the dispatch moves no position"
    );
}

#[test]
fn a_reader_that_confirms_on_receipt() {
    let records = recorded(&["planner", "reviewer"]);
    let add = added(
        dispatch(
            &records,
            KEY,
            "reviewer",
            "session-start",
            DISPATCHED_AT,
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
    assert_eq!(confirmation.sequence.get(), 1);
    let Confirmed::Add(confirmed) = confirm(&records, KEY, "reviewer", DISPATCHED_AT).unwrap()
    else {
        panic!("a confirmation to add");
    };
    assert_eq!(
        add[1..],
        confirmed[..],
        "what confirm gives, after the dispatch"
    );
}

#[test]
fn a_dispatch_at_or_before_the_position() {
    let mut records = recorded(&["planner"]);
    let confirmed_at = "2026-11-08T10:40:12-05:00";
    let Confirmed::Add(add) = confirm(&records, KEY, "planner", confirmed_at).unwrap() else {
        panic!("a confirmation to add");
    };
    records.extend(add);
    for confirms in [false, true] {
        let dispatched = dispatch(
            &records,
            KEY,
            "planner",
            "wait",
            "2026-11-09T08:00:00-05:00",
            confirms,
        )
        .unwrap();
        let Dispatched::AlreadyConfirmed(position) = dispatched else {
            panic!("{dispatched:?}");
        };
        assert_eq!(
            (
                position.sequence.get(),
                position.key.as_str(),
                position.at.as_str()
            ),
            (1, KEY, confirmed_at),
            "where the position is"
        );
    }
}

#[test]
fn a_dispatch_to_a_reader_the_delivery_does_not_name() {
    let records = recorded(&["planner"]);
    let refused = dispatch(&records, KEY, "stranger", "notice", DISPATCHED_AT, false).unwrap_err();
    assert_eq!(refused.field, "reader");
    assert!(refused.reason.contains("stranger"), "{refused}");
    let no_key = dispatch(
        &records,
        "place/0000/end/1",
        "planner",
        "notice",
        DISPATCHED_AT,
        false,
    )
    .unwrap_err();
    assert_eq!(no_key.field, "key");
    let no_way = dispatch(&records, KEY, "planner", " notice", DISPATCHED_AT, false).unwrap_err();
    assert_eq!(no_way.field, "by");
}
