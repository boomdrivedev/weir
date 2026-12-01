//! The test schema of calls, the bodies of a greeting's ask and its answer
//! in one version, which uses a required and a left-out property, a shared
//! definition, a pattern, a length limit and a text enum (call-schema).

use std::path::PathBuf;

use serde_json::Value;

use super::notes::{committed, holds_its_instances};
use crate::{check_schema, documents, read_schema, Form, Schema};

/// The test schema of calls' folder, and the files beside it.
pub(crate) fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/greetings")
}

/// The test schema of calls, read and checked as a schema of calls.
pub(crate) fn greetings() -> Schema {
    let tree = read_schema(&fixtures().join("schema")).unwrap();
    match check_schema(&tree, Form::Calls) {
        Ok(schema) => schema,
        Err(refusals) => panic!("the test schema of calls is refused: {refusals:#?}"),
    }
}

/// The folder of the emitter's test files, where the test schema of calls'
/// documents and its TypeScript are committed.
pub(crate) fn emitter_greetings() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packages/schema-effect/test/greetings")
}

/// The instances each body's JSON Schema refuses, by the body's name.
fn refused() -> serde_json::Map<String, Value> {
    let bytes = std::fs::read(fixtures().join("refused.json")).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn the_test_schema_of_calls_is_a_schema_of_calls() {
    let schema = greetings();
    assert_eq!(schema.form, Form::Calls);
    let bodies = holds_its_instances(&schema, &refused());
    assert_eq!(bodies, ["v1.GreetAnswer", "v1.GreetRequest"]);
}

#[test]
fn the_documents_of_calls_are_the_committed_ones() {
    committed(
        &emitter_greetings().join("documents.json"),
        &documents(&greetings()),
    );
}
