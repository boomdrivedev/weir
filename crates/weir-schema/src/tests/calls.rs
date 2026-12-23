//! A schema of calls is read by every rule of a store's schema but the
//! permission and the skippable mark, which a body never holds
//! (each-stores-events-have-one-schema-and-one-generator).

use serde_json::json;

use super::notes::fixtures;
use crate::{check_schema, read_schema, Form, Refusal, Schema, Tree};

/// A body's file that keeps the form of a schema of calls.
fn body() -> serde_json::Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "additionalProperties": false,
        "required": ["name"],
        "properties": {"name": {"$ref": "shared.schema.json#/$defs/name"}}
    })
}

/// The shared definitions the bodies refer to.
fn shared() -> Vec<u8> {
    serde_json::to_vec(&json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": {"name": {"type": "string", "minLength": 1}}
    }))
    .unwrap()
}

/// A schema of calls of two bodies, the second as `change` makes it.
fn greetings(change: impl FnOnce(&mut serde_json::Value)) -> Tree {
    let mut answer = body();
    change(&mut answer);
    Tree::new()
        .file(
            "v1/GreetRequest.schema.json",
            serde_json::to_vec(&body()).unwrap(),
        )
        .file(
            "v1/GreetAnswer.schema.json",
            serde_json::to_vec(&answer).unwrap(),
        )
        .file("v1/shared.schema.json", shared())
}

fn accepted(tree: &Tree) -> Schema {
    match check_schema(tree, Form::Calls) {
        Ok(schema) => schema,
        Err(refusals) => panic!("refused: {refusals:#?}"),
    }
}

fn refused(tree: &Tree) -> Vec<Refusal> {
    match check_schema(tree, Form::Calls) {
        Ok(schema) => panic!("accepted: {schema:#?}"),
        Err(refusals) => refusals,
    }
}

/// Whether one refusal names `file` at the root and the keyword `keyword`.
fn names_the_keyword(refusals: &[Refusal], file: &str, keyword: &str) -> bool {
    refusals.iter().any(|refusal| {
        refusal.file == file
            && refusal.pointer.is_empty()
            && refusal.reason.contains(&format!("`{keyword}`"))
    })
}

#[test]
fn a_body_read() {
    let schema = accepted(&greetings(|_| {}));
    assert_eq!(schema.form, Form::Calls);
    assert_eq!(schema.versions.len(), 1);
    let version = &schema.versions[0];
    assert_eq!(version.number, 1);
    let bodies: Vec<&str> = version.events.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(bodies, ["GreetAnswer", "GreetRequest"]);
    assert!(version.events.iter().all(|body| body.permission.is_none()));
    assert!(version.shared.is_some());
}

#[test]
fn a_body_that_names_a_permission() {
    let tree = greetings(|answer| answer["x-permission"] = json!("greet.send"));
    let refusals = refused(&tree);
    assert!(
        names_the_keyword(&refusals, "v1/GreetAnswer.schema.json", "x-permission"),
        "{refusals:#?}"
    );
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
}

#[test]
fn a_body_marked_skippable() {
    let tree = greetings(|answer| answer["x-skippable"] = json!(true));
    let refusals = refused(&tree);
    assert!(
        names_the_keyword(&refusals, "v1/GreetAnswer.schema.json", "x-skippable"),
        "{refusals:#?}"
    );
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
}

#[test]
fn a_stores_schema_read_as_a_schema_of_calls() {
    let tree = read_schema(&fixtures().join("schema")).unwrap();
    let refusals = refused(&tree);
    for file in [
        "v1/NoteArchived.schema.json",
        "v1/NoteWritten.schema.json",
        "v2/NoteWritten.schema.json",
    ] {
        assert!(
            names_the_keyword(&refusals, file, "x-permission"),
            "{file}: {refusals:#?}"
        );
    }
    assert!(
        names_the_keyword(&refusals, "v1/NoteArchived.schema.json", "x-skippable"),
        "{refusals:#?}"
    );
    assert_eq!(refusals.len(), 4, "{refusals:#?}");
}
