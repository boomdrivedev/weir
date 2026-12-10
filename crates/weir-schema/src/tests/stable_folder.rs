//! Each carried version keeps the stable release's folder, file for file
//! and byte for byte, and the check names each kind of difference on a
//! line of its own (a-released-schema-version-never-changes,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
//! One table of cases (wrong-input-is-one-table-of-cases-for-each-input).

use super::{event, event_with};
use crate::stable::hold;
use crate::Tree;

/// The shared definitions of a version, as a file holds them.
fn shared(text: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": {"text": {"type": "string", "description": text}}
    }))
    .unwrap()
}

/// `v1` with one event and its shared definitions, as `v0.1.0`, the stable
/// release before, holds it in most cases.
fn release() -> Tree {
    Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v1/shared.schema.json", shared("a note's text"))
}

#[test]
fn each_kind_of_difference() {
    let changed = event_with(|schema| schema["required"] = serde_json::json!([]));
    let archived = || release().file("v1/NoteArchived.schema.json", event("note.archive"));
    let cases: [(&str, Tree, Tree, &[&str]); 6] = [
        ("Alike", release(), release(), &[]),
        (
            "An event changed",
            release(),
            release().file("v1/NoteWritten.schema.json", changed),
            &["v1.NoteWritten: changed since the stable release v0.1.0"],
        ),
        (
            "An event added",
            release(),
            archived(),
            &["v1.NoteArchived: added to version 1 since the stable release v0.1.0"],
        ),
        (
            "An event removed",
            archived(),
            release(),
            &["v1.NoteArchived: removed from version 1 since the stable release v0.1.0"],
        ),
        (
            "The shared definitions changed",
            release(),
            release().file("v1/shared.schema.json", shared("the text of a note")),
            &["the shared definitions of version 1: changed since the stable release v0.1.0"],
        ),
        (
            "A carried version removed",
            release(),
            Tree::new().file("v2/NoteWritten.schema.json", event("note.write")),
            &["version 1: removed, though the stable release v0.1.0 carries it"],
        ),
    ];
    let mut wrong = Vec::new();
    for (case, carried, now, expected) in cases {
        let lines: Vec<String> = hold(&now, &carried, "v0.1.0")
            .changes
            .iter()
            .map(ToString::to_string)
            .collect();
        if lines != expected {
            wrong.push(format!("{case}: {lines:#?}, not {expected:#?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
