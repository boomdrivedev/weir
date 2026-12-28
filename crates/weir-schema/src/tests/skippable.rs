//! An event is critical unless its file marks it skippable, by
//! `x-skippable: true` at its root alone
//! (each-event-is-critical-unless-its-schema-marks-it-skippable).

use serde_json::{json, Value};

use super::{accepted, event, event_with, names, refused};
use crate::{Refusal, Tree};

const FILE: &str = "v1/NoteWritten.schema.json";

/// An event's file that holds `x-skippable` as `mark` at its root.
fn marked(mark: Value) -> Vec<u8> {
    event_with(|schema| schema["x-skippable"] = mark)
}

/// Each event of a schema, by its name, with whether it is skippable.
fn read(tree: &Tree) -> Vec<(String, bool)> {
    accepted(tree)
        .versions
        .iter()
        .flat_map(|version| &version.events)
        .map(|event| (event.event_name(), event.skippable))
        .collect()
}

/// Whether one refusal names `file` at `pointer` and the keyword
/// `x-skippable`.
fn names_the_mark(refusals: &[Refusal], file: &str, pointer: &str) -> bool {
    refusals.iter().any(|refusal| {
        refusal.file == file
            && refusal.pointer == pointer
            && refusal.reason.contains("`x-skippable`")
    })
}

#[test]
fn an_event_marked_skippable() {
    let tree = Tree::new().file("v1/NoteArchived.schema.json", marked(json!(true)));
    assert_eq!(read(&tree), [("v1.NoteArchived".to_string(), true)]);
}

#[test]
fn an_event_with_no_mark() {
    let tree = Tree::new().file(FILE, event("note.write"));
    assert_eq!(read(&tree), [("v1.NoteWritten".to_string(), false)]);
}

#[test]
fn a_mark_that_is_not_true() {
    for mark in [json!(false), json!("true"), json!(1), json!(null)] {
        let refusals = refused(&Tree::new().file(FILE, marked(mark.clone())));
        assert!(
            names(&refusals, FILE, "/x-skippable"),
            "{mark}: {refusals:#?}"
        );
        assert_eq!(refusals.len(), 1, "{mark}: {refusals:#?}");
    }
}

#[test]
fn one_name_marked_in_one_version_alone() {
    let tree = Tree::new()
        .file(FILE, event("note.write"))
        .file("v2/NoteWritten.schema.json", marked(json!(true)));
    assert_eq!(
        read(&tree),
        [
            ("v1.NoteWritten".to_string(), false),
            ("v2.NoteWritten".to_string(), true)
        ]
    );
}

#[test]
fn a_mark_beneath_the_root() {
    let tree = Tree::new().file(
        FILE,
        event_with(|schema| {
            schema["properties"]["body"] = json!({"type": "string", "x-skippable": true});
        }),
    );
    let refusals = refused(&tree);
    assert!(
        names_the_mark(&refusals, FILE, "/properties/body"),
        "{refusals:#?}"
    );
}

#[test]
fn a_mark_in_the_shared_definitions() {
    let shared = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "x-skippable": true,
        "$defs": {"note_id": {"type": "string"}}
    });
    let tree = Tree::new()
        .file(FILE, event("note.write"))
        .file("v1/shared.schema.json", shared.to_string());
    let refusals = refused(&tree);
    assert!(
        names_the_mark(&refusals, "v1/shared.schema.json", ""),
        "{refusals:#?}"
    );
}
