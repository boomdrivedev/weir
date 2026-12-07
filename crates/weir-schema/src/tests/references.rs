//! A reference stays in its version, and a shared definition is named
//! apart from each event
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

use serde_json::{json, Value};

use super::{accepted, event_with, names, refused};
use crate::Tree;

const FILE: &str = "v1/NoteWritten.schema.json";
const SHARED: &str = "v1/shared.schema.json";

fn shared(definitions: Value) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": definitions
    }))
    .unwrap()
}

fn referring(reference: &str) -> Vec<u8> {
    event_with(|schema| schema["properties"]["id"] = json!({"$ref": reference}))
}

#[test]
fn definitions_in_an_events_file() {
    let tree = Tree::new().file(
        FILE,
        event_with(|schema| schema["$defs"] = json!({"note_id": {"type": "string"}})),
    );
    let refusals = refused(&tree);
    assert!(names(&refusals, FILE, "/$defs"), "{refusals:#?}");
}

#[test]
fn a_shared_definition() {
    let tree = Tree::new()
        .file(FILE, referring("shared.schema.json#/$defs/note_id"))
        .file(SHARED, shared(json!({"note_id": {"type": "string"}})));
    let schema = accepted(&tree);
    let version = &schema.versions[0];
    assert_eq!(
        version.events[0].schema["properties"]["id"]["$ref"],
        json!("shared.schema.json#/$defs/note_id")
    );
    assert_eq!(
        version.shared.as_ref().unwrap()["$defs"]["note_id"],
        json!({"type": "string"})
    );
}

#[test]
fn a_shared_definition_refers_to_another() {
    let tree = Tree::new()
        .file(FILE, referring("shared.schema.json#/$defs/note_ids"))
        .file(
            SHARED,
            shared(json!({
                "note_id": {"type": "string"},
                "note_ids": {"type": "array", "items": {"$ref": "#/$defs/note_id"}}
            })),
        );
    accepted(&tree);
}

#[test]
fn a_reference_to_another_version() {
    let tree = Tree::new()
        .file(FILE, referring("shared.schema.json#/$defs/note_id"))
        .file(SHARED, shared(json!({"note_id": {"type": "string"}})))
        .file(
            "v2/NoteWritten.schema.json",
            referring("../v1/shared.schema.json#/$defs/note_id"),
        );
    let refusals = refused(&tree);
    assert!(
        names(
            &refusals,
            "v2/NoteWritten.schema.json",
            "/properties/id/$ref"
        ),
        "{refusals:#?}"
    );
}

#[test]
fn a_reference_in_an_events_own_file() {
    let tree = Tree::new().file(FILE, referring("#/properties/text"));
    assert!(names(&refused(&tree), FILE, "/properties/id/$ref"));
}

#[test]
fn a_shared_reference_outside_its_file() {
    let tree = Tree::new()
        .file(FILE, referring("shared.schema.json#/$defs/note_id"))
        .file(
            SHARED,
            shared(json!({"note_id": {"$ref": "other.schema.json#/$defs/id"}})),
        );
    assert!(names(&refused(&tree), SHARED, "/$defs/note_id/$ref"));
}

#[test]
fn a_definition_that_is_not_there() {
    let tree = Tree::new()
        .file(FILE, referring("shared.schema.json#/$defs/missing"))
        .file(SHARED, shared(json!({"note_id": {"type": "string"}})));
    let refusals = refused(&tree);
    assert!(
        refusals.iter().any(|refusal| refusal.file == FILE
            && refusal.pointer == "/properties/id/$ref"
            && refusal.reason.contains("`missing`")),
        "{refusals:#?}"
    );
}

#[test]
fn a_definition_where_no_file_is_shared() {
    let tree = Tree::new().file(FILE, referring("shared.schema.json#/$defs/note_id"));
    assert!(names(&refused(&tree), FILE, "/properties/id/$ref"));
}

#[test]
fn a_definition_named_as_an_event() {
    let tree = Tree::new()
        .file(FILE, event_with(|_| {}))
        .file(SHARED, shared(json!({"note_written": {"type": "string"}})));
    let refusals = refused(&tree);
    assert!(
        refusals.iter().any(|refusal| refusal.file == SHARED
            && refusal.pointer == "/$defs/note_written"
            && refusal.reason.contains("`note_written`")
            && refusal.reason.contains("v1.NoteWritten")),
        "{refusals:#?}"
    );
}

#[test]
fn two_definitions_named_alike() {
    let tree = Tree::new().file(FILE, event_with(|_| {})).file(
        SHARED,
        shared(json!({"note_1": {"type": "string"}, "note1": {"type": "string"}})),
    );
    assert!(names(&refused(&tree), SHARED, "/$defs/note_1"));
}

#[test]
fn a_definition_that_is_no_name() {
    let tree = Tree::new()
        .file(FILE, event_with(|_| {}))
        .file(SHARED, shared(json!({"NoteId": {"type": "string"}})));
    assert!(names(&refused(&tree), SHARED, "/$defs/NoteId"));
}

#[test]
fn shared_with_no_definitions() {
    let tree = Tree::new().file(FILE, event_with(|_| {})).file(
        SHARED,
        serde_json::to_vec(&json!({"$schema": "https://json-schema.org/draft/2020-12/schema"}))
            .unwrap(),
    );
    assert!(names(&refused(&tree), SHARED, "/$defs"));
}

#[test]
fn a_definition_that_refers_to_itself() {
    let tree = Tree::new().file(FILE, event_with(|_| {})).file(
        SHARED,
        shared(json!({
            "chain": {"type": "array", "items": {"$ref": "#/$defs/link"}},
            "link": {"type": "array", "items": {"$ref": "#/$defs/chain"}}
        })),
    );
    let refusals = refused(&tree);
    assert!(names(&refusals, SHARED, "/$defs/chain"), "{refusals:#?}");
    assert!(names(&refusals, SHARED, "/$defs/link"), "{refusals:#?}");
}

#[test]
fn a_definition_named_as_an_import() {
    let tree = Tree::new()
        .file(FILE, event_with(|_| {}))
        .file(SHARED, shared(json!({"events": {"type": "string"}})));
    assert!(names(&refused(&tree), SHARED, "/$defs/events"));
}
