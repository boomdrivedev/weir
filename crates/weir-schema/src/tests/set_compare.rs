//! The set compare: each version of each schema of the stable set held to
//! the candidate, where it only grows, each change of one named and each
//! growth given, a change of a note alone none
//! (a-released-schema-version-only-grows,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).

use super::{event, event_with};
use crate::{compare_sets, Set, SetCompare, Tree};

const STABLE: &str = "the stable one";

/// `stores/notes` versions 1 and 2, with a `marks.json` and a `LICENSE`
/// beside them.
fn notes() -> Tree {
    Tree::new()
        .file(
            "stores/notes/v1/NoteWritten.schema.json",
            event("note.write"),
        )
        .file(
            "stores/notes/v2/NoteWritten.schema.json",
            event("note.write"),
        )
        .file("stores/notes/marks.json", "{\"1\": \"stable\"}")
        .file("LICENSE", "a licence\n")
}

/// A changed event's file.
fn changed() -> Vec<u8> {
    event_with(|schema| schema["required"] = serde_json::json!([]))
}

/// The answer as text: each difference's line, each growth's line, and
/// the versions compared.
fn said(compared: &SetCompare) -> (Vec<String>, Vec<String>, String) {
    let lines = compared.changes.iter().map(ToString::to_string).collect();
    let grown = compared.grown.iter().map(ToString::to_string).collect();
    let versions: Vec<String> = compared
        .versions
        .iter()
        .map(|(schema, number)| format!("{schema} v{number}"))
        .collect();
    (lines, grown, versions.join(", "))
}

/// The answer of a compare that `lines` and `grown` say, over `versions`.
fn says(lines: &[&str], grown: &[&str], versions: &str) -> (Vec<String>, Vec<String>, String) {
    let text = |lines: &[&str]| lines.iter().map(ToString::to_string).collect();
    (text(lines), text(grown), versions.to_string())
}

#[test]
fn each_kind_of_difference() {
    let both = "stores/notes v1, stores/notes v2";
    let summary = event_with(|schema| {
        schema["properties"]["summary"] = serde_json::json!({"type": "string"});
    });
    let noted = event_with(|schema| {
        schema["description"] = serde_json::json!("a note written");
        schema["properties"]["text"]["examples"] = serde_json::json!(["a note"]);
    });
    let marked = event_with(|schema| schema["x-skippable"] = serde_json::json!(true));
    let cases: Vec<(&str, Tree, Tree, &[&str], &[&str], &str)> = vec![
        (
            "Stable versions kept, new versions and schemas added",
            notes(),
            notes()
                .file("stores/notes/v3/NoteWritten.schema.json", changed())
                .file("stores/tasks/v1/TaskAdded.schema.json", event("task.add")),
            &[],
            &[],
            both,
        ),
        (
            "A file beside the versions changed",
            notes(),
            notes()
                .file("stores/notes/marks.json", "{\"1\": \"stable\", \"2\": \"stable\"}")
                .file("LICENSE", "another licence\n"),
            &[],
            &[],
            both,
        ),
        (
            "A stable event grown",
            notes(),
            notes().file("stores/notes/v1/NoteWritten.schema.json", summary),
            &[],
            &["stores/notes: version 1 grew by the property `summary` of v1.NoteWritten"],
            both,
        ),
        (
            "A stable event's notes changed",
            notes(),
            notes().file("stores/notes/v1/NoteWritten.schema.json", noted),
            &[],
            &[],
            both,
        ),
        (
            "An event changed",
            notes(),
            notes().file("stores/notes/v1/NoteWritten.schema.json", changed()),
            &["stores/notes: v1.NoteWritten: changed since the stable set the stable one"],
            &[],
            both,
        ),
        (
            "A mark put on a stable event",
            notes(),
            notes().file("stores/notes/v1/NoteWritten.schema.json", marked.clone()),
            &["stores/notes: v1.NoteWritten: changed since the stable set the stable one"],
            &[],
            both,
        ),
        (
            "A mark taken off a stable event",
            notes().file("stores/notes/v1/NoteWritten.schema.json", marked),
            notes(),
            &["stores/notes: v1.NoteWritten: changed since the stable set the stable one"],
            &[],
            both,
        ),
        (
            "An event added to a stable version",
            notes(),
            notes().file("stores/notes/v1/NoteArchived.schema.json", event("note.write")),
            &[],
            &["stores/notes: version 1 grew by the event v1.NoteArchived"],
            both,
        ),
        (
            "A file that is no event's added to a stable version",
            notes(),
            notes().file("stores/notes/v1/notes.txt", "the notes' events\n"),
            &["stores/notes: v1/notes.txt: added to version 1 since the stable set the stable one"],
            &[],
            both,
        ),
        (
            "A stable version dropped",
            notes(),
            Tree::new().file("stores/notes/v2/NoteWritten.schema.json", event("note.write")),
            &["stores/notes: version 1: removed, though the stable set the stable one carries it"],
            &[],
            both,
        ),
        (
            "A stable schema dropped",
            Tree::new()
                .file("calls/host/v1/Hello.schema.json", event("host.call"))
                .file("calls/host/v2/Hello.schema.json", event("host.call")),
            notes(),
            &[
                "calls/host: version 1: removed, though the stable set the stable one carries it",
                "calls/host: version 2: removed, though the stable set the stable one carries it",
            ],
            &[],
            "calls/host v1, calls/host v2",
        ),
    ];
    for (scenario, stable, candidate, lines, grown, versions) in cases {
        let compared = compare_sets(&Set::new(stable), STABLE, &Set::new(candidate));
        assert_eq!(said(&compared), says(lines, grown, versions), "{scenario}");
    }
}

#[test]
fn two_schemas_differ() {
    let stable = Tree::new()
        .file(
            "stores/notes/v1/NoteWritten.schema.json",
            event("note.write"),
        )
        .file("calls/host/v1/Hello.schema.json", event("host.call"))
        .file("calls/host/v2/Hello.schema.json", event("host.call"));
    let candidate = stable
        .clone()
        .file("stores/notes/v1/NoteWritten.schema.json", changed())
        .file("calls/host/v2/Hello.schema.json", changed());
    let compared = compare_sets(&Set::new(stable), STABLE, &Set::new(candidate));
    assert_eq!(
        said(&compared),
        says(
            &[
                "calls/host: v2.Hello: changed since the stable set the stable one",
                "stores/notes: v1.NoteWritten: changed since the stable set the stable one",
            ],
            &[],
            "calls/host v1, calls/host v2, stores/notes v1",
        )
    );
}

#[test]
fn two_schemas_grown() {
    let shared = |definitions: serde_json::Value| {
        serde_json::to_vec(&serde_json::json!({"$defs": definitions})).unwrap()
    };
    let text = serde_json::json!({"type": "string"});
    let stable = Tree::new()
        .file(
            "stores/notes/v1/NoteWritten.schema.json",
            event("note.write"),
        )
        .file("calls/host/v1/Hello.schema.json", event("host.call"))
        .file(
            "calls/host/v1/shared.schema.json",
            shared(serde_json::json!({"text": text})),
        );
    let candidate = stable
        .clone()
        .file(
            "stores/notes/v1/NoteArchived.schema.json",
            event("note.archive"),
        )
        .file(
            "calls/host/v1/shared.schema.json",
            shared(serde_json::json!({"text": text, "peer": text})),
        );
    let compared = compare_sets(&Set::new(stable), STABLE, &Set::new(candidate));
    assert_eq!(
        said(&compared),
        says(
            &[],
            &[
                "calls/host: version 1 grew by the shared definition `peer`",
                "stores/notes: version 1 grew by the event v1.NoteArchived",
            ],
            "calls/host v1, stores/notes v1",
        )
    );
}
