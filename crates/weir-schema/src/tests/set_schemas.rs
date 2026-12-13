//! A set's schemas: each folder, outside a version's folder, that directly
//! holds a folder `v<N>` with a file (schema-set).

use crate::{Set, Tree};

/// Each version of each schema of `set`, with its files, one line each.
fn listing(set: &Set) -> String {
    let mut lines = String::new();
    for schema in set.schemas() {
        for version in set.versions(schema) {
            let files: Vec<&str> = set.files(schema, version).into_keys().collect();
            lines.push_str(&format!("{schema} v{version}: {}\n", files.join(" ")));
        }
    }
    lines
}

#[test]
fn schemas_at_two_paths() {
    let set = Set::new(
        Tree::new()
            .file("stores/notes/v1/NoteWritten.schema.json", "{}")
            .file("stores/notes/v2/NoteWritten.schema.json", "{}")
            .file("stores/notes/marks.json", "{}")
            .file("calls/host/v1/Hello.schema.json", "{}")
            .file("LICENSE", "a licence\n"),
    );
    assert_eq!(set.schemas(), ["calls/host", "stores/notes"]);
    assert_eq!(
        listing(&set),
        "calls/host v1: Hello.schema.json\n\
         stores/notes v1: NoteWritten.schema.json\n\
         stores/notes v2: NoteWritten.schema.json\n"
    );
}

#[test]
fn a_folder_named_like_a_version_inside_a_version() {
    let set = Set::new(Tree::new().file("stores/notes/v1/v2/notes.txt", "notes\n"));
    assert_eq!(set.schemas(), ["stores/notes"]);
    assert_eq!(listing(&set), "stores/notes v1: v2/notes.txt\n");
}
