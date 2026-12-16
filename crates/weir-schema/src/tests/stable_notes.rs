//! A schema's notes can change: each description, example and comment is
//! taken out of an event's file and of the shared definitions, at the root
//! and beneath it, before the check compares them, and no property or
//! definition is taken out by its name
//! (a-released-schema-version-only-grows,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
//! One table of the notes a change of which passes or fails
//! (wrong-input-is-one-table-of-cases-for-each-input).

use serde_json::{json, Value};

use super::event_with;
use crate::stable::hold;
use crate::Tree;

/// The event `NoteWritten` as `v0.1.0` held it, noted at its root, in its
/// property `text`, and beneath its property `labels`, but for what
/// `change` does to it.
fn written(change: impl FnOnce(&mut Value)) -> Vec<u8> {
    event_with(|schema| {
        schema["description"] = json!("a note written");
        schema["properties"]["text"]["examples"] = json!(["a note"]);
        schema["properties"]["text"]["$comment"] = json!("kept short");
        schema["properties"]["labels"] = json!({
            "type": "object",
            "additionalProperties": {
                "type": "array",
                "items": {
                    "oneOf": [
                        {"type": "string", "description": "a label"},
                        {"type": "integer"}
                    ]
                }
            }
        });
        change(schema);
    })
}

/// The shared definitions of a version, their definition `text` described
/// as `description`.
fn shared(description: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": {"text": {"type": "string", "description": description}}
    }))
    .unwrap()
}

/// `v1` as `v0.1.0`, the stable release before, holds it: one event and
/// its shared definitions.
fn release() -> Tree {
    Tree::new()
        .file("v1/NoteWritten.schema.json", written(|_| {}))
        .file("v1/shared.schema.json", shared("a note's text"))
}

#[test]
fn each_note_that_can_change() {
    let changed = "v1.NoteWritten: changed since the stable release v0.1.0";
    let cases: [(&str, Tree, Tree, &[&str]); 6] = [
        (
            "A description changed",
            release(),
            release().file(
                "v1/NoteWritten.schema.json",
                written(|schema| schema["description"] = json!("a note, written")),
            ),
            &[],
        ),
        (
            "A property's example and comment changed",
            release(),
            release().file(
                "v1/NoteWritten.schema.json",
                written(|schema| {
                    schema["properties"]["text"]["examples"] = json!(["a note", "another"]);
                    schema["properties"]["text"]["$comment"] = json!("the note's body");
                }),
            ),
            &[],
        ),
        (
            "A shared definition's description changed",
            release(),
            release().file("v1/shared.schema.json", shared("the text of a note")),
            &[],
        ),
        (
            "A note beneath a property's values, items and variants changed",
            release(),
            release().file(
                "v1/NoteWritten.schema.json",
                written(|schema| {
                    let labels = &mut schema["properties"]["labels"];
                    labels["additionalProperties"]["items"]["oneOf"][0]["description"] =
                        json!("a label's name");
                    labels["additionalProperties"]["items"]["oneOf"][1]["$comment"] =
                        json!("a label's number");
                }),
            ),
            &[],
        ),
        (
            "A property named as a note removed",
            release().file(
                "v1/NoteWritten.schema.json",
                written(|schema| schema["properties"]["description"] = json!({"type": "string"})),
            ),
            release(),
            &[changed],
        ),
        (
            "A title changed",
            release(),
            release().file(
                "v1/NoteWritten.schema.json",
                written(|schema| schema["title"] = json!("Note written")),
            ),
            &[changed],
        ),
    ];
    let mut wrong = Vec::new();
    for (case, carried, now, changes) in cases {
        let stable = hold(&now, &carried, "v0.1.0");
        let said: Vec<String> = stable.changes.iter().map(ToString::to_string).collect();
        if said != changes || !stable.grown.is_empty() {
            wrong.push(format!(
                "{case}: {said:#?} and {:#?}, not {changes:#?} and no growth",
                stable.grown
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
