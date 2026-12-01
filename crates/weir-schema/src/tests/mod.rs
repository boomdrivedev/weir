//! The crate's tests of its logic, as units: each builds its schema's tree
//! in memory and starts no process, no git and no network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod events;
mod permission;
mod versions;

use serde_json::json;

use crate::{check_schema, Refusal, Schema, Tree};

/// An event's file that keeps the form, naming `permission`.
fn event(permission: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "x-permission": permission,
        "type": "object",
        "additionalProperties": false,
        "required": ["text"],
        "properties": {"text": {"type": "string"}}
    }))
    .unwrap()
}

/// The schema a tree reads as, which must keep its form.
fn accepted(tree: &Tree) -> Schema {
    match check_schema(tree) {
        Ok(schema) => schema,
        Err(refusals) => panic!("refused: {refusals:#?}"),
    }
}

/// The refusals of a tree, which must break its form.
fn refused(tree: &Tree) -> Vec<Refusal> {
    match check_schema(tree) {
        Ok(schema) => panic!("accepted: {schema:#?}"),
        Err(refusals) => refusals,
    }
}

/// Whether one refusal names `file` at `pointer`.
fn names(refusals: &[Refusal], file: &str, pointer: &str) -> bool {
    refusals
        .iter()
        .any(|refusal| refusal.file == file && refusal.pointer == pointer)
}
