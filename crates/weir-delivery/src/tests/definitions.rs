//! Each record has one definition in JSON Schema, and the records' reads
//! agree with it
//! (each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition,
//! weir-delivery-alone-spells-a-deliverys-records).

use std::fmt;

use proptest::prelude::*;
use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::{json, Value};
use weir_instance::{check, Refused, Version};

use crate::json::{fields_of, read};
use crate::{Event, Key, Reader, Way, CONFIRMATION, DEFINITIONS, DELIVERY, HANDOVER, KNOWN};

/// The definitions, each as JSON.
fn definitions() -> Vec<Value> {
    DEFINITIONS
        .iter()
        .map(|text| serde_json::from_str(text).unwrap())
        .collect()
}

/// The format a definition fixes.
fn format(definition: &Value) -> &str {
    definition["properties"]["format"]["const"]
        .as_str()
        .unwrap()
}

/// Each place and keyword where `value` fails the definition of its own
/// format, the definition the one file of a version 1; none where it
/// passes.
fn failures(value: &Value) -> Vec<(String, String)> {
    let at = definitions()
        .iter()
        .position(|definition| definition["properties"]["format"]["const"] == value["format"])
        .unwrap();
    let files = [("Record", DEFINITIONS[at])];
    let versions = [Version {
        number: 1,
        shared: None,
        files: &files,
    }];
    match check(&versions, "v1.Record", value) {
        Ok(()) => Vec::new(),
        Err(Refused::Failed { failures, .. }) => failures
            .into_iter()
            .map(|failure| (failure.at, failure.keyword))
            .collect(),
        Err(refused) => panic!("{refused}"),
    }
}

fn delivery() -> Value {
    json!({
        "format": DELIVERY,
        "key": "place/7f3a/end/2",
        "readers": ["planner", "reviewer"],
        "message": "construct ended:\nthe change is written.",
        "recorded_at": "2026-11-08T10:02:00-05:00",
        "expires_at": "2026-11-15T10:02:00-05:00"
    })
}

fn handover() -> Value {
    json!({
        "format": HANDOVER,
        "key": "place/7f3a/end/2",
        "reader": "planner",
        "by": "notice",
        "at": "2026-11-08T10:02:05-05:00"
    })
}

fn confirmation() -> Value {
    json!({
        "format": CONFIRMATION,
        "key": "place/7f3a/end/2",
        "reader": "planner",
        "at": "2026-11-08T10:40:12-05:00"
    })
}

fn known() -> Value {
    json!({"format": KNOWN, "reader": "planner", "known_at": "2026-11-08T10:40:12-05:00"})
}

/// `value` with `field` as `to`.
fn with(mut value: Value, field: &str, to: impl Into<Value>) -> Value {
    value[field] = to.into();
    value
}

/// Holds that `weir-delivery` refuses `value` naming `field`, and that its
/// definition refuses it there alone, by `keyword`.
fn refused_in_both(value: &Value, field: &str, keyword: &str) {
    assert_eq!(read(&value.to_string()).unwrap_err().field, field);
    assert_eq!(
        failures(value),
        [(format!("/{field}"), keyword.to_string())]
    );
}

#[test]
fn the_definition_of_a_delivery() {
    let definitions = definitions();
    let definition = definitions
        .iter()
        .find(|definition| format(definition) == "weir-delivery/3")
        .unwrap();
    let fields = [
        "format",
        "key",
        "readers",
        "message",
        "recorded_at",
        "expires_at",
    ];
    assert_eq!(definition["required"], json!(fields));
    assert_eq!(
        definition["properties"].as_object().unwrap().len(),
        fields.len()
    );
    assert_eq!(definition["additionalProperties"], json!(false));
    let message = &definition["properties"]["message"];
    assert_eq!(message["minLength"], json!(1));
    assert_eq!(message.get("maxLength"), None);
}

/// An object's names, in the order its text gives them.
struct Names(Vec<String>);

impl<'de> Deserialize<'de> for Names {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Names, D::Error> {
        struct InOrder;
        impl<'de> Visitor<'de> for InOrder {
            type Value = Names;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Names, A::Error> {
                let mut names = Vec::new();
                while let Some((name, _)) = map.next_entry::<String, IgnoredAny>()? {
                    names.push(name);
                }
                Ok(Names(names))
            }
        }
        deserializer.deserialize_map(InOrder)
    }
}

/// A definition's names of its fields, in the order its text gives them.
#[derive(serde::Deserialize)]
struct Fields {
    required: Vec<String>,
    properties: Names,
}

#[test]
fn each_definition_names_its_format() {
    let definitions = definitions();
    let formats: Vec<&str> = definitions.iter().map(format).collect();
    assert_eq!(
        formats,
        [
            "weir-delivery/3",
            "weir-handover/1",
            "weir-confirmation/3",
            "weir-known/1"
        ]
    );
    for (text, format) in DEFINITIONS.iter().zip(formats) {
        let fields: Fields = serde_json::from_str(text).unwrap();
        let named = fields_of(format).unwrap();
        assert_eq!(fields.required, named, "{format}");
        assert_eq!(fields.properties.0, named, "{format}");
    }
}

#[test]
fn each_record_spelled_passes_its_definition() {
    for value in [delivery(), handover(), confirmation(), known()] {
        let event: Event = read(&value.to_string()).unwrap();
        let spelled: Value = serde_json::from_str(&crate::json::write(&event)).unwrap();
        assert_eq!(spelled, value);
        assert_eq!(failures(&spelled), []);
    }
}

/// Any text, and texts of few characters, where a space, a tab or a line
/// break often stands at an end.
fn any_text() -> impl Strategy<Value = String> {
    prop_oneof![any::<String>(), "[ \t\r\na\u{85}\u{a0}\u{2028}]{0,4}"]
}

proptest! {
    #[test]
    fn one_line_in_both(text in any_text()) {
        for (field, read) in [
            ("key", Key::parse(&text).is_ok()),
            ("reader", Reader::parse(&text).is_ok()),
            ("by", Way::parse(&text).is_ok()),
        ] {
            let failed = failures(&with(handover(), field, text.as_str()));
            let expected = if read {
                Vec::new()
            } else {
                vec![(format!("/{field}"), "pattern".to_string())]
            };
            prop_assert_eq!(failed, expected, "{} {:?}", field, &text);
        }
    }
}

#[test]
fn a_time_with_no_offset_in_both() {
    let value = with(confirmation(), "at", "2026-11-08T10:40:12");
    refused_in_both(&value, "at", "format");
}

#[test]
fn an_empty_message_in_both() {
    refused_in_both(&with(delivery(), "message", ""), "message", "minLength");
}

#[test]
fn a_delivery_for_no_reader_in_both() {
    refused_in_both(
        &with(delivery(), "readers", json!([])),
        "readers",
        "minItems",
    );
}

#[test]
fn a_reader_named_twice_is_refused_by_the_read_alone() {
    let value = with(delivery(), "readers", json!(["planner", "planner"]));
    assert_eq!(read(&value.to_string()).unwrap_err().field, "readers");
    assert_eq!(failures(&value), []);
}

/// Whether `weir-delivery` reads a confirmation at `time`, and whether its
/// definition passes it.
fn both(time: &str) -> (bool, bool) {
    let value = with(confirmation(), "at", time);
    (
        read(&value.to_string()).is_ok(),
        failures(&value).is_empty(),
    )
}

#[test]
fn a_time_with_a_space_for_its_t_in_both() {
    let value = with(confirmation(), "at", "2026-11-08 10:40:12Z");
    refused_in_both(&value, "at", "format");
    for between in (0..=127).map(char::from) {
        let reads = matches!(between, 'T' | 't');
        let time = format!("2026-11-08{between}10:40:12Z");
        assert_eq!(both(&time), (reads, reads), "{time:?}");
    }
}

proptest! {
    #[test]
    fn a_time_in_both(
        time in "[0-9]{4}-[01][0-9]-[0-3][0-9][Tt ][0-2][0-9]:[0-5][0-9]:[0-5][0-9](\\.[0-9]{0,12})?([Zz]|[+-][0-2][0-9]:?[0-6][0-9])?"
    ) {
        let (reads, passes) = both(&time);
        prop_assert_eq!(reads, passes, "{}", time);
    }

    /// `date-time` passes a leap second at the end of any day in UTC, and
    /// `weir-delivery` reads one only where a month ends.
    #[test]
    fn a_leap_second_that_is_read_passes(
        time in "20[0-9]{2}-(06-30|12-31|11-08)T[012][0-9]:(59|29|44):60([Zz]|[+-][01][0-9]:(00|30|15))"
    ) {
        let (reads, passes) = both(&time);
        prop_assert!(passes || !reads, "{}", time);
    }
}

#[test]
fn a_leap_second_on_no_months_last_day() {
    assert_eq!(both("2026-12-31T23:59:60Z"), (true, true));
    assert_eq!(both("2026-11-08T23:59:60Z"), (false, true));
}
