//! `confirm`, held to delivery-calls' "confirm returns the confirmation to
//! add", "A position moves forward only" and "confirm refuses a key or a
//! reader the records do not hold"
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
//! a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown,
//! an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).

use crate::{confirm, pending, record, Confirmed, Record, Recorded};

const KEY: &str = "place/7f3a/end/2";
const AT: &str = "2026-11-08T10:02:00-05:00";
const CONFIRMED_AT: &str = "2026-11-08T10:40:12-05:00";

/// `records` with a delivery for `readers` under `key` added, recorded at
/// `AT` and expiring a day on.
fn with(mut records: Vec<Record>, key: &str, readers: &[&str]) -> Vec<Record> {
    match record(&records, key, "construct ended.", readers, AT, 86400).unwrap() {
        Recorded::Add(add) => records.extend(add),
        held => panic!("{held:?}"),
    }
    records
}

/// A delivery for `readers` under `KEY`, numbered 1.
fn recorded(readers: &[&str]) -> Vec<Record> {
    with(Vec::new(), KEY, readers)
}

fn added(confirmed: Confirmed) -> Vec<Record> {
    match confirmed {
        Confirmed::Add(records) => records,
        passed => panic!("{passed:?}"),
    }
}

#[test]
fn a_reader_confirms_by_its_key() {
    let records = with(
        recorded(&["reviewer"]),
        "place/7f3a/end/3",
        &["planner", "reviewer"],
    );
    let add = added(confirm(&records, "place/7f3a/end/3", "planner", CONFIRMED_AT).unwrap());
    let [Record::Confirmation(confirmation), Record::Known(known)] = add.as_slice() else {
        panic!("{add:?}");
    };
    assert_eq!(add[0].format(), "weir-confirmation/2");
    assert_eq!(
        (
            confirmation.key.as_str(),
            confirmation.sequence.get(),
            confirmation.reader.as_str(),
            confirmation.at.as_str()
        ),
        ("place/7f3a/end/3", 2, "planner", CONFIRMED_AT)
    );
    assert_eq!(
        (known.reader.as_str(), known.known_at.as_str()),
        ("planner", CONFIRMED_AT)
    );
    let mut known_before = records.clone();
    known_before.push(add[1].clone());
    let again = added(confirm(&known_before, KEY, "reviewer", CONFIRMED_AT).unwrap());
    assert_eq!(again.len(), 2, "`reviewer` is not yet known");
    let add = added(confirm(&known_before, "place/7f3a/end/3", "planner", CONFIRMED_AT).unwrap());
    assert!(
        matches!(add.as_slice(), [Record::Confirmation(_)]),
        "a name known adds no weir-known/1: {add:?}"
    );
}

#[test]
fn a_confirmation_at_or_before_the_position() {
    let mut records = with(recorded(&["planner"]), "place/7f3a/end/3", &["planner"]);
    let moved_at = "2026-11-08T11:00:00-05:00";
    records.extend(added(
        confirm(&records, "place/7f3a/end/3", "planner", moved_at).unwrap(),
    ));
    for key in [KEY, "place/7f3a/end/3"] {
        let Confirmed::AlreadyConfirmed(position) =
            confirm(&records, key, "planner", "2026-11-09T08:00:00-05:00").unwrap()
        else {
            panic!("the position lies at or past `{key}`");
        };
        assert_eq!(
            (
                position.sequence.get(),
                position.key.as_str(),
                position.at.as_str()
            ),
            (2, "place/7f3a/end/3", moved_at),
            "where the position is, by `{key}`"
        );
    }
}

#[test]
fn a_confirmation_of_a_key_no_delivery_is_under() {
    let records = recorded(&["planner"]);
    let refused = confirm(&records, "place/0000/end/1", "planner", CONFIRMED_AT).unwrap_err();
    assert_eq!(refused.field, "key");
    assert!(refused.reason.contains("place/0000/end/1"), "{refused}");
}

#[test]
fn a_confirmation_by_a_reader_not_named() {
    let records = recorded(&["planner"]);
    let refused = confirm(&records, KEY, "stranger", CONFIRMED_AT).unwrap_err();
    assert_eq!(refused.field, "reader");
    assert!(refused.reason.contains("stranger"), "{refused}");
    let out_of_shape = confirm(&records, KEY, "planner", "2026-11-08T10:40:12").unwrap_err();
    assert_eq!(out_of_shape.field, "at");
}

#[test]
fn an_expired_delivery_confirmed() {
    let mut records = recorded(&["planner"]);
    let late = "2026-11-12T09:00:00-05:00";
    assert!(pending(&records, late).unwrap().readers[0].deliveries[0].expired);
    records.extend(added(confirm(&records, KEY, "planner", late).unwrap()));
    let pending = pending(&records, late).unwrap();
    assert!(pending.readers.is_empty(), "{pending:?}");
    assert_eq!(pending.complete.len(), 1);
}
