//! `owed`, held to delivery-calls' "The calls are functions over the
//! records their caller passes", "owed gives every delivery a reader has
//! not confirmed", "owed marks a delivery past its expiry expired", "owed
//! says whether a reader's name is known", "owed lists the deliveries
//! done", "owed reads each record once", "The feed's last number is the
//! highest its records hold", "owed gives each reader's position and the
//! feed's last number", "Every call reads the earlier majors numbered in
//! their order" and "An earlier reader's position is the end of its
//! unbroken run"
//! (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position,
//! a-deliverys-number-and-its-readers-position-are-written-in-its-records,
//! an-earlier-feeds-positions-end-each-readers-unbroken-run,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown,
//! an-answer-of-what-is-owed-says-whether-the-readers-name-is-known,
//! the-delivery-calls-are-functions-over-records-and-times).

use crate::{
    owed, Confirmation, Delivery, EarlierConfirmation, EarlierDelivery, Handover, Key, Known,
    Message, Number, Owed, Reader, Record, Span, Time, Way,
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

fn delivery(under: &str, number: u64, readers: &[&str], span: u64) -> Record {
    Delivery::new(
        key(under),
        Number::new(number).unwrap(),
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

fn handover(under: &str, to: &str, by: &str, when: &str) -> Record {
    Handover {
        key: key(under),
        reader: reader(to),
        by: Way::parse(by).unwrap(),
        at: at(when),
    }
    .into()
}

fn confirmation(under: &str, number: u64, by: &str, when: &str) -> Record {
    Confirmation {
        key: key(under),
        number: Number::new(number).unwrap(),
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

/// Each reader owed, with the keys it is owed, as `owed` gives them.
fn keys(owed: &Owed) -> Vec<(&str, Vec<&str>)> {
    owed.readers
        .iter()
        .map(|owed| {
            (
                owed.reader.as_str(),
                owed.deliveries
                    .iter()
                    .map(|owed| owed.delivery.key().as_str())
                    .collect(),
            )
        })
        .collect()
}

/// Each reader's position, by its reader, number and key.
fn positions(owed: &Owed) -> Vec<(&str, u64, &str)> {
    owed.positions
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
    let records = [delivery("place/7f3a/end/2", 1, &["planer"], 86400)];
    let owed = owed(&records, "2026-11-12T09:00:00-05:00").unwrap();
    let [planer] = owed.readers.as_slice() else {
        panic!("{owed:?}");
    };
    assert_eq!(planer.reader.as_str(), "planer");
    assert!(!planer.known, "no reader has confirmed under `planer`");
    let [delivery] = planer.deliveries.as_slice() else {
        panic!("{planer:?}");
    };
    assert!(delivery.expired);
    assert!(owed.done.is_empty());
    let before = crate::owed(&records, "2026-11-09T10:01:59-05:00").unwrap();
    assert!(!before.readers[0].deliveries[0].expired);
    let at_expiry = crate::owed(&records, "2026-11-09T15:02:00Z").unwrap();
    assert!(at_expiry.readers[0].deliveries[0].expired, "at its expiry");
}

#[test]
fn a_name_stays_known_after_its_deliveries_are_let_go_of() {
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
    let owed = owed(&records, "2026-11-08T11:00:00-05:00").unwrap();
    assert_eq!(keys(&owed), [("planner", vec!["place/7f3a/end/2"])]);
    assert!(owed.readers[0].known);
}

#[test]
fn a_delivery_done_when_every_reader_confirms() {
    let records = [
        delivery("place/7f3a/end/2", 1, &["planner", "reviewer"], 604800),
        handover(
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
        handover(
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
    let owed = owed(&records, LATER).unwrap();
    assert!(owed.readers.is_empty(), "{owed:?}");
    assert_eq!(owed.done, [key("place/7f3a/end/2")]);
}

#[test]
fn a_delivery_one_reader_has_confirmed() {
    let records = [
        delivery("place/7f3a/end/2", 1, &["planner", "reviewer"], 604800),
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
        confirmation(
            "place/7f3a/end/2",
            1,
            "planner",
            "2026-11-08T10:40:12-05:00",
        ),
    ];
    let owed = owed(&records, LATER).unwrap();
    assert_eq!(keys(&owed), [("reviewer", vec!["place/7f3a/end/2"])]);
    let handed: Vec<&str> = owed.readers[0].deliveries[0]
        .handovers
        .iter()
        .map(|handover| handover.reader.as_str())
        .collect();
    assert_eq!(handed, ["reviewer"], "its hand-overs to that reader alone");
    assert!(owed.done.is_empty());
    assert_eq!(positions(&owed), [("planner", 1, "place/7f3a/end/2")]);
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
    let owed = owed(&records, LATER).unwrap();
    assert!(owed.readers.is_empty(), "{owed:?}");
    assert_eq!(
        owed.done,
        [key("place/7f3a/end/3"), key("place/7f3a/end/5")]
    );
    assert_eq!(owed.last, 5);
}

#[test]
fn deliveries_in_the_order_recorded() {
    let records = [
        delivery("c", 1, &["planner"], 604800),
        delivery("a", 2, &["planner", "reviewer"], 604800),
        delivery("b", 3, &["planner"], 604800),
        delivery("a", 4, &["stranger"], 60),
        handover("place/0000/end/1", "planner", "notice", AT),
    ];
    let owed = owed(&records, LATER).unwrap();
    assert_eq!(
        keys(&owed),
        [("planner", vec!["c", "a", "b"]), ("reviewer", vec!["a"])],
        "the first delivery under a key alone, and what names none passed over"
    );
    assert!(owed.readers[0].deliveries[0].handovers.is_empty());
    assert_eq!(
        owed.last, 3,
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
    let owed = owed(&records, LATER).unwrap();
    let [position] = owed.positions.as_slice() else {
        panic!("{owed:?}");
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
    assert_eq!(owed.last, 3);
    assert_eq!(keys(&owed), [("planner", vec!["place/7f3a/end/3"])]);
}

#[test]
fn a_number_held_twice() {
    let records = [
        delivery("a", 2, &["planner"], 604800),
        delivery("b", 2, &["planner"], 604800),
    ];
    let refused = owed(&records, LATER).unwrap_err();
    assert_eq!(refused.field, "number", "{refused}");
    assert!(refused.reason.contains("numbered 2"), "{refused}");
}

#[test]
fn an_earlier_feed_numbered() {
    let records = [
        earlier("a", &["ops"]),
        earlier("b", &["ops"]),
        earlier("c", &["ops"]),
    ];
    let owed = owed(&records, LATER).unwrap();
    let numbered: Vec<(&str, u64)> = owed.readers[0]
        .deliveries
        .iter()
        .map(|owed| (owed.delivery.key().as_str(), owed.delivery.number().get()))
        .collect();
    assert_eq!(numbered, [("a", 1), ("b", 2), ("c", 3)]);
    assert_eq!(owed.readers[0].reader.as_str(), "ops");
    assert_eq!(owed.last, 3);
    assert!(owed.positions.is_empty());
}

#[test]
fn an_earlier_feed_loses_nothing_owed() {
    let records = [
        earlier("a", &["ops"]),
        earlier("b", &["ops"]),
        earlier("c", &["ops"]),
        earlier_confirmation("a", "ops", "2026-11-08T10:40:12-05:00"),
        handover("b", "ops", "notice", "2026-11-08T10:41:00-05:00"),
        earlier_confirmation("c", "ops", "2026-11-08T10:42:00-05:00"),
        known("ops", "2026-11-08T10:40:12-05:00"),
    ];
    let owed = owed(&records, LATER).unwrap();
    assert_eq!(positions(&owed), [("ops", 1, "a")]);
    assert_eq!(owed.positions[0].at.as_str(), "2026-11-08T10:40:12-05:00");
    assert_eq!(keys(&owed), [("ops", vec!["b", "c"])]);
    let handed: Vec<&str> = owed.readers[0].deliveries[0]
        .handovers
        .iter()
        .map(|handover| handover.by.as_str())
        .collect();
    assert_eq!(handed, ["notice"]);
    assert_eq!(owed.done, [key("a")]);
    let later = [
        records.to_vec(),
        vec![confirmation("b", 2, "ops", "2026-11-08T11:00:00-05:00")],
    ]
    .concat();
    let owed = crate::owed(&later, LATER).unwrap();
    assert_eq!(
        positions(&owed),
        [("ops", 2, "b")],
        "a later weir-confirmation/2 stands over the earlier position"
    );
    assert_eq!(keys(&owed), [("ops", vec!["c"])]);
}

#[test]
fn a_call_made_twice() {
    let records = vec![
        delivery("place/7f3a/end/2", 1, &["planner", "reviewer"], 86400),
        handover(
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
    let first = owed(&records, "2026-11-12T09:00:00-05:00").unwrap();
    let second = owed(&records, "2026-11-12T09:00:00-05:00").unwrap();
    assert_eq!(first, second);
    assert_eq!(records, kept, "the records passed are unchanged");
    let refused = owed(&records, "now").unwrap_err();
    assert_eq!(refused.field, "now");
}

#[test]
fn hand_overs_of_two_deliveries_interleaved() {
    let records = [
        delivery("a", 1, &["planner", "reviewer"], 604800),
        handover("a", "planner", "notice", "2026-11-08T10:02:01-05:00"),
        delivery("b", 2, &["planner"], 604800),
        handover("b", "planner", "notice", "2026-11-08T10:02:02-05:00"),
        handover("a", "reviewer", "notice", "2026-11-08T10:02:03-05:00"),
        handover("a", "planner", "wake", "2026-11-08T10:02:04-05:00"),
        handover("b", "planner", "wake", "2026-11-08T10:02:05-05:00"),
    ];
    let owed = owed(&records, LATER).unwrap();
    let handed = |reader: usize, delivery: usize| -> Vec<(&str, &str)> {
        owed.readers[reader].deliveries[delivery]
            .handovers
            .iter()
            .map(|handover| (handover.key.as_str(), handover.by.as_str()))
            .collect()
    };
    assert_eq!(
        keys(&owed),
        [("planner", vec!["a", "b"]), ("reviewer", vec!["a"])]
    );
    assert_eq!(handed(0, 0), [("a", "notice"), ("a", "wake")]);
    assert_eq!(handed(0, 1), [("b", "notice"), ("b", "wake")]);
    assert_eq!(handed(1, 0), [("a", "notice")]);
}
