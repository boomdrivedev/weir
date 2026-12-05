//! `record`, held to delivery-calls' "record returns the delivery to add",
//! "record holds a key once", "record refuses a delivery out of its
//! shape", "The log's last sequence number is the highest its records
//! hold" and "Every call reads an earlier log numbered in its order"
//! (a-delivery-is-recorded-once-per-key-and-never-changes,
//! a-second-record-under-a-held-key-returns-the-delivery-that-stands,
//! a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records,
//! a-trim-keeps-each-readers-position-and-the-logs-last-sequence-number,
//! an-earlier-logs-positions-end-each-readers-unbroken-run,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).

use crate::{
    record, Confirmation, Delivery, EarlierDelivery, Key, Message, Reader, Record, Recorded,
    Sequence, Span, Time,
};

const KEY: &str = "place/7f3a/end/2";
const AT: &str = "2026-11-08T10:02:00-05:00";
const WEEK: u64 = 604800;

fn added(recorded: Recorded) -> Vec<Record> {
    match recorded {
        Recorded::Add(records) => records,
        held => panic!("{held:?}"),
    }
}

fn the_delivery(records: &[Record]) -> &Delivery {
    match records {
        [Record::Delivery(delivery)] => delivery,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_delivery_recorded_for_two_readers() {
    let records = added(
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
    let delivery = the_delivery(&records);
    assert_eq!(records[0].format(), "weir-delivery/2");
    assert_eq!(delivery.key().as_str(), KEY);
    assert_eq!(delivery.sequence().get(), 1);
    let readers: Vec<&str> = delivery.readers().iter().map(Reader::as_str).collect();
    assert_eq!(readers, ["planner", "reviewer"]);
    assert_eq!(delivery.recorded_at().as_str(), AT);
    assert_eq!(delivery.expires_at().as_str(), "2026-11-15T10:02:00-05:00");
}

#[test]
fn one_key_recorded_twice() {
    let first = added(record(&[], KEY, "the first message", &["planner"], AT, WEEK).unwrap());
    let again = record(
        &first,
        KEY,
        "another message",
        &["reviewer"],
        "2026-11-09T08:00:00-05:00",
        60,
    )
    .unwrap();
    let Recorded::Held(held) = again else {
        panic!("{again:?}");
    };
    assert_eq!(&held, the_delivery(&first));
    assert_eq!(held.message().as_str(), "the first message");
    let other = record(&first, "place/7f3a/end/3", "m", &["planner"], AT, WEEK).unwrap();
    assert!(
        matches!(other, Recorded::Add(_)),
        "another key is no held key"
    );
}

#[test]
fn a_held_key_recorded_again_out_of_shape() {
    let first = added(record(&[], KEY, "the first message", &["planner"], AT, WEEK).unwrap());
    for (message, readers, at, span) in [
        ("", &["planner"][..], AT, WEEK),
        ("m", &[][..], AT, WEEK),
        ("m", &["planner", "planner"][..], AT, WEEK),
        ("m", &["planner"][..], "2026-11-08", WEEK),
        ("m", &["planner"][..], AT, 0),
    ] {
        let again = record(&first, KEY, message, readers, at, span);
        let Ok(Recorded::Held(held)) = again else {
            panic!("{again:?}");
        };
        assert_eq!(&held, the_delivery(&first));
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

/// The delivery `record` gives under `key`, for `planner`, over `records`.
fn recorded_over(records: &[Record], key: &str) -> Delivery {
    the_delivery(&added(
        record(records, key, "m", &["planner"], AT, WEEK).unwrap(),
    ))
    .clone()
}

fn delivery(key: &str, sequence: u64) -> Record {
    Delivery::new(
        Key::parse(key).unwrap(),
        Sequence::new(sequence).unwrap(),
        Message::parse("m").unwrap(),
        vec![Reader::parse("planner").unwrap()],
        Time::parse(AT, "at").unwrap(),
        Span::seconds(WEEK).unwrap(),
    )
    .unwrap()
    .into()
}

fn earlier(key: &str) -> Record {
    EarlierDelivery::read(
        Key::parse(key).unwrap(),
        vec![Reader::parse("planner").unwrap()],
        Message::parse("m").unwrap(),
        Time::parse(AT, "recorded_at").unwrap(),
        Time::parse("2026-11-15T10:02:00-05:00", "expires_at").unwrap(),
        "readers",
    )
    .unwrap()
    .into()
}

#[test]
fn deliveries_numbered_in_order() {
    let mut records = Vec::new();
    for key in ["place/7f3a/end/1", "place/7f3a/end/2"] {
        let delivery = recorded_over(&records, key);
        records.push(delivery.into());
    }
    let numbers: Vec<u64> = records
        .iter()
        .map(|record| match record {
            Record::Delivery(delivery) => delivery.sequence().get(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(numbers, [1, 2]);
    assert_eq!(
        recorded_over(&records, "place/7f3a/end/3").sequence().get(),
        3
    );
}

#[test]
fn a_sequence_number_after_a_trim() {
    let records = [
        delivery("place/7f3a/end/3", 3),
        Confirmation {
            key: Key::parse("place/7f3a/end/5").unwrap(),
            sequence: Sequence::new(5).unwrap(),
            reader: Reader::parse("planner").unwrap(),
            at: Time::parse("2026-11-08T10:40:12-05:00", "at").unwrap(),
        }
        .into(),
    ];
    assert_eq!(
        recorded_over(&records, "place/7f3a/end/6").sequence().get(),
        6,
        "the deliveries numbered 4 and 5, trimmed, are never numbered again"
    );
}

#[test]
fn a_delivery_recorded_after_an_earlier_log() {
    let records = [earlier("a"), earlier("b"), delivery("c", 3)];
    assert_eq!(recorded_over(&records, "d").sequence().get(), 4);
    let Recorded::Held(held) = record(&records, "b", "m", &["planner"], AT, WEEK).unwrap() else {
        panic!("the key is held");
    };
    assert_eq!(
        (held.key().as_str(), held.sequence().get()),
        ("b", 2),
        "an earlier delivery held, numbered by its place"
    );
    let twice = [delivery("a", 2), delivery("b", 2)];
    let refused = record(&twice, "c", "m", &["planner"], AT, WEEK).unwrap_err();
    assert_eq!(refused.field, "sequence", "{refused}");
}
