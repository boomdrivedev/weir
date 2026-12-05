//! A delivery's records in recutils, held to delivery-records' "The records
//! are spelled in recutils", "A record out of its format is refused, naming its field" and
//! "A sequence number is a whole number from one"
//! (every-record-names-its-format-and-major,
//! records-are-recutils-at-rest-and-json-in-flight,
//! weir-delivery-alone-spells-a-deliverys-records,
//! a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records).

use crate::rec;

#[test]
fn a_record_of_a_format_the_crate_does_not_read() {
    let text = "format: weir-delivery/3\nkey: place/7f3a/end/2\n";
    let refused = rec::read(text).unwrap_err();
    assert_eq!(refused.field, "format");
    assert!(refused.reason.contains("weir-delivery/3"), "{refused}");
    let none = rec::read("key: place/7f3a/end/2\n").unwrap_err();
    assert_eq!(none.field, "format");
}

#[test]
fn a_field_the_format_does_not_name() {
    let text = "format: weir-confirmation/2\nkey: place/7f3a/end/2\nsequence: 1\nreader: planner\n\
                at: 2026-11-08T10:40:12-05:00\nnote: read twice\n";
    let refused = rec::read(text).unwrap_err();
    assert_eq!(refused.field, "note");
}

/// A delivery of the current major, its `sequence` field as `sequence` gives
/// it, or none where it is `None`.
fn delivery(sequence: Option<&str>) -> String {
    let sequence = sequence.map_or(String::new(), |sequence| format!("sequence: {sequence}\n"));
    format!(
        "format: weir-delivery/2\nkey: k\n{sequence}reader: planner\nmessage: m\n\
         recorded_at: 2026-11-08T10:02:00-05:00\nexpires_at: 2026-11-08T10:03:00-05:00\n"
    )
}

#[test]
fn a_field_missing_or_given_twice() {
    for (text, field, says) in [
        (
            "format: weir-handover/1\nkey: place/7f3a/end/2\nreader: planner\n\
             at: 2026-11-08T10:02:05-05:00\n"
                .to_string(),
            "by",
            "",
        ),
        (
            "format: weir-known/1\nreader: planner\nreader: reviewer\n\
             known_at: 2026-11-08T10:40:12-05:00\n"
                .to_string(),
            "reader",
            "more than once",
        ),
        (
            "format: weir-delivery/2\nkey: k\nsequence: 1\nmessage: m\n\
             recorded_at: 2026-11-08T10:02:00-05:00\nexpires_at: 2026-11-08T10:03:00-05:00\n"
                .to_string(),
            "reader",
            "",
        ),
        (
            "format: weir-confirmation/2\nkey: k\nsequence: 1\nreader: planner\n\
             at: 2026-11-08T10:40:12\n"
                .to_string(),
            "at",
            "",
        ),
        (delivery(None), "sequence", "is missing"),
        (delivery(Some("0")), "sequence", "`0`"),
        (delivery(Some("01")), "sequence", "`01`"),
        (delivery(Some("-1")), "sequence", "`-1`"),
        (delivery(Some("+1")), "sequence", "`+1`"),
        (delivery(Some("one")), "sequence", "`one`"),
        (
            "format: weir-confirmation/2\nkey: k\nreader: planner\n\
             at: 2026-11-08T10:40:12-05:00\n"
                .to_string(),
            "sequence",
            "is missing",
        ),
    ] {
        let refused = rec::read(&text).unwrap_err();
        assert_eq!(refused.field, field, "{text}: {refused}");
        assert!(refused.reason.contains(says), "{text}: {refused}");
    }
    assert_eq!(rec::read(&delivery(Some("12"))).unwrap().len(), 1);
}
