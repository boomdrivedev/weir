//! Each released version keeps its first release's folder, byte for byte,
//! and each file added, removed or changed is one difference
//! (a-released-schema-version-never-changes).

use super::{event, lines, release};
use crate::released::hold;
use crate::Tree;

/// The shared definitions of a version, the definition `Text`.
fn shared(max_length: u32) -> Vec<u8> {
    format!(
        r#"{{"$schema":"https://json-schema.org/draft/2020-12/schema","$defs":{{"Text":{{"type":"string","maxLength":{max_length}}}}}}}"#
    )
    .into_bytes()
}

/// `v1` holding the event `NoteWritten` and the shared definitions.
fn written() -> Tree {
    Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v1/shared.schema.json", shared(200))
}

/// `v1` holding the events `NoteWritten` and `NoteArchived`, and the
/// shared definitions.
fn archived() -> Tree {
    written().file("v1/NoteArchived.schema.json", event("note.archive"))
}

#[test]
fn each_kind_of_difference() {
    // Each case: `v1` as `v0.1.0`, its first release, held it, the
    // schema's folder now, and the lines the check writes.
    let cases: [(&str, Tree, Tree, &[&str]); 6] = [
        ("Alike", archived(), archived(), &[]),
        (
            "An event changed",
            written(),
            written().file("v1/NoteWritten.schema.json", event("note.edit")),
            &["v1.NoteWritten: changed in version 1 since v0.1.0, the first release that carries it"],
        ),
        (
            "An event added",
            written(),
            archived(),
            &["v1.NoteArchived: added to version 1 since v0.1.0, the first release that carries it"],
        ),
        (
            "An event removed",
            archived(),
            written(),
            &["v1.NoteArchived: removed from version 1 since v0.1.0, the first release that carries it"],
        ),
        (
            "The shared definitions changed",
            written(),
            written().file("v1/shared.schema.json", shared(400)),
            &["the shared definitions of version 1: changed since v0.1.0, the first release that carries it"],
        ),
        (
            "A released version removed",
            archived(),
            Tree::new().file("v2/NoteWritten.schema.json", event("note.write")),
            &["version 1: removed, though v0.1.0 carries it"],
        ),
    ];
    for (case, then, now, expected) in cases {
        let released = hold(&now, &[release("v0.1.0", then)]);
        assert_eq!(lines(&released), expected, "{case}");
    }
}
