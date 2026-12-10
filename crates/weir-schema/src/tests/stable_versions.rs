//! The stable check compares only the versions that the stable release
//! before carries, and gives each of them
//! (a-released-schema-version-never-changes,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).

use super::{event, event_with};
use crate::stable::hold;
use crate::Tree;

/// `v1` as the stable release before held it.
fn version_one(tree: Tree) -> Tree {
    tree.file("v1/NoteWritten.schema.json", event("note.write"))
}

#[test]
fn a_version_that_only_beta_releases_carry() {
    let carried = version_one(Tree::new());
    let now = version_one(Tree::new()).file(
        "v2/NoteWritten.schema.json",
        event_with(|schema| schema["required"] = serde_json::json!([])),
    );
    let stable = hold(&now, &carried, "v0.1.0");
    assert_eq!(stable.changes, [], "{stable:#?}");
    assert_eq!(stable.versions, [1]);
}

#[test]
fn no_version_carried() {
    let carried = Tree::new();
    let now = version_one(Tree::new());
    let stable = hold(&now, &carried, "v0.1.0");
    assert_eq!(stable.changes, [], "{stable:#?}");
    assert_eq!(stable.versions, Vec::<u32>::new());
}

#[test]
fn a_file_beside_the_versions() {
    let carried = version_one(Tree::new()).file("README.md", "the notes' events\n");
    let now = version_one(Tree::new()).file("README.md", "the notes' events, changed\n");
    let stable = hold(&now, &carried, "v0.1.0");
    assert_eq!(stable.changes, [], "{stable:#?}");
    assert_eq!(stable.versions, [1]);
}

#[test]
fn the_versions_compared() {
    let carried = version_one(Tree::new()).file("v2/NoteWritten.schema.json", event("note.write"));
    let now = carried
        .clone()
        .file("v3/NoteWritten.schema.json", event("note.write"));
    let stable = hold(&now, &carried, "v0.1.0");
    assert_eq!(stable.versions, [1, 2]);
    assert_eq!(stable.changes, [], "{stable:#?}");
}
