//! A version's first release is the first, in the releases' order, that
//! holds its folder, and no version that no release holds is compared
//! (a-released-schema-version-never-changes).

use super::{compared, event, lines, release};
use crate::released::hold;
use crate::Tree;

#[test]
fn a_version_first_carried_by_a_later_release() {
    let first = Tree::new().file("v1/NoteWritten.schema.json", event("note.write"));
    let later = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.archive"))
        .file("v2/NoteArchived.schema.json", event("note.archive"));
    let now = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v2/NoteArchived.schema.json", event("note.archive"));
    let releases = [release("v0.3.0", later), release("v0.1.0", first)];
    let released = hold(&now, &releases);
    assert_eq!(compared(&released), [(1, "v0.1.0"), (2, "v0.3.0")]);
    assert_eq!(lines(&released), Vec::<String>::new());
}

#[test]
fn a_version_that_no_release_carries() {
    let released_tree = Tree::new().file("v1/NoteWritten.schema.json", event("note.write"));
    let now = released_tree
        .clone()
        .file("v3/NoteWritten.schema.json", event("note.archive"))
        .file("v3/NoteArchived.schema.json", event("note.archive"));
    let released = hold(&now, &[release("v0.1.0", released_tree)]);
    assert_eq!(lines(&released), Vec::<String>::new());
    assert_eq!(compared(&released), [(1, "v0.1.0")]);
}
