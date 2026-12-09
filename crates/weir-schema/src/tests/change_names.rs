//! Each difference names its file in the terms of the schema, and the
//! differences come in the order of their versions, then of their files,
//! a version's shared definitions first
//! (weir-schema-holds-each-released-version-to-its-first-release-tag-through-git).

use super::{event, lines, release};
use crate::released::hold;
use crate::Tree;

#[test]
fn differences_in_order() {
    let first = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v1/shared.schema.json", "{}")
        .file("v1/notes.txt", "notes");
    let later = first
        .clone()
        .file("v2/NoteArchived.schema.json", event("note.archive"));
    let now = later
        .clone()
        .file("v1/shared.schema.json", r#"{"$defs":{}}"#)
        .file("v1/notes.txt", "notes, changed")
        .file("v2/NoteWritten.schema.json", event("note.write"));
    let released = hold(&now, &[release("v0.3.0", later), release("v0.1.0", first)]);
    assert_eq!(
        lines(&released),
        [
            "the shared definitions of version 1: changed since v0.1.0, the first release that carries it",
            "v1/notes.txt: changed in version 1 since v0.1.0, the first release that carries it",
            "v2.NoteWritten: added to version 2 since v0.3.0, the first release that carries it",
        ]
    );
}
