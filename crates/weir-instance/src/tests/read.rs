//! The read of a value past the properties that its file lacks, over a
//! small schema written here: version 1, whose `NoteWritten` holds a list
//! of objects, a map of objects, a shared definition that is an object and
//! refers to another, and a union with a tag.

use proptest::prelude::*;
use serde_json::{json, Value};

use crate::{check, read, Failure, Refused, Version};

const SHARED: &str = r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "address": {
      "type": "object",
      "additionalProperties": false,
      "required": ["city"],
      "properties": { "city": { "type": "string" } }
    },
    "person": {
      "type": "object",
      "additionalProperties": false,
      "required": ["name", "address"],
      "properties": {
        "name": { "type": "string" },
        "address": { "$ref": "#/$defs/address" }
      }
    },
    "body": {
      "oneOf": [
        {
          "type": "object",
          "additionalProperties": false,
          "required": ["kind", "text"],
          "properties": { "kind": { "const": "plain" }, "text": { "type": "string" } }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": ["kind", "url"],
          "properties": { "kind": { "const": "link" }, "url": { "type": "string" } }
        }
      ]
    }
  }
}"##;

const NOTE_WRITTEN: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "additionalProperties": false,
  "required": ["title", "links", "labels", "author", "body"],
  "properties": {
    "title": { "type": "string", "maxLength": 12 },
    "links": {
      "type": "array",
      "items": {
        "type": "object",
        "additionalProperties": false,
        "required": ["to"],
        "properties": { "to": { "type": "string" } }
      }
    },
    "labels": {
      "type": "object",
      "additionalProperties": {
        "type": "object",
        "additionalProperties": false,
        "required": ["shade"],
        "properties": { "shade": { "type": "string" } }
      }
    },
    "author": { "$ref": "shared.schema.json#/$defs/person" },
    "body": { "$ref": "shared.schema.json#/$defs/body" }
  }
}"#;

/// The test's schema: version 1 alone.
pub(super) const NOTES: &[Version<'static>] = &[Version {
    number: 1,
    shared: Some(SHARED),
    files: &[("NoteWritten", NOTE_WRITTEN)],
}];

/// Each property that the schema names, in any of its objects.
const NAMED: [&str; 13] = [
    "title", "links", "labels", "author", "body", "to", "shade", "name", "address", "city", "kind",
    "text", "url",
];

/// A value that the file takes, with an object in its list and in its map.
pub(super) fn written() -> Value {
    json!({
        "title": "Groceries",
        "links": [{ "to": "shop" }],
        "labels": { "list": { "shade": "dark" } },
        "author": { "name": "Ada", "address": { "city": "London" } },
        "body": { "kind": "plain", "text": "Milk." }
    })
}

/// `value` with the property `name` of the object at `at` set to `held`.
pub(super) fn with(mut value: Value, at: &str, name: &str, held: Value) -> Value {
    value.pointer_mut(at).expect("an object")[name] = held;
    value
}

/// A refusal by the file of `v1.NoteWritten` of the one place and keyword.
pub(super) fn failed(at: &str, keyword: &str) -> Refused {
    Refused::Failed {
        name: "v1.NoteWritten".to_string(),
        failures: vec![Failure {
            at: at.to_string(),
            keyword: keyword.to_string(),
        }],
    }
}

#[test]
fn a_property_of_the_event() {
    let given = with(written(), "", "colour", json!("red"));
    assert_eq!(read(NOTES, "v1.NoteWritten", given), Ok(written()));
}

#[test]
fn a_property_inside_a_list_a_map_a_shared_definition_and_a_union() {
    let places = [
        "/links/0",
        "/labels/list",
        "/author",
        "/author/address",
        "/body",
    ];
    let given = places.iter().fold(written(), |value, at| {
        with(value, at, "colour", json!({ "deep": ["red"] }))
    });
    assert_eq!(read(NOTES, "v1.NoteWritten", given), Ok(written()));
}

#[test]
fn the_rest_refused() {
    let given = with(written(), "", "colour", json!("red"));
    let given = with(given, "", "title", json!("a title too long to take"));
    assert_eq!(
        read(NOTES, "v1.NoteWritten", given),
        Err(failed("/title", "maxLength"))
    );
}

#[test]
fn a_unions_object_that_the_file_does_not_name() {
    let given = with(
        written(),
        "",
        "body",
        json!({ "kind": "audio", "text": "Hum.", "colour": "red" }),
    );
    let refused = check(NOTES, "v1.NoteWritten", &given).unwrap_err();
    assert_eq!(refused, failed("/body", "oneOf"));
    assert_eq!(read(NOTES, "v1.NoteWritten", given), Err(refused));
}

#[test]
fn a_read_of_a_name_of_no_file() {
    let refused = read(NOTES, "v9.NoteWritten", written()).unwrap_err();
    assert_eq!(
        refused,
        Refused::Unknown {
            name: "v9.NoteWritten".to_string(),
        }
    );
    assert_eq!(refused.to_string(), "the schema holds no `v9.NoteWritten`");
}

/// Any value that the file takes: a list of any length, a map of any keys
/// and either object of the union.
pub(super) fn taken() -> impl Strategy<Value = Value> {
    let body = prop_oneof![
        any::<String>().prop_map(|text| json!({ "kind": "plain", "text": text })),
        any::<String>().prop_map(|url| json!({ "kind": "link", "url": url })),
    ];
    (
        prop::collection::vec(any::<String>(), 0..4),
        prop::collection::btree_map(any::<String>(), any::<String>(), 0..4),
        body,
    )
        .prop_map(|(links, labels, body)| {
            let mut value = written();
            value["links"] = links.into_iter().map(|to| json!({ "to": to })).collect();
            value["labels"] = Value::Object(
                labels
                    .into_iter()
                    .map(|(key, shade)| (key, json!({ "shade": shade })))
                    .collect(),
            );
            value["body"] = body;
            value
        })
}

/// Any JSON a property may hold, objects and lists among it.
pub(super) fn held() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        any::<String>().prop_map(Value::from),
    ];
    leaf.prop_recursive(2, 8, 3, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..3).prop_map(Value::from),
            prop::collection::btree_map(any::<String>(), inner, 0..3)
                .prop_map(|members| Value::Object(members.into_iter().collect())),
        ]
    })
}

/// Any name that the schema lacks.
pub(super) fn unnamed() -> impl Strategy<Value = String> {
    prop_oneof![any::<String>(), "[a-z]{1,8}"].prop_filter("a name that the schema holds", |name| {
        !NAMED.contains(&name.as_str())
    })
}

/// The place of each closed object of `value`, which the file takes.
pub(super) fn closed(value: &Value) -> Vec<String> {
    let links = value["links"].as_array().expect("a list").len();
    let labels = value["labels"].as_object().expect("a map").keys();
    ["", "/author", "/author/address", "/body"]
        .map(str::to_string)
        .into_iter()
        .chain((0..links).map(|at| format!("/links/{at}")))
        .chain(labels.map(|key| format!("/labels/{}", key.replace('~', "~0").replace('/', "~1"))))
        .collect()
}

proptest! {
    // Any properties that the schema lacks, in any of the closed objects of
    // any value that the file takes
    // (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn any_properties_that_the_file_lacks(
        value in taken(),
        put in prop::collection::vec((any::<prop::sample::Index>(), unnamed(), held()), 0..8),
    ) {
        prop_assert_eq!(check(NOTES, "v1.NoteWritten", &value), Ok(()));
        let places = closed(&value);
        let given = put.into_iter().fold(value.clone(), |given, (place, name, held)| {
            with(given, place.get(&places), &name, held)
        });
        prop_assert_eq!(read(NOTES, "v1.NoteWritten", given), Ok(value));
    }
}
