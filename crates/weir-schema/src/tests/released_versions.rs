//! The check gives each version that a release holds with its first
//! release, so that its caller can say what it held the schema's folder to
//! (weir-schema-holds-each-released-version-to-its-first-release-tag-through-git).

use super::{compared, event, release};
use crate::released::hold;
use crate::Tree;

#[test]
fn the_versions_compared() {
    let first = Tree::new().file("v1/NoteWritten.schema.json", event("note.write"));
    let later = first
        .clone()
        .file("v2/NoteArchived.schema.json", event("note.archive"));
    let now = later
        .clone()
        .file("v3/NoteWritten.schema.json", event("note.write"));
    let released = hold(&now, &[release("v0.3.0", later), release("v0.1.0", first)]);
    assert_eq!(compared(&released), [(1, "v0.1.0"), (2, "v0.3.0")]);
}
