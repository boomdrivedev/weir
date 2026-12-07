//! Each event names the one permission it needs
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

use serde_json::json;

use super::{accepted, event, names, refused};
use crate::Tree;

fn without_permission() -> Vec<u8> {
    serde_json::to_vec(&json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "additionalProperties": false,
        "properties": {}
    }))
    .unwrap()
}

#[test]
fn a_permission() {
    let tree = Tree::new().file("v1/NoteWritten.schema.json", event("note.write"));
    assert_eq!(
        accepted(&tree).versions[0].events[0].permission.as_deref(),
        Some("note.write")
    );
}

#[test]
fn a_permission_of_one_word_or_several() {
    for permission in ["notes", "note.write", "fw.map.edit", "note-2.re-write"] {
        let tree = Tree::new().file("v1/NoteWritten.schema.json", event(permission));
        assert_eq!(
            accepted(&tree).versions[0].events[0].permission.as_deref(),
            Some(permission)
        );
    }
}

#[test]
fn no_permission() {
    let tree = Tree::new().file("v1/NoteWritten.schema.json", without_permission());
    let refusals = refused(&tree);
    assert!(
        names(&refusals, "v1/NoteWritten.schema.json", "/x-permission"),
        "{refusals:#?}"
    );
}

#[test]
fn a_permission_that_is_no_name() {
    for permission in [
        "Note Write",
        "note..write",
        "note.",
        "2note",
        "note.-write",
        "",
    ] {
        let tree = Tree::new().file("v1/NoteWritten.schema.json", event(permission));
        let refusals = refused(&tree);
        assert!(
            names(&refusals, "v1/NoteWritten.schema.json", "/x-permission"),
            "{permission}: {refusals:#?}"
        );
    }
}

#[test]
fn a_permission_that_is_no_text() {
    let mut schema: serde_json::Value = serde_json::from_slice(&event("note.write")).unwrap();
    schema["x-permission"] = json!(["note.write"]);
    let tree = Tree::new().file(
        "v1/NoteWritten.schema.json",
        serde_json::to_vec(&schema).unwrap(),
    );
    assert!(names(
        &refused(&tree),
        "v1/NoteWritten.schema.json",
        "/x-permission"
    ));
}

#[test]
fn a_file_that_is_not_json() {
    let tree = Tree::new().file("v1/NoteWritten.schema.json", "{");
    assert!(names(&refused(&tree), "v1/NoteWritten.schema.json", ""));
}
