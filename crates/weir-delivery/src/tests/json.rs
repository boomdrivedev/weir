//! A delivery's events in JSON: each event is spelled as one JSON line, its
//! arguments in its tool's store, holding no number
//! (weir-delivery-alone-spells-a-deliverys-records,
//! a-deliverys-records-name-four-formats).

use serde_json::{Map, Value};

use crate::{json, Delivery, Event, Key, Message, Reader, Span, Time};

/// C.8's example in the current majors, one JSON line of each event.
const C8: &str = r#"{"format": "weir-delivery/3", "key": "place/7f3a/end/2", "readers": ["planner"], "message": "construct ended: the change is written.", "recorded_at": "2026-11-08T10:02:00-05:00", "expires_at": "2026-11-15T10:02:00-05:00"}
{"format": "weir-handover/1", "key": "place/7f3a/end/2", "reader": "planner", "by": "notice", "at": "2026-11-08T10:02:05-05:00"}
{"format": "weir-confirmation/3", "key": "place/7f3a/end/2", "reader": "planner", "at": "2026-11-08T10:40:12-05:00"}
{"format": "weir-known/1", "reader": "planner", "known_at": "2026-11-08T10:40:12-05:00"}
"#;

#[test]
fn the_statements_example_read() {
    let events = json::read_lines(C8).unwrap();
    let [Event::Delivery(delivery), Event::Handover(handover), Event::Confirmation(confirmation), Event::Known(known)] =
        events.as_slice()
    else {
        panic!("{events:?}");
    };
    let formats: Vec<&str> = events.iter().map(Event::format).collect();
    assert_eq!(
        formats,
        [
            "weir-delivery/3",
            "weir-handover/1",
            "weir-confirmation/3",
            "weir-known/1"
        ]
    );
    assert_eq!(delivery.key().as_str(), "place/7f3a/end/2");
    assert_eq!(delivery.readers(), [Reader::parse("planner").unwrap()]);
    assert_eq!(
        delivery.message().as_str(),
        "construct ended: the change is written."
    );
    assert_eq!(delivery.expires_at().as_str(), "2026-11-15T10:02:00-05:00");
    assert_eq!(
        (handover.reader.as_str(), handover.by.as_str()),
        ("planner", "notice")
    );
    assert_eq!(
        (
            confirmation.key.as_str(),
            confirmation.reader.as_str(),
            confirmation.at.as_str()
        ),
        ("place/7f3a/end/2", "planner", "2026-11-08T10:40:12-05:00")
    );
    assert_eq!(
        (known.reader.as_str(), known.known_at.as_str()),
        ("planner", "2026-11-08T10:40:12-05:00")
    );
    assert_eq!(json::write_lines(&events), C8, "spelled back byte for byte");
    for (line, event) in C8.lines().zip(&events) {
        assert_eq!(json::write(event), line);
        assert_eq!(&json::read(line).unwrap(), event);
    }
}

/// A store's events for one delivery to `planner` and `reviewer`: the
/// delivery, a handover to each, and a confirmation by each of its key.
const LOG: &str = r#"{"format": "weir-delivery/3", "key": "place/7f3a/end/2", "readers": ["planner", "reviewer"], "message": "construct ended: the change is written.", "recorded_at": "2026-11-08T10:02:00-05:00", "expires_at": "2026-11-15T10:02:00-05:00"}
{"format": "weir-handover/1", "key": "place/7f3a/end/2", "reader": "planner", "by": "notice", "at": "2026-11-08T10:02:05-05:00"}
{"format": "weir-handover/1", "key": "place/7f3a/end/2", "reader": "reviewer", "by": "notice", "at": "2026-11-08T10:02:06-05:00"}
{"format": "weir-confirmation/3", "key": "place/7f3a/end/2", "reader": "planner", "at": "2026-11-08T10:40:12-05:00"}
{"format": "weir-confirmation/3", "key": "place/7f3a/end/2", "reader": "reviewer", "at": "2026-11-08T11:00:00-05:00"}
"#;

#[test]
fn a_log_of_the_current_majors_read() {
    let events = json::read_lines(LOG).unwrap();
    let [Event::Delivery(delivery), Event::Handover(first), Event::Handover(second), Event::Confirmation(planner), Event::Confirmation(reviewer)] =
        events.as_slice()
    else {
        panic!("{events:?}");
    };
    let readers: Vec<&str> = delivery.readers().iter().map(Reader::as_str).collect();
    assert_eq!(readers, ["planner", "reviewer"]);
    assert_eq!(
        (first.reader.as_str(), second.reader.as_str()),
        ("planner", "reviewer")
    );
    assert_eq!(
        (
            planner.key.as_str(),
            planner.reader.as_str(),
            reviewer.reader.as_str()
        ),
        ("place/7f3a/end/2", "planner", "reviewer")
    );
    assert_eq!(
        json::write_lines(&events),
        LOG,
        "spelled back byte for byte"
    );
}

#[test]
fn a_delivery_with_its_readers_left_out() {
    let line = r#"{"format": "weir-delivery/3", "key": "place/7f3a/end/2", "message": "m", "recorded_at": "2026-11-08T10:02:00-05:00", "expires_at": "2026-11-15T10:02:00-05:00"}"#;
    let refused = json::read(line).unwrap_err();
    assert_eq!(refused.field, "readers");
    let none = line.replace(r#""message""#, r#""readers": [], "message""#);
    assert_eq!(json::read(&none).unwrap_err().field, "readers");
}

#[test]
fn a_line_out_of_its_format() {
    let confirmation = r#"{"format": "weir-confirmation/3", "key": "k", "reader": "planner", "at": "2026-11-08T10:40:12-05:00"}"#;
    for (line, field) in [
        (
            confirmation.replace(r#""at""#, r#""note": "x", "at""#),
            "note",
        ),
        (
            confirmation.replace(r#""reader": "planner", "#, ""),
            "reader",
        ),
        (
            confirmation.replace(r#""reader": "planner""#, r#""reader": 7"#),
            "reader",
        ),
        (
            confirmation.replace(r#""at""#, r#""reader": "reviewer", "at""#),
            "reader",
        ),
        (
            confirmation.replace("confirmation/3", "confirmation/4"),
            "format",
        ),
        (confirmation.replace("10:40:12-05:00", "10:40:12"), "at"),
        ("[]".to_string(), "line"),
    ] {
        let refused = json::read(&line).unwrap_err();
        assert_eq!(refused.field, field, "{line}: {refused}");
    }
    let refused = json::read_lines(&format!("{confirmation}\n\n{{}}\n")).unwrap_err();
    assert_eq!(refused.field, "format");
    assert!(refused.reason.ends_with("on line 3"), "{refused}");
}

#[test]
fn a_deliverys_event_holds_no_number() {
    let delivery: Event = Delivery::new(
        Key::parse("place/7f3a/end/2").unwrap(),
        Message::parse("construct ended: the change is written.").unwrap(),
        vec![Reader::parse("planner").unwrap()],
        Time::parse("2026-11-08T10:02:00-05:00", "at").unwrap(),
        Span::seconds(604800).unwrap(),
    )
    .unwrap()
    .into();
    let line = json::write(&delivery);
    assert!(
        line.starts_with(r#"{"format": "weir-delivery/3", "#),
        "{line}"
    );
    let object: Map<String, Value> = serde_json::from_str(&line).unwrap();
    let mut fields: Vec<&str> = object.keys().map(String::as_str).collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        [
            "expires_at",
            "format",
            "key",
            "message",
            "readers",
            "recorded_at"
        ],
        "its arguments in its tool's store, and no `number`: {line}"
    );
}
