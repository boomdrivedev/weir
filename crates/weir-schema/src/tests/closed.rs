//! Each file is closed JSON Schema of draft 2020-12
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version).

use serde_json::json;

use super::{accepted, event_with, names, refused};
use crate::Tree;

const FILE: &str = "v1/NoteWritten.schema.json";

fn one_event(bytes: Vec<u8>) -> Tree {
    Tree::new().file(FILE, bytes)
}

#[test]
fn an_open_object() {
    let tree = one_event(event_with(|schema| {
        schema["properties"]["body"] = json!({
            "type": "object",
            "properties": {"text": {"type": "string"}}
        });
    }));
    let refusals = refused(&tree);
    assert!(names(&refusals, FILE, "/properties/body"), "{refusals:#?}");
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
}

#[test]
fn an_object_open_to_any_property() {
    let tree = one_event(event_with(|schema| {
        schema["properties"]["body"] = json!({
            "type": "object",
            "properties": {"text": {"type": "string"}},
            "additionalProperties": true
        });
    }));
    assert!(names(&refused(&tree), FILE, "/properties/body"));
}

#[test]
fn an_object_with_properties_and_a_map() {
    let tree = one_event(event_with(|schema| {
        schema["properties"]["body"] = json!({
            "type": "object",
            "properties": {"text": {"type": "string"}},
            "additionalProperties": {"type": "string"}
        });
    }));
    assert!(names(&refused(&tree), FILE, "/properties/body"));
}

#[test]
fn an_object_with_neither_properties_nor_values() {
    let tree = one_event(event_with(|schema| {
        schema["properties"]["body"] = json!({"type": "object"});
    }));
    assert!(names(&refused(&tree), FILE, "/properties/body"));
}

#[test]
fn an_open_object_in_an_array() {
    let tree = one_event(event_with(|schema| {
        schema["properties"]["bodies"] = json!({
            "type": "array",
            "items": {"type": "object", "properties": {"text": {"type": "string"}}}
        });
    }));
    assert!(names(&refused(&tree), FILE, "/properties/bodies/items"));
}

#[test]
fn an_open_root() {
    let tree = one_event(event_with(|schema| {
        schema
            .as_object_mut()
            .unwrap()
            .remove("additionalProperties");
    }));
    assert!(names(&refused(&tree), FILE, ""));
}

#[test]
fn a_root_that_is_no_object() {
    let tree = one_event(
        serde_json::to_vec(&json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "x-permission": "note.write",
            "type": "string"
        }))
        .unwrap(),
    );
    assert!(names(&refused(&tree), FILE, ""));
}

#[test]
fn another_draft() {
    let tree = one_event(event_with(|schema| {
        schema["$schema"] = json!("http://json-schema.org/draft-07/schema#");
    }));
    let refusals = refused(&tree);
    assert!(names(&refusals, FILE, "/$schema"), "{refusals:#?}");
}

#[test]
fn no_draft() {
    let tree = one_event(event_with(|schema| {
        schema.as_object_mut().unwrap().remove("$schema");
    }));
    assert!(names(&refused(&tree), FILE, "/$schema"));
}

#[test]
fn a_file_that_fails_the_meta_schema() {
    let tree = one_event(event_with(|schema| {
        schema["properties"]["body"] = json!({"type": "text"});
    }));
    let refusals = refused(&tree);
    assert!(
        names(&refusals, FILE, "/properties/body/type"),
        "{refusals:#?}"
    );
}

#[test]
fn a_map() {
    let tree = one_event(event_with(|schema| {
        schema["properties"]["tags"] = json!({
            "type": "object",
            "additionalProperties": {"type": "string"}
        });
    }));
    let schema = accepted(&tree);
    let tags = &schema.versions[0].events[0].schema["properties"]["tags"];
    assert_eq!(tags["additionalProperties"], json!({"type": "string"}));
}

#[test]
fn shared_definitions_are_held_closed() {
    let tree = Tree::new().file(FILE, event_with(|_| {})).file(
        "v1/shared.schema.json",
        serde_json::to_vec(&json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$defs": {"author": {"type": "object", "properties": {"name": {"type": "string"}}}}
        }))
        .unwrap(),
    );
    let refusals = refused(&tree);
    assert!(
        names(&refusals, "v1/shared.schema.json", "/$defs/author"),
        "{refusals:#?}"
    );
}
