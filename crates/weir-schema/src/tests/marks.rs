//! The marks of a published schema, `marks.json` beside its version
//! folders: each version's mark as read, and each break of the form
//! refused, naming the file and its place
//! (weir-schema-reads-a-published-schemas-marks-and-writes-nothing-from-them).

use super::{accepted, event, refused};
use crate::{Mark, Tree};

/// A schema of the version folders `versions`, each holding one event,
/// and `marks.json` holding `marks`.
fn marked(versions: &[u32], marks: &str) -> Tree {
    versions
        .iter()
        .fold(Tree::new(), |tree, number| {
            tree.file(
                &format!("v{number}/NoteWritten.schema.json"),
                event("note.write"),
            )
        })
        .file("marks.json", marks)
}

/// Each version's number and mark, in order.
fn marks_of(tree: &Tree) -> Vec<(u32, Option<Mark>)> {
    accepted(tree)
        .versions
        .iter()
        .map(|version| (version.number, version.mark))
        .collect()
}

#[test]
fn gives_the_marks_read() {
    let tree = marked(
        &[1, 2],
        r#"[{"version": 1, "mark": "stable"}, {"version": 2, "mark": "beta"}]"#,
    );
    assert_eq!(
        marks_of(&tree),
        [(1, Some(Mark::Stable)), (2, Some(Mark::Beta))]
    );
}

#[test]
fn gives_no_marks() {
    let tree = Tree::new().file("v1/NoteWritten.schema.json", event("note.write"));
    assert_eq!(marks_of(&tree), [(1, None)]);
}

#[test]
fn each_refusal() {
    let cases: [(&str, &[u32], &str, &[&str]); 13] = [
        (
            "marks that are not JSON",
            &[1],
            r#"[{"version": 1,"#,
            &["marks.json: is not JSON: EOF while parsing a value at line 1 column 15"],
        ),
        (
            "marks that are no array",
            &[1],
            r#"{"version": 1, "mark": "stable"}"#,
            &["marks.json: is no array: the marks are a JSON array of one entry for each version, in ascending order of version"],
        ),
        (
            "an entry with a field beside its mark",
            &[1],
            r#"[{"version": 1, "mark": "stable", "at": "2026-12-11"}]"#,
            &["marks.json at /0: is no object of exactly the fields `version` and `mark`: an entry marks one version"],
        ),
        (
            "an entry with no mark",
            &[1],
            r#"[{"version": 1}]"#,
            &["marks.json at /0: is no object of exactly the fields `version` and `mark`: an entry marks one version"],
        ),
        (
            "an entry that is no object",
            &[1],
            r#"[1]"#,
            &["marks.json at /0: is no object of exactly the fields `version` and `mark`: an entry marks one version"],
        ),
        (
            "a version that is no whole number: 0",
            &[1],
            r#"[{"version": 0, "mark": "stable"}]"#,
            &["marks.json at /0/version: is no whole number from 1: a version is a whole number from 1"],
        ),
        (
            "a version that is no whole number: 1.5",
            &[1],
            r#"[{"version": 1.5, "mark": "stable"}]"#,
            &["marks.json at /0/version: is no whole number from 1: a version is a whole number from 1"],
        ),
        (
            r#"a version that is no whole number: "1""#,
            &[1],
            r#"[{"version": "1", "mark": "stable"}]"#,
            &["marks.json at /0/version: is no whole number from 1: a version is a whole number from 1"],
        ),
        (
            "a mark that is neither beta nor stable",
            &[1],
            r#"[{"version": 1, "mark": "alpha"}]"#,
            &["marks.json at /0/mark: is neither `beta` nor `stable`: a version is marked `beta` or `stable`"],
        ),
        (
            "marks out of order",
            &[1, 2],
            r#"[{"version": 2, "mark": "beta"}, {"version": 1, "mark": "stable"}]"#,
            &["marks.json at /1/version: marks version 1 at or below an entry before it: each version comes once, in ascending order"],
        ),
        (
            "one version marked twice",
            &[1],
            r#"[{"version": 1, "mark": "beta"}, {"version": 1, "mark": "stable"}]"#,
            &["marks.json at /1/version: marks version 1 at or below an entry before it: each version comes once, in ascending order"],
        ),
        (
            "a mark of a version with no folder",
            &[1],
            r#"[{"version": 1, "mark": "stable"}, {"version": 2, "mark": "beta"}]"#,
            &["marks.json at /1/version: marks version 2, and the schema's folder holds no folder v2"],
        ),
        (
            "a version that no entry marks",
            &[1, 2],
            r#"[{"version": 1, "mark": "stable"}]"#,
            &["marks.json: holds no entry of version 2, and the schema's folder holds v2: each version folder has one entry"],
        ),
    ];
    for (case, versions, marks, expected) in cases {
        let refusals: Vec<String> = refused(&marked(versions, marks))
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(refusals, expected, "{case}");
    }
}
