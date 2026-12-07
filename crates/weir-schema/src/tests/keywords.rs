//! A file uses only the keywords both sides of the store write, and a type
//! is one kind of value, or one kind or null
//! (each-stores-events-have-one-schema-and-one-generator).

use serde_json::{json, Value};

use super::{accepted, event_with, names, refused};
use crate::Tree;

const FILE: &str = "v1/NoteWritten.schema.json";

fn with_body(body: Value) -> Tree {
    Tree::new().file(
        FILE,
        event_with(|schema| schema["properties"]["body"] = body),
    )
}

fn with_title(title: Value) -> Tree {
    Tree::new().file(
        FILE,
        event_with(|schema| schema["properties"]["title"] = title),
    )
}

#[test]
fn a_keyword_outside_the_set() {
    let tree = with_body(json!({
        "type": "string",
        "if": {"type": "string"},
        "then": {"minLength": 1}
    }));
    let refusals = refused(&tree);
    assert!(
        refusals.iter().any(|refusal| refusal.file == FILE
            && refusal.pointer == "/properties/body"
            && refusal.reason.contains("`if`")),
        "{refusals:#?}"
    );
}

#[test]
fn every_keyword_of_the_set() {
    let tree = with_body(json!({
        "title": "a body",
        "description": "the note's body",
        "$comment": "kept",
        "examples": ["text"],
        "type": "string",
        "pattern": "^.+$",
        "format": "date-time",
        "minLength": 1,
        "maxLength": 9
    }));
    accepted(&tree);
}

#[test]
fn a_permission_stands_at_the_root_alone() {
    let tree = with_body(json!({"type": "string", "x-permission": "note.write"}));
    assert!(names(&refused(&tree), FILE, "/properties/body"));
}

#[test]
fn a_value_or_null() {
    let tree = with_title(json!({"type": ["string", "null"]}));
    let schema = accepted(&tree);
    assert_eq!(
        schema.versions[0].events[0].schema["properties"]["title"]["type"],
        json!(["string", "null"])
    );
}

#[test]
fn two_kinds_of_value() {
    let tree = with_title(json!({"type": ["string", "integer"]}));
    let refusals = refused(&tree);
    assert!(
        names(&refusals, FILE, "/properties/title/type"),
        "{refusals:#?}"
    );
}

#[test]
fn null_alone() {
    assert!(names(
        &refused(&with_title(json!({"type": "null"}))),
        FILE,
        "/properties/title/type"
    ));
}

#[test]
fn properties_of_no_object() {
    let tree = with_body(json!({
        "type": "string",
        "additionalProperties": false,
        "properties": {}
    }));
    assert!(names(&refused(&tree), FILE, "/properties/body/type"));
}

#[test]
fn a_required_property_not_named() {
    let tree = with_body(json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["text"],
        "properties": {}
    }));
    assert!(names(&refused(&tree), FILE, "/properties/body/required"));
}

#[test]
fn an_enum_of_text() {
    accepted(&with_body(
        json!({"type": "string", "enum": ["urgent", "later"]}),
    ));
}

#[test]
fn an_enum_of_numbers() {
    assert!(names(
        &refused(&with_body(json!({"enum": [1, 2]}))),
        FILE,
        "/properties/body/enum"
    ));
}

#[test]
fn a_const_of_a_number() {
    assert!(names(
        &refused(&with_body(json!({"const": 1}))),
        FILE,
        "/properties/body/const"
    ));
}

fn variant(kind: &str, field: &str) -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["kind", field],
        "properties": {"kind": {"const": kind}, field: {"type": "string"}}
    })
}

#[test]
fn a_tagged_union() {
    accepted(&with_body(json!({
        "oneOf": [variant("plain", "text"), variant("link", "url")]
    })));
}

#[test]
fn a_union_with_no_tag() {
    let tree = with_body(json!({
        "oneOf": [
            {"type": "object", "additionalProperties": false, "properties": {"text": {"type": "string"}}},
            {"type": "object", "additionalProperties": false, "properties": {"url": {"type": "string"}}}
        ]
    }));
    let refusals = refused(&tree);
    assert!(
        names(&refusals, FILE, "/properties/body/oneOf"),
        "{refusals:#?}"
    );
}

#[test]
fn a_union_whose_tag_is_the_same_text_twice() {
    let tree = with_body(json!({
        "oneOf": [variant("plain", "text"), variant("plain", "url")]
    }));
    assert!(names(&refused(&tree), FILE, "/properties/body/oneOf"));
}

#[test]
fn a_union_whose_tag_is_not_required() {
    let mut link = variant("link", "url");
    link["required"] = json!(["url"]);
    let tree = with_body(json!({"oneOf": [variant("plain", "text"), link]}));
    assert!(names(&refused(&tree), FILE, "/properties/body/oneOf"));
}

#[test]
fn a_union_of_no_objects() {
    let tree = with_body(json!({"oneOf": [{"type": "string"}, variant("link", "url")]}));
    assert!(names(&refused(&tree), FILE, "/properties/body/oneOf/0"));
}
