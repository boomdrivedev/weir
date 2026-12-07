//! The test schema of calls, the bodies of a greeting's ask and its answer
//! in one version, which uses a required and a left-out property, a shared
//! definition, a pattern, a length limit and a text enum
//! (a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins).

use std::path::PathBuf;

use serde_json::Value;

use super::notes::{committed, copy, holds_its_instances};
use crate::{check, check_schema, documents, generate, read_schema, rust, Form, Outputs, Schema};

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
    let bodies = holds_its_instances(&schema, &fixtures().join("schema"), &refused());
    assert_eq!(bodies, ["v1.GreetAnswer", "v1.GreetRequest"]);
}

#[test]
fn the_documents_of_calls_are_the_committed_ones() {
    committed(
        &emitter_greetings().join("documents.json"),
        &documents(&greetings()),
    );
}

#[test]
fn the_rust_of_calls_is_the_committed_one() {
    let folder = fixtures().join("rust");
    let files = rust(&greetings()).unwrap();
    let names: Vec<&String> = files.keys().collect();
    assert_eq!(names, ["mod.rs", "v1.rs"]);
    for (name, written) in files {
        committed(&folder.join(name), &written);
    }
}

#[test]
fn the_rust_of_calls_begins_each_file_with_its_comment() {
    let files = rust(&greetings()).unwrap();
    for name in ["mod.rs", "v1.rs"] {
        assert!(
            files[name].starts_with(
                "// Written by `weir schema gen` from version 1 of the schema of calls. Do not edit it by hand.\n"
            ),
            "{name}"
        );
    }
}

#[test]
fn the_rust_of_calls_names_no_livestore_item() {
    for (name, text) in rust(&greetings()).unwrap() {
        for item in ["livestore", "SchemaType", "#[event", "Event,"] {
            assert!(!text.contains(item), "{name} names {item}");
        }
    }
}

#[test]
fn the_rust_of_calls_declares_no_event() {
    let files = rust(&greetings()).unwrap();
    let file = syn::parse_file(&files["mod.rs"]).unwrap();
    let declared: Vec<String> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Enum(item) => Some(item.ident.to_string()),
            syn::Item::Struct(item) => Some(item.ident.to_string()),
            syn::Item::Type(item) => Some(item.ident.to_string()),
            _ => None,
        })
        .collect();
    assert!(!declared.iter().any(|name| name == "Event"), "{declared:?}");
    assert!(files["mod.rs"].contains("pub fn check("));
}

/// The Rust of calls alone, written into or read from `dir`.
fn rust_of_calls(dir: &std::path::Path) -> Outputs<'_> {
    Outputs {
        form: Form::Calls,
        rust: Some(dir),
        typescript: None,
    }
}

#[test]
fn two_folders_one_schema_of_calls() {
    let here = fixtures().join("schema");
    let scratch = tempfile::tempdir().unwrap();
    let there = scratch.path().join("elsewhere/a schema of calls");
    copy(&here, &there);
    let (rust_here, rust_there) = (scratch.path().join("here"), scratch.path().join("there"));
    generate(&here, &rust_of_calls(&rust_here)).unwrap();
    generate(&there, &rust_of_calls(&rust_there)).unwrap();
    let read = |dir: &std::path::Path| -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let name = entry.file_name().to_string_lossy().into_owned();
                (name, std::fs::read(entry.path()).unwrap())
            })
            .collect();
        files.sort();
        files
    };
    let (written_here, written_there) = (read(&rust_here), read(&rust_there));
    let names: Vec<&str> = written_here.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["mod.rs", "v1.rs"]);
    assert!(written_here == written_there, "the Rust of calls differs");
    for (name, bytes) in &written_here {
        let text = String::from_utf8_lossy(bytes);
        assert!(!text.contains("elsewhere"), "{name} holds the copy's path");
    }
}

#[test]
fn check_passes_where_the_rust_of_calls_is_alike() {
    let differences = check(
        &fixtures().join("schema"),
        &rust_of_calls(&fixtures().join("rust")),
    );
    assert_eq!(differences.unwrap(), []);
}
