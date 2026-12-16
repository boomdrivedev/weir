//! A carried file grows by properties that no event requires and by
//! shared definitions, whatever its description, the same JSON value in
//! other bytes is the same, and
//! the check gives each growth in order, whether or not it fails
//! (a-released-schema-version-only-grows,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
//! One table of the ways a file grows
//! (wrong-input-is-one-table-of-cases-for-each-input).

use serde_json::{json, Value};

use super::{event, event_with};
use crate::stable::hold;
use crate::Tree;

/// The lines of the changes and of the growths that the check gives.
fn said(now: &Tree, carried: &Tree) -> (Vec<String>, Vec<String>) {
    let stable = hold(now, carried, "v0.1.0");
    (
        stable.changes.iter().map(ToString::to_string).collect(),
        stable.grown.iter().map(ToString::to_string).collect(),
    )
}

/// The event `NoteWritten`, with a description, as `v0.1.0` held it, but
/// for what `change` does to it.
fn written(change: impl FnOnce(&mut Value)) -> Vec<u8> {
    event_with(|schema| {
        schema["description"] = json!("a note written");
        change(schema);
    })
}

/// A property of an event.
fn property() -> Value {
    json!({"type": "string"})
}

/// The shared definitions of a version, holding `definitions`.
fn shared(definitions: Value) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": definitions
    }))
    .unwrap()
}

/// The JSON object of `bytes` written again: spaced, and its members in
/// the reverse of their order.
fn reordered(bytes: &[u8]) -> Vec<u8> {
    let Value::Object(members) = serde_json::from_slice(bytes).unwrap() else {
        panic!("no object");
    };
    let mut names: Vec<&String> = members.keys().collect();
    names.sort();
    let written: Vec<String> = names
        .into_iter()
        .rev()
        .map(|name| format!("{}  :  {}", json!(name), members[name]))
        .collect();
    format!("{{\n   {}\n}}\n", written.join(" ,\n   ")).into_bytes()
}

/// `v1` as `v0.1.0`, the stable release before, holds it: one event and
/// its shared definitions.
fn release() -> Tree {
    Tree::new()
        .file("v1/NoteWritten.schema.json", written(|_| {}))
        .file("v1/shared.schema.json", shared(json!({"text": property()})))
}

#[test]
fn each_way_a_file_grows() {
    let changed = "v1.NoteWritten: changed since the stable release v0.1.0";
    let summary = "version 1 grew by the property `summary` of v1.NoteWritten";
    let tag = "version 1 grew by the shared definition `tag`";
    let with_summary = |schema: &mut Value| schema["properties"]["summary"] = property();
    let cases: [(&str, Tree, Tree, &[&str], &[&str]); 8] = [
        (
            "A property that no event requires added",
            release(),
            release().file("v1/NoteWritten.schema.json", written(with_summary)),
            &[],
            &[summary],
        ),
        (
            "A property that the event requires added",
            release(),
            release().file(
                "v1/NoteWritten.schema.json",
                written(|schema| {
                    with_summary(schema);
                    schema["required"] = json!(["text", "summary"]);
                }),
            ),
            &[changed],
            &[],
        ),
        (
            "A description changed beside a property added",
            release(),
            release().file(
                "v1/NoteWritten.schema.json",
                written(|schema| {
                    with_summary(schema);
                    schema["description"] = json!("a note, written");
                }),
            ),
            &[],
            &[summary],
        ),
        (
            "A shared definition added",
            release(),
            release().file(
                "v1/shared.schema.json",
                shared(json!({"text": property(), "tag": property()})),
            ),
            &[],
            &[tag],
        ),
        (
            "Shared definitions added to a version that had none",
            Tree::new().file("v1/NoteWritten.schema.json", written(|_| {})),
            release().file("v1/shared.schema.json", shared(json!({"tag": property()}))),
            &[],
            &[tag],
        ),
        (
            "The same JSON in other bytes",
            release(),
            release().file("v1/NoteWritten.schema.json", reordered(&written(|_| {}))),
            &[],
            &[],
        ),
        (
            "A file that is no JSON object, now",
            release(),
            release().file("v1/NoteWritten.schema.json", r#"["text"]"#),
            &[changed],
            &[],
        ),
        (
            "A file that is no JSON object, at the release",
            release().file("v1/NoteWritten.schema.json", "a note written\n"),
            release(),
            &[changed],
            &[],
        ),
    ];
    let mut wrong = Vec::new();
    for (case, carried, now, changes, grown) in cases {
        let said = said(&now, &carried);
        if said.0 != changes || said.1 != grown {
            wrong.push(format!(
                "{case}: {said:#?}, not {changes:#?} and {grown:#?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn growths_in_order() {
    let carried = release().file("v2/NoteWritten.schema.json", written(|_| {}));
    let now = carried
        .clone()
        .file(
            "v1/shared.schema.json",
            shared(json!({"text": property(), "tag": property()})),
        )
        .file("v1/NoteArchived.schema.json", event("note.archive"))
        .file(
            "v1/NoteWritten.schema.json",
            written(|schema| schema["properties"]["summary"] = property()),
        )
        .file(
            "v2/NoteWritten.schema.json",
            written(|schema| schema["properties"]["labels"] = property()),
        );
    let (changes, grown) = said(&now, &carried);
    assert_eq!(changes, Vec::<String>::new());
    assert_eq!(
        grown,
        [
            "version 1 grew by the shared definition `tag`",
            "version 1 grew by the event v1.NoteArchived",
            "version 1 grew by the property `summary` of v1.NoteWritten",
            "version 2 grew by the property `labels` of v2.NoteWritten",
        ]
    );
}

#[test]
fn a_growth_beside_a_difference() {
    let now = release()
        .file("v1/NoteArchived.schema.json", event("note.archive"))
        .file(
            "v1/NoteWritten.schema.json",
            written(|schema| schema["required"] = json!([])),
        );
    let (changes, grown) = said(&now, &release());
    assert_eq!(
        changes,
        ["v1.NoteWritten: changed since the stable release v0.1.0"]
    );
    assert_eq!(grown, ["version 1 grew by the event v1.NoteArchived"]);
}
