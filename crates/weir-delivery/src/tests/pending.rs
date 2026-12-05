//! `pending`, held to delivery-calls' "The calls are functions over the
//! records their caller passes", "pending gives every delivery a reader has
//! not confirmed", "pending marks a delivery expired at its expiry", "pending
//! says whether a reader's name is known", "pending lists the deliveries
//! complete", "pending reads each record once", "The log's last sequence
//! number is the highest its records hold", "pending gives each reader's
//! position and the log's last sequence number", "Every call reads an
//! earlier log numbered in its order" and "A reader's position in an
//! earlier log is the end of its unbroken run"
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
//! a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records,
//! an-earlier-logs-positions-end-each-readers-unbroken-run,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown,
//! an-answer-of-what-is-pending-says-whether-the-readers-name-is-known,
//! the-delivery-calls-are-functions-over-records-and-times).

use crate::{
    pending, Confirmation, Delivery, Dispatch, EarlierConfirmation, EarlierDelivery, Key, Known,
    Message, Pending, Reader, Record, Sequence, Span, Time, Way,
};

const AT: &str = "2026-11-08T10:02:00-05:00";
const LATER: &str = "2026-11-08T12:00:00-05:00";

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn reader(name: &str) -> Reader {
    Reader::parse(name).unwrap()
}

fn at(text: &str) -> Time {
    Time::parse(text, "at").unwrap()
}

fn delivery(under: &str, sequence: u64, readers: &[&str], span: u64) -> Record {
    Delivery::new(
        key(under),
        Sequence::new(sequence).unwrap(),
        Message::parse("construct ended: the change is written.").unwrap(),
        readers.iter().map(|name| reader(name)).collect(),
        at(AT),
        Span::seconds(span).unwrap(),
    )
    .unwrap()
    .into()
}

fn earlier(under: &str, readers: &[&str]) -> Record {
    EarlierDelivery::read(
        key(under),
        readers.iter().map(|name| reader(name)).collect(),
        Message::parse("construct ended: the change is written.").unwrap(),
        at(AT),
        at("2026-11-15T10:02:00-05:00"),
        "readers",
    )
    .unwrap()
    .into()
}

fn dispatch(under: &str, to: &str, by: &str, when: &str) -> Record {
    Dispatch {
        key: key(under),
        reader: reader(to),
        by: Way::parse(by).unwrap(),
        at: at(when),
    }
    .into()
}

fn confirmation(under: &str, sequence: u64, by: &str, when: &str) -> Record {
    Confirmation {
        key: key(under),
        sequence: Sequence::new(sequence).unwrap(),
        reader: reader(by),
        at: at(when),
    }
    .into()
}

fn earlier_confirmation(under: &str, by: &str, when: &str) -> Record {
    EarlierConfirmation {
        key: key(under),
        reader: reader(by),
        at: at(when),
    }
    .into()
}

fn known(name: &str, when: &str) -> Record {
    Known {
        reader: reader(name),
        known_at: at(when),
    }
    .into()
}

/// Each reader with the keys pending for it, as `pending` gives them.
fn keys(pending: &Pending) -> Vec<(&str, Vec<&str>)> {
    pending
        .readers
        .iter()
        .map(|pending| {
            (
                pending.reader.as_str(),
                pending
                    .deliveries
                    .iter()
                    .map(|pending| pending.delivery.key().as_str())
                    .collect(),
            )
        })
        .collect()
}

/// Each reader's position, by its reader, sequence number and key.
fn positions(pending: &Pending) -> Vec<(&str, u64, &str)> {
    pending
        .positions
        .iter()
        .map(|position| {
            (
                position.reader.as_str(),
                position.sequence.get(),
                position.key.as_str(),
            )
        })
        .collect()
}

#[test]
fn an_expired_delivery_for_a_misspelt_reader() {
    let records = [delivery("place/7f3a/end/2", 1, &["planer"], 86400)];
    let pending = pending(&records, "2026-11-12T09:00:00-05:00").unwrap();
    let [planer] = pending.readers.as_slice() else {
        panic!("{pending:?}");
    };
    assert_eq!(planer.reader.as_str(), "planer");
    assert!(!planer.known, "no reader has confirmed under `planer`");
    let [delivery] = planer.deliveries.as_slice() else {
        panic!("{planer:?}");
    };
    assert!(delivery.expired);
    assert!(pending.complete.is_empty());
    let before = crate::pending(&records, "2026-11-09T10:01:59-05:00").unwrap();
    assert!(!before.readers[0].deliveries[0].expired);
    let at_expiry = crate::pending(&records, "2026-11-09T15:02:00Z").unwrap();
    assert!(at_expiry.readers[0].deliveries[0].expired, "at its expiry");
}

#[test]
fn a_name_stays_known_after_its_deliveries_are_trimmed() {
    let records = [
        known("planner", "2026-11-01T09:00:00-05:00"),
        confirmation(
            "place/7f3a/end/1",
            1,
            "planner",
            "2026-11-01T09:00:00-05:00",
        ),
        delivery("place/7f3a/end/2", 2, &["planner"], 604800),
    ];
    let pending = pending(&records, "2026-11-08T11:00:00-05:00").unwrap();
    assert_eq!(keys(&pending), [("planner", vec!["place/7f3a/end/2"])]);
    assert!(pending.readers[0].known);
}

#[test]
fn a_delivery_complete_when_every_reader_confirms() {
    let records = [
        delivery("place/7f3a/end/2", 1, &["planner", "reviewer"], 604800),
        dispatch(
            "place/7f3a/end/2",
            "planner",
            "notice",
            "2026-11-08T10:02:05-05:00",
        ),
        confirmation(
            "place/7f3a/end/2",
            1,
            "planner",
            "2026-11-08T10:40:12-05:00",
        ),
        known("planner", "2026-11-08T10:40:12-05:00"),
        dispatch(
            "place/7f3a/end/2",
            "reviewer",
            "session-start",
            "2026-11-08T11:00:00-05:00",
        ),
        confirmation(
            "place/7f3a/end/2",
            1,
            "reviewer",
            "2026-11-08T11:00:00-05:00",
        ),
        known("reviewer", "2026-11-08T11:00:00-05:00"),
    ];
    let pending = pending(&records, LATER).unwrap();
    assert!(pending.readers.is_empty(), "{pending:?}");
    assert_eq!(pending.complete, [key("place/7f3a/end/2")]);
}

#[test]
fn a_delivery_one_reader_has_confirmed() {
    let records = [
        delivery("place/7f3a/end/2", 1, &["planner", "reviewer"], 604800),
        dispatch(
            "place/7f3a/end/2",
            "reviewer",
            "notice",
            "2026-11-08T10:02:05-05:00",
        ),
        dispatch(
            "place/7f3a/end/2",
            "planner",
            "notice",
            "2026-11-08T10:02:06-05:00",
        ),
        confirmation(
            "place/7f3a/end/2",
            1,
            "planner",
            "2026-11-08T10:40:12-05:00",
        ),
    ];
    let pending = pending(&records, LATER).unwrap();
    assert_eq!(keys(&pending), [("reviewer", vec!["place/7f3a/end/2"])]);
    let dispatched: Vec<&str> = pending.readers[0].deliveries[0]
        .dispatches
        .iter()
        .map(|dispatch| dispatch.reader.as_str())
        .collect();
    assert_eq!(
        dispatched,
        ["reviewer"],
        "its dispatches to that reader alone"
    );
    assert!(pending.complete.is_empty());
    assert_eq!(positions(&pending), [("planner", 1, "place/7f3a/end/2")]);
}

#[test]
fn a_later_key_passes_the_earlier() {
    let records = [
        delivery("place/7f3a/end/3", 3, &["planner"], 604800),
        delivery("place/7f3a/end/5", 5, &["planner"], 604800),
        confirmation(
            "place/7f3a/end/5",
            5,
            "planner",
            "2026-11-08T10:40:12-05:00",
        ),
    ];
    let pending = pending(&records, LATER).unwrap();
    assert!(pending.readers.is_empty(), "{pending:?}");
    assert_eq!(
        pending.complete,
        [key("place/7f3a/end/3"), key("place/7f3a/end/5")]
    );
    assert_eq!(pending.last, 5);
}

#[test]
fn deliveries_in_the_order_recorded() {
    let records = [
        delivery("c", 1, &["planner"], 604800),
        delivery("a", 2, &["planner", "reviewer"], 604800),
        delivery("b", 3, &["planner"], 604800),
        delivery("a", 4, &["stranger"], 60),
        dispatch("place/0000/end/1", "planner", "notice", AT),
    ];
    let pending = pending(&records, LATER).unwrap();
    assert_eq!(
        keys(&pending),
        [("planner", vec!["c", "a", "b"]), ("reviewer", vec!["a"])],
        "the first delivery under a key alone, and what names none passed over"
    );
    assert!(pending.readers[0].deliveries[0].dispatches.is_empty());
    assert_eq!(
        pending.last, 3,
        "a later delivery under a held key is passed over"
    );
}

#[test]
fn a_position_given() {
    let records = [
        delivery("place/7f3a/end/1", 1, &["planner"], 604800),
        delivery("place/7f3a/end/2", 2, &["planner"], 604800),
        delivery("place/7f3a/end/3", 3, &["planner"], 604800),
        confirmation(
            "place/7f3a/end/1",
            1,
            "planner",
            "2026-11-08T10:40:12-05:00",
        ),
        confirmation(
            "place/7f3a/end/2",
            2,
            "planner",
            "2026-11-08T11:00:00-05:00",
        ),
    ];
    let pending = pending(&records, LATER).unwrap();
    let [position] = pending.positions.as_slice() else {
        panic!("{pending:?}");
    };
    assert_eq!(
        (
            position.reader.as_str(),
            position.sequence.get(),
            position.key.as_str(),
            position.at.as_str()
        ),
        (
            "planner",
            2,
            "place/7f3a/end/2",
            "2026-11-08T11:00:00-05:00"
        )
    );
    assert_eq!(pending.last, 3);
    assert_eq!(keys(&pending), [("planner", vec!["place/7f3a/end/3"])]);
}

#[test]
fn a_sequence_number_held_twice() {
    let records = [
        delivery("a", 2, &["planner"], 604800),
        delivery("b", 2, &["planner"], 604800),
    ];
    let refused = pending(&records, LATER).unwrap_err();
    assert_eq!(refused.field, "sequence", "{refused}");
    assert!(refused.reason.contains("numbered 2"), "{refused}");
}

#[test]
fn an_earlier_log_numbered() {
    let records = [
        earlier("a", &["ops"]),
        earlier("b", &["ops"]),
        earlier("c", &["ops"]),
    ];
    let pending = pending(&records, LATER).unwrap();
    let numbered: Vec<(&str, u64)> = pending.readers[0]
        .deliveries
        .iter()
        .map(|pending| {
            (
                pending.delivery.key().as_str(),
                pending.delivery.sequence().get(),
            )
        })
        .collect();
    assert_eq!(numbered, [("a", 1), ("b", 2), ("c", 3)]);
    assert_eq!(pending.readers[0].reader.as_str(), "ops");
    assert_eq!(pending.last, 3);
    assert!(pending.positions.is_empty());
}

#[test]
fn an_earlier_log_loses_nothing_pending() {
    let records = [
        earlier("a", &["ops"]),
        earlier("b", &["ops"]),
        earlier("c", &["ops"]),
        earlier_confirmation("a", "ops", "2026-11-08T10:40:12-05:00"),
        dispatch("b", "ops", "notice", "2026-11-08T10:41:00-05:00"),
        earlier_confirmation("c", "ops", "2026-11-08T10:42:00-05:00"),
        known("ops", "2026-11-08T10:40:12-05:00"),
    ];
    let pending = pending(&records, LATER).unwrap();
    assert_eq!(positions(&pending), [("ops", 1, "a")]);
    assert_eq!(
        pending.positions[0].at.as_str(),
        "2026-11-08T10:40:12-05:00"
    );
    assert_eq!(keys(&pending), [("ops", vec!["b", "c"])]);
    let dispatched: Vec<&str> = pending.readers[0].deliveries[0]
        .dispatches
        .iter()
        .map(|dispatch| dispatch.by.as_str())
        .collect();
    assert_eq!(dispatched, ["notice"]);
    assert_eq!(pending.complete, [key("a")]);
    let later = [
        records.to_vec(),
        vec![confirmation("b", 2, "ops", "2026-11-08T11:00:00-05:00")],
    ]
    .concat();
    let pending = crate::pending(&later, LATER).unwrap();
    assert_eq!(
        positions(&pending),
        [("ops", 2, "b")],
        "a later weir-confirmation/2 stands over the earlier position"
    );
    assert_eq!(keys(&pending), [("ops", vec!["c"])]);
}

#[test]
fn a_call_made_twice() {
    let records = vec![
        delivery("place/7f3a/end/2", 1, &["planner", "reviewer"], 86400),
        dispatch(
            "place/7f3a/end/2",
            "planner",
            "notice",
            "2026-11-08T10:02:05-05:00",
        ),
        confirmation(
            "place/7f3a/end/2",
            1,
            "reviewer",
            "2026-11-08T10:40:12-05:00",
        ),
        known("reviewer", "2026-11-08T10:40:12-05:00"),
    ];
    let kept = records.clone();
    let first = pending(&records, "2026-11-12T09:00:00-05:00").unwrap();
    let second = pending(&records, "2026-11-12T09:00:00-05:00").unwrap();
    assert_eq!(first, second);
    assert_eq!(records, kept, "the records passed are unchanged");
    let refused = pending(&records, "now").unwrap_err();
    assert_eq!(refused.field, "now");
}

#[test]
fn dispatches_of_two_deliveries_interleaved() {
    let records = [
        delivery("a", 1, &["planner", "reviewer"], 604800),
        dispatch("a", "planner", "notice", "2026-11-08T10:02:01-05:00"),
        delivery("b", 2, &["planner"], 604800),
        dispatch("b", "planner", "notice", "2026-11-08T10:02:02-05:00"),
        dispatch("a", "reviewer", "notice", "2026-11-08T10:02:03-05:00"),
        dispatch("a", "planner", "wake", "2026-11-08T10:02:04-05:00"),
        dispatch("b", "planner", "wake", "2026-11-08T10:02:05-05:00"),
    ];
    let pending = pending(&records, LATER).unwrap();
    let dispatched = |reader: usize, delivery: usize| -> Vec<(&str, &str)> {
        pending.readers[reader].deliveries[delivery]
            .dispatches
            .iter()
            .map(|dispatch| (dispatch.key.as_str(), dispatch.by.as_str()))
            .collect()
    };
    assert_eq!(
        keys(&pending),
        [("planner", vec!["a", "b"]), ("reviewer", vec!["a"])]
    );
    assert_eq!(dispatched(0, 0), [("a", "notice"), ("a", "wake")]);
    assert_eq!(dispatched(0, 1), [("b", "notice"), ("b", "wake")]);
    assert_eq!(dispatched(1, 0), [("a", "notice")]);
}
