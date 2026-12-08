//! A delivery's events in recutils: each event is spelled as a recutils
//! record holding no number, and a record out of its format is refused
//! (every-record-names-its-format-and-major,
//! records-are-recutils-at-rest-and-json-in-flight,
//! weir-delivery-alone-spells-a-deliverys-records,
//! a-deliverys-records-name-four-formats).

use crate::{rec, Event};

#[test]
fn a_record_of_a_format_the_crate_does_not_read() {
    let text = "format: weir-delivery/4\nkey: place/7f3a/end/2\n";
    let refused = rec::read(text).unwrap_err();
    assert_eq!(refused.field, "format");
    assert!(refused.reason.contains("weir-delivery/4"), "{refused}");
    let none = rec::read("key: place/7f3a/end/2\n").unwrap_err();
    assert_eq!(none.field, "format");
}

#[test]
fn a_field_the_format_does_not_name() {
    let text = "format: weir-confirmation/3\nkey: place/7f3a/end/2\nreader: planner\n\
                at: 2026-11-08T10:40:12-05:00\nnote: read twice\n";
    let refused = rec::read(text).unwrap_err();
    assert_eq!(refused.field, "note");
}

/// A delivery of the current major, with `number` before its readers where
/// one is given.
fn delivery(number: Option<&str>) -> String {
    let number = number.map_or(String::new(), |number| format!("number: {number}\n"));
    format!(
        "format: weir-delivery/3\nkey: k\n{number}reader: planner\nmessage: m\n\
         recorded_at: 2026-11-08T10:02:00-05:00\nexpires_at: 2026-11-08T10:03:00-05:00\n"
    )
}

#[test]
fn a_delivery_of_the_current_major_with_no_number() {
    let events = rec::read(&delivery(None)).unwrap();
    let [Event::Delivery(read)] = events.as_slice() else {
        panic!("{events:?}");
    };
    assert_eq!(read.key().as_str(), "k");
    assert_eq!(rec::write(&events), delivery(None), "spelled back as read");
}

#[test]
fn a_field_missing_or_given_twice() {
    for (text, field, says) in [
        (
            "format: weir-handover/1\nkey: place/7f3a/end/2\nreader: planner\n\
             at: 2026-11-08T10:02:05-05:00\n",
            "by",
            "",
        ),
        (
            "format: weir-known/1\nreader: planner\nreader: reviewer\n\
             known_at: 2026-11-08T10:40:12-05:00\n",
            "reader",
            "more than once",
        ),
        (
            "format: weir-delivery/3\nkey: k\nmessage: m\n\
             recorded_at: 2026-11-08T10:02:00-05:00\nexpires_at: 2026-11-08T10:03:00-05:00\n",
            "reader",
            "",
        ),
        (
            "format: weir-confirmation/3\nkey: k\nreader: planner\nat: 2026-11-08T10:40:12\n",
            "at",
            "",
        ),
        (
            "format: weir-confirmation/3\nkey: k\nat: 2026-11-08T10:40:12-05:00\n",
            "reader",
            "",
        ),
    ] {
        let refused = rec::read(text).unwrap_err();
        assert_eq!(refused.field, field, "{text}: {refused}");
        assert!(refused.reason.contains(says), "{text}: {refused}");
    }
}

#[test]
fn a_delivery_that_holds_a_number() {
    let refused = rec::read(&delivery(Some("1"))).unwrap_err();
    assert_eq!(refused.field, "number", "{refused}");
    assert!(
        refused.reason.contains("is no field of `weir-delivery/3`"),
        "{refused}"
    );
}

#[test]
fn a_record_of_an_earlier_major() {
    for text in [
        "format: weir-delivery/2\nkey: k\nnumber: 1\nreader: planner\nmessage: m\n\
         recorded_at: 2026-11-08T10:02:00-05:00\nexpires_at: 2026-11-08T10:03:00-05:00\n",
        "format: weir-confirmation/1\nkey: k\nreader: planner\nat: 2026-11-08T10:40:12-05:00\n",
    ] {
        let refused = rec::read(text).unwrap_err();
        assert_eq!(refused.field, "format", "{text}: {refused}");
        let format = text.lines().next().unwrap().trim_start_matches("format: ");
        assert!(refused.reason.contains(format), "{text}: {refused}");
    }
}
