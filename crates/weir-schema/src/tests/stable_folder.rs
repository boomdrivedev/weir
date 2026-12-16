//! Each carried version only grows since the stable release, and the
//! check names each kind of difference, and each growth, on a line of its
//! own (a-released-schema-version-only-grows,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
//! One table of cases (wrong-input-is-one-table-of-cases-for-each-input).

use super::{event, event_with};
use crate::stable::hold;
use crate::Tree;

/// The shared definitions of a version, as a file holds them, its
/// definition `text` of the type `kind`.
fn shared(kind: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": {"text": {"type": kind, "description": "a note's text"}}
    }))
    .unwrap()
}

/// `v1` with one event and its shared definitions, as `v0.1.0`, the stable
/// release before, holds it in most cases.
fn release() -> Tree {
    Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v1/shared.schema.json", shared("string"))
}

/// The lines of the changes and of the growths that the check gives.
type Said = (Vec<String>, Vec<String>);

#[test]
fn each_kind_of_difference() {
    let changed = event_with(|schema| schema["required"] = serde_json::json!([]));
    let archived = || release().file("v1/NoteArchived.schema.json", event("note.archive"));
    let cases: [(&str, Tree, Tree, &[&str], &[&str]); 7] = [
        ("Alike", release(), release(), &[], &[]),
        (
            "An event added",
            release(),
            archived(),
            &[],
            &["version 1 grew by the event v1.NoteArchived"],
        ),
        (
            "An event changed",
            release(),
            release().file("v1/NoteWritten.schema.json", changed),
            &["v1.NoteWritten: changed since the stable release v0.1.0"],
            &[],
        ),
        (
            "An event removed",
            archived(),
            release(),
            &["v1.NoteArchived: removed from version 1 since the stable release v0.1.0"],
            &[],
        ),
        (
            "The shared definitions changed",
            release(),
            release().file("v1/shared.schema.json", shared("integer")),
            &["the shared definitions of version 1: changed since the stable release v0.1.0"],
            &[],
        ),
        (
            "A file that is no event's added",
            release(),
            release().file("v1/notes.txt", "the notes' events\n"),
            &["v1/notes.txt: added to version 1 since the stable release v0.1.0"],
            &[],
        ),
        (
            "A carried version removed",
            release(),
            Tree::new().file("v2/NoteWritten.schema.json", event("note.write")),
            &["version 1: removed, though the stable release v0.1.0 carries it"],
            &[],
        ),
    ];
    let mut wrong = Vec::new();
    for (case, carried, now, changes, grown) in cases {
        let stable = hold(&now, &carried, "v0.1.0");
        let said: Said = (
            stable.changes.iter().map(ToString::to_string).collect(),
            stable.grown.iter().map(ToString::to_string).collect(),
        );
        if said.0 != changes || said.1 != grown {
            wrong.push(format!(
                "{case}: {said:#?}, not {changes:#?} and {grown:#?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
