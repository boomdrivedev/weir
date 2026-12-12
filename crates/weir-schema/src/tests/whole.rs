//! A schema is checked whole: every refusal is given at once, each naming
//! its file and its place.

use serde_json::json;

use super::{event_with, refused};
use crate::{generate, Failure, Form, Outputs, Tree};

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

#[test]
fn a_refused_mark_beside_a_refused_event() {
    let event = event_with(|schema| {
        schema.as_object_mut().unwrap().remove("x-permission");
    });
    let marks = r#"[{"version": 1, "mark": "stable"}, {"version": 2, "mark": "beta"}]"#;
    let tree = Tree::new()
        .file("v1/NoteWritten.schema.json", event.clone())
        .file("marks.json", marks);
    let refusals = refused(&tree);
    let places: Vec<(&str, &str)> = refusals
        .iter()
        .map(|refusal| (refusal.file.as_str(), refusal.pointer.as_str()))
        .collect();
    assert_eq!(
        places,
        [
            ("marks.json", "/1/version"),
            ("v1/NoteWritten.schema.json", "/x-permission"),
        ]
    );

    // The generator, given the same folder, gives the same refusals and
    // writes nothing.
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    std::fs::create_dir_all(schema.join("v1")).unwrap();
    std::fs::write(schema.join("v1/NoteWritten.schema.json"), event).unwrap();
    std::fs::write(schema.join("marks.json"), marks).unwrap();
    let rust = scratch.path().join("rust");
    let outputs = Outputs {
        form: Form::Store,
        rust: Some(&rust),
        typescript: None,
    };
    match generate(&schema, &outputs) {
        Err(Failure::Refused(given)) => assert_eq!(given, refusals),
        other => panic!("not refused: {other:?}"),
    }
    assert!(!rust.exists());
}
