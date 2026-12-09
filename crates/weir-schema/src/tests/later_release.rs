//! A later release does not move a version's line: a version is held to
//! its first release alone, whatever a later release holds
//! (a-released-schema-version-never-changes).

use super::{event, lines, release};
use crate::released::{hold, Release};
use crate::Tree;

/// `v1` as `v0.1.0` held it, and as `v0.2.0` held it with
/// `NoteWritten.schema.json` changed.
fn first_and_later() -> (Tree, Tree) {
    let first = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v1/NoteArchived.schema.json", event("note.archive"));
    let later = first
        .clone()
        .file("v1/NoteWritten.schema.json", event("note.edit"));
    (first, later)
}

fn releases(first: &Tree, later: &Tree) -> [Release; 2] {
    [
        release("v0.2.0", later.clone()),
        release("v0.1.0", first.clone()),
    ]
}

#[test]
fn a_later_releases_change_returned() {
    let (first, later) = first_and_later();
    let released = hold(&first, &releases(&first, &later));
    assert_eq!(lines(&released), Vec::<String>::new());
}

#[test]
fn a_later_releases_change_kept() {
    let (first, later) = first_and_later();
    let released = hold(&later, &releases(&first, &later));
    assert_eq!(
        lines(&released),
        ["v1.NoteWritten: changed in version 1 since v0.1.0, the first release that carries it"]
    );
}
