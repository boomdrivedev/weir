//! A stable event's skippable mark never changes: a mark put on or taken
//! off is a change, whatever else the file grew by, and an event added to a
//! carried version comes with a mark or without one
//! (a-released-schema-version-only-grows,
//! each-event-is-critical-unless-its-schema-marks-it-skippable). One table
//! of the ways a mark stands at the release and now
//! (wrong-input-is-one-table-of-cases-for-each-input).

use serde_json::json;

use super::event_with;
use crate::stable::hold;
use crate::Tree;

/// An event's file, with the mark where `marked`, and with a property
/// `summary` more, which its `required` does not name, where `grown`.
fn event(marked: bool, grown: bool) -> Vec<u8> {
    event_with(|schema| {
        if marked {
            schema["x-skippable"] = json!(true);
        }
        if grown {
            schema["properties"]["summary"] = json!({"type": "string"});
        }
    })
}

/// `v1` of one event, `NoteWritten`, whose file holds `bytes`.
fn written(bytes: Vec<u8>) -> Tree {
    Tree::new().file("v1/NoteWritten.schema.json", bytes)
}

#[test]
fn each_way_a_mark_changes() {
    let changed = "v1.NoteWritten: changed since the stable release v0.1.0";
    let summary = "version 1 grew by the property `summary` of v1.NoteWritten";
    let archived = "version 1 grew by the event v1.NoteArchived";
    let cases: [(&str, Tree, Tree, &[&str], &[&str]); 5] = [
        (
            "A mark put on",
            written(event(false, false)),
            written(event(true, false)),
            &[changed],
            &[],
        ),
        (
            "A mark taken off",
            written(event(true, false)),
            written(event(false, false)),
            &[changed],
            &[],
        ),
        (
            "A mark put on beside a property added",
            written(event(false, false)),
            written(event(true, true)),
            &[changed],
            &[],
        ),
        (
            "A marked event grown",
            written(event(true, false)),
            written(event(true, true)),
            &[],
            &[summary],
        ),
        (
            "A marked event added",
            written(event(false, false)),
            written(event(false, false)).file("v1/NoteArchived.schema.json", event(true, false)),
            &[],
            &[archived],
        ),
    ];
    let mut wrong = Vec::new();
    for (case, carried, now, changes, grown) in cases {
        let stable = hold(&now, &carried, "v0.1.0");
        let said: (Vec<String>, Vec<String>) = (
            stable.changes.iter().map(ToString::to_string).collect(),
            stable.grown.iter().map(ToString::to_string).collect(),
        );
        if said.0 != changes || said.1 != grown {
            wrong.push(format!(
                "{case}: {said:#?}, not {changes:#?} and {grown:#?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
