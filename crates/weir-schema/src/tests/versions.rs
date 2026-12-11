//! A store's schema is a folder of version folders, and at most the
//! marks of a published schema beside them
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version).

use super::{accepted, event, names, refused};
use crate::Tree;

#[test]
fn two_versions() {
    let tree = Tree::new()
        .file("v2/NoteWritten.schema.json", event("note.write"))
        .file("v1/NoteWritten.schema.json", event("note.write"));
    let numbers: Vec<u32> = accepted(&tree)
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(numbers, [1, 2]);
}

#[test]
fn root_two_versions_and_their_marks() {
    let tree = Tree::new()
        .file("v2/NoteWritten.schema.json", event("note.write"))
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file(
            "marks.json",
            r#"[{"version": 1, "mark": "stable"}, {"version": 2, "mark": "beta"}]"#,
        );
    let numbers: Vec<u32> = accepted(&tree)
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(numbers, [1, 2]);
}

#[test]
fn root_marks_in_a_folder() {
    let tree = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .folder("marks.json");
    let refusals = refused(&tree);
    assert!(names(&refusals, "marks.json", ""), "{refusals:#?}");
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
}

#[test]
fn root_marks_and_no_version() {
    let refusals = refused(&Tree::new().file("marks.json", "[]"));
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
    assert_eq!(refusals[0].file, ".");
    assert!(
        refusals[0].reason.contains("holds no version"),
        "{refusals:#?}"
    );
}

#[test]
fn versions_read_in_the_order_of_their_numbers() {
    let tree = Tree::new()
        .file("v10/NoteWritten.schema.json", event("note.write"))
        .file("v9/NoteWritten.schema.json", event("note.write"));
    let numbers: Vec<u32> = accepted(&tree)
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(numbers, [9, 10]);
}

#[test]
fn an_entry_that_is_no_version() {
    let tree = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("notes.txt", "notes");
    let refusals = refused(&tree);
    assert!(names(&refusals, "notes.txt", ""), "{refusals:#?}");
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
}

#[test]
fn a_version_with_a_leading_zero() {
    let tree = Tree::new().file("v01/NoteWritten.schema.json", event("note.write"));
    let refusals = refused(&tree);
    assert!(names(&refusals, "v01", ""), "{refusals:#?}");
}

#[test]
fn a_version_from_zero() {
    let tree = Tree::new().file("v0/NoteWritten.schema.json", event("note.write"));
    assert!(names(&refused(&tree), "v0", ""));
}

#[test]
fn a_version_that_is_a_file() {
    let tree = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v2", "{}");
    assert!(names(&refused(&tree), "v2", ""));
}

#[test]
fn no_version() {
    let refusals = refused(&Tree::new());
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
    assert_eq!(refusals[0].file, ".");
    assert!(
        refusals[0].reason.contains("holds no version"),
        "{refusals:#?}"
    );
}

#[test]
fn a_folder_that_cannot_be_read_is_named() {
    let missing = std::path::Path::new("a-folder-that-is-not-there");
    let error = crate::read_schema(missing).unwrap_err();
    assert_eq!(error.path, missing);
    assert!(error.to_string().contains("a-folder-that-is-not-there"));
}
