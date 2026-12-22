//! The check of a value against its version, over a small schema written
//! here: version 1, whose `NoteWritten` reads its `id` from the version's
//! shared definitions, limits its `title` and gives its `written_at` a
//! format, and version 2, whose own `note_id` has another pattern.

use serde_json::{json, Value};

use crate::{check, Failure, Refused, Version};

const V1_SHARED: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "note_id": { "type": "string", "pattern": "^note-[0-9a-f]{8}$" }
  }
}"#;

const V1_NOTE_WRITTEN: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "additionalProperties": false,
  "required": ["id", "title", "written_at"],
  "properties": {
    "id": { "$ref": "shared.schema.json#/$defs/note_id" },
    "title": { "type": "string", "maxLength": 12 },
    "written_at": { "type": "string", "format": "date-time" }
  }
}"#;

const V2_SHARED: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "note_id": { "type": "string", "pattern": "^n2-[0-9]{4}$" }
  }
}"#;

const V2_NOTE_WRITTEN: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "additionalProperties": false,
  "required": ["id"],
  "properties": {
    "id": { "$ref": "shared.schema.json#/$defs/note_id" }
  }
}"#;

/// The test's schema: versions 1 and 2.
const NOTES: &[Version<'static>] = &[
    Version {
        number: 1,
        shared: Some(V1_SHARED),
        files: &[("NoteWritten", V1_NOTE_WRITTEN)],
    },
    Version {
        number: 2,
        shared: Some(V2_SHARED),
        files: &[("NoteWritten", V2_NOTE_WRITTEN)],
    },
];

/// A schema whose version 1 `NoteWritten` is not JSON.
const BROKEN: &[Version<'static>] = &[Version {
    number: 1,
    shared: None,
    files: &[("NoteWritten", "{ \"type\": ")],
}];

/// A value that version 1's `NoteWritten` takes.
fn written() -> Value {
    json!({
        "id": "note-0a1b2c3d",
        "title": "Groceries",
        "written_at": "2026-11-30T09:15:00Z"
    })
}

/// `written()` with `changes` set over it.
fn written_with(changes: Value) -> Value {
    let mut value = written();
    for (key, part) in changes.as_object().unwrap() {
        value[key] = part.clone();
    }
    value
}

/// A refusal by the file of `name`, of each place and keyword.
fn failed(name: &str, failures: &[(&str, &str)]) -> Refused {
    Refused::Failed {
        name: name.to_string(),
        failures: failures
            .iter()
            .map(|(at, keyword)| Failure {
                at: (*at).to_string(),
                keyword: (*keyword).to_string(),
            })
            .collect(),
    }
}

#[test]
fn a_value_the_file_takes() {
    assert_eq!(check(NOTES, "v1.NoteWritten", &written()), Ok(()));
}

#[test]
fn the_values_refused() {
    let cases: Vec<(&str, &[Version<'static>], &str, Value, Refused)> = vec![
        (
            "A text past its length",
            NOTES,
            "v1.NoteWritten",
            written_with(json!({"title": "a title too long to take"})),
            failed("v1.NoteWritten", &[("/title", "maxLength")]),
        ),
        (
            "A version the schema does not hold",
            NOTES,
            "v9.NoteWritten",
            written(),
            Refused::Unknown {
                name: "v9.NoteWritten".to_string(),
            },
        ),
        (
            "A value past a shared definition's pattern",
            NOTES,
            "v1.NoteWritten",
            written_with(json!({"id": "note-XYZ"})),
            failed("v1.NoteWritten", &[("/id", "pattern")]),
        ),
        (
            "Two versions with one definition's name",
            NOTES,
            "v2.NoteWritten",
            json!({"id": "note-0a1b2c3d"}),
            failed("v2.NoteWritten", &[("/id", "pattern")]),
        ),
        (
            "A date that is no date",
            NOTES,
            "v1.NoteWritten",
            written_with(json!({"written_at": "soon"})),
            failed("v1.NoteWritten", &[("/written_at", "format")]),
        ),
        (
            "Two failures",
            NOTES,
            "v1.NoteWritten",
            written_with(json!({"title": "a title too long to take", "written_at": "soon"})),
            failed(
                "v1.NoteWritten",
                &[("/title", "maxLength"), ("/written_at", "format")],
            ),
        ),
        (
            "A file that is not JSON",
            BROKEN,
            "v1.NoteWritten",
            written(),
            Refused::Unbuilt {
                name: "v1.NoteWritten".to_string(),
                why: "its file: EOF while parsing a value at line 1 column 10".to_string(),
            },
        ),
    ];
    for (scenario, versions, name, value, expected) in cases {
        assert_eq!(check(versions, name, &value), Err(expected), "{scenario}");
    }
    assert_eq!(
        check(BROKEN, "v1.NoteWritten", &written())
            .unwrap_err()
            .to_string(),
        "the schema of `v1.NoteWritten` does not build: \
         its file: EOF while parsing a value at line 1 column 10",
        "A file that is not JSON, in words"
    );
}

#[test]
fn the_values_text_kept_out() {
    let value = written_with(json!({"title": "bds1.secret that runs long"}));
    let refused = check(NOTES, "v1.NoteWritten", &value).unwrap_err();
    assert_eq!(
        refused,
        failed("v1.NoteWritten", &[("/title", "maxLength")])
    );
    let text = refused.to_string();
    let debug = format!("{refused:?}");
    assert!(!text.contains("secret"), "{text}");
    assert!(!debug.contains("secret"), "{debug}");
}

#[test]
fn a_property_that_the_file_lacks_checked() {
    let value = written_with(json!({"colour": "red"}));
    let refused = check(NOTES, "v1.NoteWritten", &value).unwrap_err();
    assert_eq!(
        refused,
        failed("v1.NoteWritten", &[("", "additionalProperties")])
    );
    let text = refused.to_string();
    let debug = format!("{refused:?}");
    assert!(!text.contains("colour"), "{text}");
    assert!(!debug.contains("colour"), "{debug}");
}

#[test]
fn one_value_checked_twice() {
    let value = written_with(json!({"written_at": "soon"}));
    let first = check(NOTES, "v1.NoteWritten", &value);
    let second = check(NOTES, "v1.NoteWritten", &value);
    assert!(first.is_err());
    assert_eq!(first, second);
}
