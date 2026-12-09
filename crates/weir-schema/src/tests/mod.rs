//! The crate's tests of its logic, as units: each builds its schema's tree
//! in memory, or reads the test schema of notes or the test schema of
//! calls and what is committed from them, and starts no process, no git and no network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod calls;
mod change_names;
mod check;
mod closed;
mod events;
mod first_release;
mod greetings;
mod keywords;
mod later_release;
mod limits;
mod notes;
mod permission;
mod references;
mod release_tags;
mod released_folder;
mod released_property;
mod released_versions;
mod rust;
mod versions;
mod whole;

use serde_json::json;

use crate::released::{Release, Released, Tag};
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

/// The release tagged `tag`, whose schema's folder is `tree`.
fn release(tag: &str, tree: Tree) -> Release {
    Release {
        tag: Tag::parse(tag).unwrap(),
        tree,
    }
}

/// Each difference of the released check, as the line it writes.
fn lines(released: &Released) -> Vec<String> {
    released.changes.iter().map(ToString::to_string).collect()
}

/// Each version the released check compared, with its first release.
fn compared(released: &Released) -> Vec<(u32, &str)> {
    released
        .versions
        .iter()
        .map(|version| (version.number, version.release.as_str()))
        .collect()
}
