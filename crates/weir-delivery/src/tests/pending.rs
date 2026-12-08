//! `pending` answers from the events its caller passes alone, each counted
//! at the number its store gives it, the numbers rising. It gives every
//! delivery a reader has not confirmed, the first under each key alone,
//! marks a delivery expired at its expiry, says whether a reader's name is
//! known, lists the deliveries done, gives each reader's position, moved
//! only by a confirmation of a delivery before it that names its reader,
//! and reads each event once
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
//! a-delivery-is-recorded-once-per-key-and-never-changes,
//! a-reader-keeps-its-own-position,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown,
//! an-answer-of-what-is-pending-says-whether-the-readers-name-is-known,
//! the-delivery-calls-are-functions-over-records-and-times).

use super::{at as numbered_at, numbered};
use crate::{
    pending, Confirmation, Delivery, Event, Handover, Key, Known, Message, Pending, Reader, Span,
    Time, Way,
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

fn delivery(under: &str, readers: &[&str], span: u64) -> Event {
    Delivery::new(
        key(under),
        Message::parse("construct ended: the change is written.").unwrap(),
        readers.iter().map(|name| reader(name)).collect(),
        at(AT),
        Span::seconds(span).unwrap(),
    )
    .unwrap()
    .into()
}

fn handover(under: &str, to: &str, by: &str, when: &str) -> Event {
    Handover {
        key: key(under),
        reader: reader(to),
        by: Way::parse(by).unwrap(),
        at: at(when),
    }
    .into()
}

fn confirmation(under: &str, by: &str, when: &str) -> Event {
    Confirmation {
        key: key(under),
        reader: reader(by),
        at: at(when),
    }
    .into()
}

fn known(name: &str, when: &str) -> Event {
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

/// Each reader's position, by its reader, number and key.
fn positions(pending: &Pending) -> Vec<(&str, u64, &str)> {
    pending
        .positions
        .iter()
        .map(|position| {
            (
                position.reader.as_str(),
                position.number.get(),
                position.key.as_str(),
            )
        })
        .collect()
}

#[test]
fn an_expired_delivery_for_a_misspelt_reader() {
    let events = numbered([delivery("place/7f3a/end/2", &["planer"], 86400)]);
    let pending = pending(&events, "2026-11-12T09:00:00-05:00").unwrap();
    let [planer] = pending.readers.as_slice() else {
        panic!("{pending:?}");
    };
    assert_eq!(planer.reader.as_str(), "planer");
    assert!(!planer.known, "no reader has confirmed under `planer`");
    let [delivery] = planer.deliveries.as_slice() else {
        panic!("{planer:?}");
    };
    assert!(delivery.expired);
    assert!(pending.done.is_empty());
    let before = crate::pending(&events, "2026-11-09T10:01:59-05:00").unwrap();
    assert!(!before.readers[0].deliveries[0].expired);
    let at_expiry = crate::pending(&events, "2026-11-09T15:02:00Z").unwrap();
    assert!(at_expiry.readers[0].deliveries[0].expired, "at its expiry");
}

#[test]
fn a_name_stays_known_after_its_deliveries_are_pruned() {
    let events = numbered([
        known("planner", "2026-11-01T09:00:00-05:00"),
        delivery("place/7f3a/end/2", &["planner"], 604800),
    ]);
    let pending = pending(&events, "2026-11-08T11:00:00-05:00").unwrap();
    assert_eq!(keys(&pending), [("planner", vec!["place/7f3a/end/2"])]);
    assert!(pending.readers[0].known);
}

#[test]
fn a_delivery_done_when_every_reader_confirms() {
    let events = numbered([
        delivery("place/7f3a/end/2", &["planner", "reviewer"], 604800),
        handover(
            "place/7f3a/end/2",
            "planner",
            "notice",
            "2026-11-08T10:02:05-05:00",
        ),
        confirmation("place/7f3a/end/2", "planner", "2026-11-08T10:40:12-05:00"),
        known("planner", "2026-11-08T10:40:12-05:00"),
        handover(
            "place/7f3a/end/2",
            "reviewer",
            "session-start",
            "2026-11-08T11:00:00-05:00",
        ),
        confirmation("place/7f3a/end/2", "reviewer", "2026-11-08T11:00:00-05:00"),
        known("reviewer", "2026-11-08T11:00:00-05:00"),
    ]);
    let pending = pending(&events, LATER).unwrap();
    assert!(pending.readers.is_empty(), "{pending:?}");
    assert_eq!(pending.done, [key("place/7f3a/end/2")]);
}

#[test]
fn a_delivery_one_reader_has_confirmed() {
    let events = numbered([
        delivery("place/7f3a/end/2", &["planner", "reviewer"], 604800),
        handover(
            "place/7f3a/end/2",
            "reviewer",
            "notice",
            "2026-11-08T10:02:05-05:00",
        ),
        handover(
            "place/7f3a/end/2",
            "planner",
            "notice",
            "2026-11-08T10:02:06-05:00",
        ),
        confirmation("place/7f3a/end/2", "planner", "2026-11-08T10:40:12-05:00"),
    ]);
    let pending = pending(&events, LATER).unwrap();
    assert_eq!(keys(&pending), [("reviewer", vec!["place/7f3a/end/2"])]);
    let delivered: Vec<&str> = pending.readers[0].deliveries[0]
        .handovers
        .iter()
        .map(|handover| handover.reader.as_str())
        .collect();
    assert_eq!(
        delivered,
        ["reviewer"],
        "its handovers to that reader alone"
    );
    assert!(pending.done.is_empty());
    assert_eq!(positions(&pending), [("planner", 1, "place/7f3a/end/2")]);
}

#[test]
fn a_later_key_passes_the_earlier() {
    let events = [
        numbered_at(3, delivery("place/7f3a/end/3", &["planner"], 604800)),
        numbered_at(5, delivery("place/7f3a/end/5", &["planner"], 604800)),
        numbered_at(
            6,
            confirmation("place/7f3a/end/5", "planner", "2026-11-08T10:40:12-05:00"),
        ),
    ];
    let pending = pending(&events, LATER).unwrap();
    assert!(pending.readers.is_empty(), "{pending:?}");
    assert_eq!(
        pending.done,
        [key("place/7f3a/end/3"), key("place/7f3a/end/5")]
    );
    assert_eq!(positions(&pending), [("planner", 5, "place/7f3a/end/5")]);
}

#[test]
fn deliveries_in_the_order_recorded() {
    let events = [
        numbered_at(2, delivery("c", &["planner"], 604800)),
        numbered_at(5, delivery("a", &["planner", "reviewer"], 604800)),
        numbered_at(9, delivery("b", &["planner"], 604800)),
        numbered_at(10, handover("place/0000/end/1", "planner", "notice", AT)),
    ];
    let pending = pending(&events, LATER).unwrap();
    assert_eq!(
        keys(&pending),
        [("planner", vec!["c", "a", "b"]), ("reviewer", vec!["a"])],
        "in the store's order, and what names no delivery passed over"
    );
    let numbers: Vec<u64> = pending.readers[0]
        .deliveries
        .iter()
        .map(|pending| pending.number.get())
        .collect();
    assert_eq!(numbers, [2, 5, 9], "each at its store's number");
    assert!(pending.readers[0].deliveries[0].handovers.is_empty());
}

#[test]
fn a_position_given() {
    let events = numbered([
        delivery("place/7f3a/end/1", &["planner"], 604800),
        delivery("place/7f3a/end/2", &["planner"], 604800),
        delivery("place/7f3a/end/3", &["planner"], 604800),
        confirmation("place/7f3a/end/1", "planner", "2026-11-08T10:40:12-05:00"),
        confirmation("place/7f3a/end/2", "planner", "2026-11-08T11:00:00-05:00"),
    ]);
    let pending = pending(&events, LATER).unwrap();
    let [position] = pending.positions.as_slice() else {
        panic!("{pending:?}");
    };
    assert_eq!(
        (
            position.reader.as_str(),
            position.number.get(),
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
    assert_eq!(keys(&pending), [("planner", vec!["place/7f3a/end/3"])]);
}

#[test]
fn a_call_made_twice() {
    let events = numbered([
        delivery("place/7f3a/end/2", &["planner", "reviewer"], 86400),
        handover(
            "place/7f3a/end/2",
            "planner",
            "notice",
            "2026-11-08T10:02:05-05:00",
        ),
        confirmation("place/7f3a/end/2", "reviewer", "2026-11-08T10:40:12-05:00"),
        known("reviewer", "2026-11-08T10:40:12-05:00"),
    ]);
    let kept = events.clone();
    let first = pending(&events, "2026-11-12T09:00:00-05:00").unwrap();
    let second = pending(&events, "2026-11-12T09:00:00-05:00").unwrap();
    assert_eq!(first, second);
    assert_eq!(events, kept, "the events passed are unchanged");
    let refused = pending(&events, "now").unwrap_err();
    assert_eq!(refused.field, "now");
}

#[test]
fn handover_records_of_two_deliveries_interleaved() {
    let events = numbered([
        delivery("a", &["planner", "reviewer"], 604800),
        handover("a", "planner", "notice", "2026-11-08T10:02:01-05:00"),
        delivery("b", &["planner"], 604800),
        handover("b", "planner", "notice", "2026-11-08T10:02:02-05:00"),
        handover("a", "reviewer", "notice", "2026-11-08T10:02:03-05:00"),
        handover("a", "planner", "wake", "2026-11-08T10:02:04-05:00"),
        handover("b", "planner", "wake", "2026-11-08T10:02:05-05:00"),
    ]);
    let pending = pending(&events, LATER).unwrap();
    let delivered = |reader: usize, delivery: usize| -> Vec<(&str, &str)> {
        pending.readers[reader].deliveries[delivery]
            .handovers
            .iter()
            .map(|handover| (handover.key.as_str(), handover.by.as_str()))
            .collect()
    };
    assert_eq!(
        keys(&pending),
        [("planner", vec!["a", "b"]), ("reviewer", vec!["a"])]
    );
    assert_eq!(delivered(0, 0), [("a", "notice"), ("a", "wake")]);
    assert_eq!(delivered(0, 1), [("b", "notice"), ("b", "wake")]);
    assert_eq!(delivered(1, 0), [("a", "notice")]);
}

#[test]
fn numbers_that_skip() {
    let events = [
        numbered_at(4, delivery("place/7f3a/end/4", &["planner"], 604800)),
        numbered_at(9, delivery("place/7f3a/end/9", &["planner"], 604800)),
        numbered_at(
            11,
            confirmation("place/7f3a/end/4", "planner", "2026-11-08T10:40:12-05:00"),
        ),
    ];
    let pending = pending(&events, LATER).unwrap();
    assert_eq!(positions(&pending), [("planner", 4, "place/7f3a/end/4")]);
    assert_eq!(keys(&pending), [("planner", vec!["place/7f3a/end/9"])]);
    assert_eq!(pending.readers[0].deliveries[0].number.get(), 9);
}

#[test]
fn a_number_given_twice() {
    let events = [
        numbered_at(2, delivery("a", &["planner"], 604800)),
        numbered_at(2, delivery("b", &["planner"], 604800)),
    ];
    let refused = pending(&events, LATER).unwrap_err();
    assert_eq!(refused.field, "number", "{refused}");
    assert!(refused.reason.contains('2'), "{refused}");
    let falling = [
        numbered_at(3, delivery("a", &["planner"], 604800)),
        numbered_at(2, delivery("b", &["planner"], 604800)),
    ];
    assert_eq!(pending(&falling, LATER).unwrap_err().field, "number");
    assert_eq!(
        crate::Number::new(0).unwrap_err().field,
        "number",
        "no event is numbered 0"
    );
}

#[test]
fn two_deliveries_under_one_key() {
    let later = Delivery::new(
        key("place/7f3a/end/2"),
        Message::parse("another message").unwrap(),
        vec![reader("planner")],
        at(AT),
        Span::seconds(604800).unwrap(),
    )
    .unwrap();
    let events = [
        numbered_at(2, delivery("place/7f3a/end/2", &["planner"], 604800)),
        numbered_at(4, later),
    ];
    let pending = pending(&events, LATER).unwrap();
    let [planner] = pending.readers.as_slice() else {
        panic!("{pending:?}");
    };
    let [first] = planner.deliveries.as_slice() else {
        panic!("the first delivery under the key alone: {planner:?}");
    };
    assert_eq!(first.number.get(), 2);
    assert_eq!(
        first.delivery.message().as_str(),
        "construct ended: the change is written."
    );
}

#[test]
fn a_confirmation_by_a_reader_the_delivery_does_not_name() {
    let events = numbered([
        delivery("place/7f3a/end/1", &["planner"], 604800),
        confirmation("place/7f3a/end/1", "reviewer", "2026-11-08T10:40:12-05:00"),
    ]);
    let pending = pending(&events, LATER).unwrap();
    assert!(pending.positions.is_empty(), "{pending:?}");
    assert_eq!(keys(&pending), [("planner", vec!["place/7f3a/end/1"])]);
    let before_its_delivery = numbered([
        confirmation("place/7f3a/end/1", "planner", "2026-11-08T10:01:00-05:00"),
        delivery("place/7f3a/end/1", &["planner"], 604800),
    ]);
    let pending = crate::pending(&before_its_delivery, LATER).unwrap();
    assert!(
        pending.positions.is_empty(),
        "a confirmation before its delivery moves nothing: {pending:?}"
    );
    assert_eq!(keys(&pending), [("planner", vec!["place/7f3a/end/1"])]);
}
