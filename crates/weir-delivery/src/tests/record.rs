//! `record` returns the delivery's event to commit, holding no number, holds
//! a key once and refuses a delivery out of its shape. Its delivery is
//! counted at the number its store gives it
//! (a-delivery-is-recorded-once-per-key-and-never-changes,
//! a-second-record-under-a-held-key-returns-the-delivery-that-stands,
//! a-deliverys-records-name-four-formats,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).

use super::at as numbered_at;
use crate::{pending, record, Delivery, Event, Key, Message, Reader, Recorded, Span, Time};

const KEY: &str = "place/7f3a/end/2";
const AT: &str = "2026-11-08T10:02:00-05:00";
const WEEK: u64 = 604800;

fn added(recorded: Recorded) -> Delivery {
    match recorded {
        Recorded::Add(delivery) => delivery,
        held => panic!("{held:?}"),
    }
}

fn delivery(key: &str, message: &str) -> Delivery {
    Delivery::new(
        Key::parse(key).unwrap(),
        Message::parse(message).unwrap(),
        vec![Reader::parse("planner").unwrap()],
        Time::parse(AT, "at").unwrap(),
        Span::seconds(WEEK).unwrap(),
    )
    .unwrap()
}

#[test]
fn a_delivery_recorded_for_two_readers() {
    let delivery = added(
        record(
            &[],
            KEY,
            "construct ended: the change is written.",
            &["planner", "reviewer"],
            AT,
            WEEK,
        )
        .unwrap(),
    );
    assert_eq!(Event::from(delivery.clone()).format(), "weir-delivery/3");
    assert_eq!(delivery.key().as_str(), KEY);
    let readers: Vec<&str> = delivery.readers().iter().map(Reader::as_str).collect();
    assert_eq!(readers, ["planner", "reviewer"]);
    assert_eq!(delivery.recorded_at().as_str(), AT);
    assert_eq!(delivery.expires_at().as_str(), "2026-11-15T10:02:00-05:00");
}

#[test]
fn one_key_recorded_twice() {
    let first = delivery(KEY, "the first message");
    let events = [numbered_at(3, first.clone())];
    let again = record(
        &events,
        KEY,
        "another message",
        &["reviewer"],
        "2026-11-09T08:00:00-05:00",
        60,
    )
    .unwrap();
    let Recorded::Held { number, delivery } = again else {
        panic!("{again:?}");
    };
    assert_eq!(number.get(), 3);
    assert_eq!(delivery, first);
    assert_eq!(delivery.message().as_str(), "the first message");
    let other = record(&events, "place/7f3a/end/3", "m", &["planner"], AT, WEEK).unwrap();
    assert!(
        matches!(other, Recorded::Add(_)),
        "another key is no held key"
    );
}

#[test]
fn a_held_key_recorded_again_out_of_shape() {
    let first = delivery(KEY, "the first message");
    let events = [numbered_at(1, first.clone())];
    for (message, readers, at, span) in [
        ("", &["planner"][..], AT, WEEK),
        ("m", &[][..], AT, WEEK),
        ("m", &["planner", "planner"][..], AT, WEEK),
        ("m", &["planner"][..], "2026-11-08", WEEK),
        ("m", &["planner"][..], AT, 0),
    ] {
        let again = record(&events, KEY, message, readers, at, span);
        let Ok(Recorded::Held { delivery, .. }) = again else {
            panic!("{again:?}");
        };
        assert_eq!(delivery, first);
    }
}

#[test]
fn a_delivery_with_no_reader() {
    let refused = record(&[], KEY, "m", &[], AT, WEEK).unwrap_err();
    assert_eq!(refused.field, "readers");
    assert!(refused.reason.contains("names no reader"), "{refused}");
}

#[test]
fn a_reader_named_twice() {
    let refused = record(&[], KEY, "m", &["planner", "planner"], AT, WEEK).unwrap_err();
    assert_eq!(refused.field, "readers");
    assert!(refused.reason.contains("planner"), "{refused}");
    assert!(refused.reason.contains("twice"), "{refused}");
}

#[test]
fn a_span_of_no_seconds() {
    let refused = record(&[], KEY, "m", &["planner"], AT, 0).unwrap_err();
    assert_eq!(refused.field, "span");
    assert!(refused.reason.contains("is 0 seconds"), "{refused}");
}

#[test]
fn a_call_refused_at_its_first_field() {
    for (key, message, readers, at, span, field) in [
        ("", "", &[][..], "", 0, "key"),
        (KEY, "", &[][..], "", 0, "message"),
        (KEY, "m", &["planner "][..], "", 0, "readers"),
        (KEY, "m", &[][..], "", 0, "readers"),
        (KEY, "m", &["planner"][..], "2026-11-08", 0, "at"),
        (KEY, "m", &["planner"][..], AT, 0, "span"),
    ] {
        let refused = record(&[], key, message, readers, at, span).unwrap_err();
        assert_eq!(refused.field, field, "{refused}");
    }
}

#[test]
fn deliveries_numbered_in_order() {
    let mut events = vec![
        numbered_at(4, delivery("place/7f3a/end/1", "m")),
        numbered_at(9, delivery("place/7f3a/end/2", "m")),
    ];
    let new = added(record(&events, "place/7f3a/end/3", "m", &["planner"], AT, WEEK).unwrap());
    events.push(numbered_at(12, new));
    let pending = pending(&events, AT).unwrap();
    let numbered: Vec<(&str, u64)> = pending.readers[0]
        .deliveries
        .iter()
        .map(|pending| (pending.delivery.key().as_str(), pending.number.get()))
        .collect();
    assert_eq!(
        numbered,
        [
            ("place/7f3a/end/1", 4),
            ("place/7f3a/end/2", 9),
            ("place/7f3a/end/3", 12)
        ],
        "the new delivery at the number its store gave it, after the other two"
    );
}
