//! A schema is checked whole: every refusal is given at once, each naming
//! its file and its place.

use serde_json::json;

use super::{event_with, refused};
use crate::Tree;

#[test]
fn two_refusals_in_two_files() {
    let tree = Tree::new()
        .file(
            "v1/NoteArchived.schema.json",
            event_with(|schema| {
                schema.as_object_mut().unwrap().remove("x-permission");
            }),
        )
        .file(
            "v1/NoteWritten.schema.json",
            event_with(|schema| {
                schema["properties"]["body"] = json!({
                    "type": "object",
                    "properties": {"text": {"type": "string"}}
                });
            }),
        );
    let refusals = refused(&tree);
    let places: Vec<(&str, &str)> = refusals
        .iter()
        .map(|refusal| (refusal.file.as_str(), refusal.pointer.as_str()))
        .collect();
    assert_eq!(
        places,
        [
            ("v1/NoteArchived.schema.json", "/x-permission"),
            ("v1/NoteWritten.schema.json", "/properties/body"),
        ]
    );
}

#[test]
fn refusals_across_versions_in_the_order_of_their_files() {
    let tree = Tree::new()
        .file(
            "v2/NoteWritten.schema.json",
            event_with(|schema| schema["$schema"] = json!("draft-07")),
        )
        .file("v1/NoteWritten.schema.json", event_with(|_| {}))
        .file("v1/notes.txt", "notes")
        .file("README", "a schema");
    let refusals = refused(&tree);
    let files: Vec<&str> = refusals
        .iter()
        .map(|refusal| refusal.file.as_str())
        .collect();
    assert_eq!(
        files,
        ["README", "v1/notes.txt", "v2/NoteWritten.schema.json"]
    );
}
