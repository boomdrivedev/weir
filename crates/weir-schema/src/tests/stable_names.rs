//! Each difference names its file in the terms of the schema and the
//! stable release before as its caller gave it, and the differences come
//! in the order of their versions' numbers, then of their files' names
//! (a-released-schema-version-only-grows,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).

use super::{event, event_with};
use crate::stable::hold;
use crate::Tree;

#[test]
fn differences_in_order() {
    let carried = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v1/shared.schema.json", r#"{"$defs": {"text": {}}}"#)
        .file("v1/notes.txt", "the notes' events\n")
        .file("v2/NoteWritten.schema.json", event("note.write"));
    let now = carried
        .clone()
        .file(
            "v2/NoteWritten.schema.json",
            event_with(|schema| schema["required"] = serde_json::json!([])),
        )
        .file(
            "v1/shared.schema.json",
            r#"{"$defs": {"text": {"type": "string"}}}"#,
        )
        .file("v1/notes.txt", "the notes' events, changed\n");
    let lines: Vec<String> = hold(&now, &carried, "v0.3.0")
        .changes
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        lines,
        [
            "the shared definitions of version 1: changed since the stable release v0.3.0",
            "v1/notes.txt: changed since the stable release v0.3.0",
            "v2.NoteWritten: changed since the stable release v0.3.0",
        ]
    );
}
