//! A delivery's records in recutils, held to delivery-records' "The records
//! are spelled in recutils" and "A record out of its format is refused"
//! (every-record-names-its-format-and-major,
//! records-are-recutils-at-rest-and-json-in-flight,
//! weir-delivery-alone-spells-a-deliverys-records).

use crate::rec;

#[test]
fn a_record_of_a_format_the_crate_does_not_read() {
    let text = "format: weir-delivery/2\nkey: place/7f3a/end/2\n";
    let refused = rec::read(text).unwrap_err();
    assert_eq!(refused.field, "format");
    assert!(refused.reason.contains("weir-delivery/2"), "{refused}");
    let none = rec::read("key: place/7f3a/end/2\n").unwrap_err();
    assert_eq!(none.field, "format");
}

#[test]
fn a_field_the_format_does_not_name() {
    let text = "format: weir-confirmation/1\nkey: place/7f3a/end/2\nreader: planner\n\
                at: 2026-11-08T10:40:12-05:00\nnote: read twice\n";
    let refused = rec::read(text).unwrap_err();
    assert_eq!(refused.field, "note");
}

#[test]
fn a_field_missing_or_given_twice() {
    let missing = "format: weir-handover/1\nkey: place/7f3a/end/2\nreader: planner\n\
                   at: 2026-11-08T10:02:05-05:00\n";
    assert_eq!(rec::read(missing).unwrap_err().field, "by");
    let twice = "format: weir-known/1\nreader: planner\nreader: reviewer\n\
                 known_at: 2026-11-08T10:40:12-05:00\n";
    let refused = rec::read(twice).unwrap_err();
    assert_eq!(refused.field, "reader");
    assert!(refused.reason.contains("more than once"), "{refused}");
    let no_reader = "format: weir-delivery/1\nkey: k\nmessage: m\n\
                     recorded_at: 2026-11-08T10:02:00-05:00\nexpires_at: 2026-11-08T10:03:00-05:00\n";
    assert_eq!(rec::read(no_reader).unwrap_err().field, "reader");
    let bad_time =
        "format: weir-confirmation/1\nkey: k\nreader: planner\nat: 2026-11-08T10:40:12\n";
    assert_eq!(rec::read(bad_time).unwrap_err().field, "at");
}
