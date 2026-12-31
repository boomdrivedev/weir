//! The crate's tests of its logic, as units: each builds its schema's tree
//! in memory, or reads the test schema of notes or the test schema of
//! calls and what is committed from them, and starts no process, no git and no network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod calls;
mod check;
mod closed;
mod events;
mod greetings;
mod grown;
mod keywords;
mod limits;
mod marks;
mod names;
mod notes;
mod permission;
mod records;
mod references;
mod rust;
mod set_ask;
mod set_compare;
mod set_property;
mod set_schemas;
mod skippable;
mod stable_folder;
mod stable_growth;
mod stable_mark;
mod stable_names;
mod stable_notes;
mod stable_property;
mod stable_versions;
mod starts_over;
mod versions;
mod whole;

use serde_json::json;

use crate::{check_schema, Form, Refusal, Schema, Tree};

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

/// An event's file that keeps the form but for what `change` does to it.
fn event_with(change: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let mut schema: serde_json::Value = serde_json::from_slice(&event("note.write")).unwrap();
    change(&mut schema);
    serde_json::to_vec(&schema).unwrap()
}

/// The schema a tree reads as, which must keep its form.
fn accepted(tree: &Tree) -> Schema {
    match check_schema(tree, Form::Store) {
        Ok(schema) => schema,
        Err(refusals) => panic!("refused: {refusals:#?}"),
    }
}

/// The refusals of a tree, which must break its form.
fn refused(tree: &Tree) -> Vec<Refusal> {
    match check_schema(tree, Form::Store) {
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
