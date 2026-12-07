//! The test schema, a store of notes in two versions that uses each shape
//! and limit of the set.

use std::path::PathBuf;

use serde_json::Value;

use crate::{check_schema, documents, read_schema, rust, Form, Schema};

/// The test schema's folder, and the files beside it.
pub(crate) fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/notes")
}

/// The test schema, read and checked.
pub(crate) fn notes() -> Schema {
    let tree = read_schema(&fixtures().join("schema")).unwrap();
    match check_schema(&tree, Form::Store) {
        Ok(schema) => schema,
        Err(refusals) => panic!("the test schema is refused: {refusals:#?}"),
    }
}

/// The folder of the emitter's test files, where the test schema's
/// documents and its TypeScript are committed.
pub(crate) fn emitter_notes() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packages/schema-effect/test/notes")
}

/// The instances each event's JSON Schema refuses, by the event's name.
fn refused() -> serde_json::Map<String, Value> {
    let bytes = std::fs::read(fixtures().join("refused.json")).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn the_test_schema_is_a_store_schema() {
    let events = holds_its_instances(&notes(), &refused());
    assert_eq!(
        events,
        ["v1.NoteArchived", "v1.NoteWritten", "v2.NoteWritten"]
    );
}

/// The JSON Schema of each event or body of `schema`, by its name
/// `v<N>.<Name>`, in order, as each end's check of an event builds it: its
/// version's shared definitions held locally, and its formats checked
/// (each-stores-schema-is-closed-json-schema-one-folder-per-version).
pub(crate) fn validators(schema: &Schema) -> Vec<(String, &Value, jsonschema::Validator)> {
    let mut validators = Vec::new();
    for version in &schema.versions {
        let mut registry = jsonschema::Registry::new();
        if let Some(shared) = &version.shared {
            registry = registry
                .add(
                    format!("json-schema:///v{}/shared.schema.json", version.number),
                    shared.clone(),
                )
                .unwrap();
        }
        let registry = registry.prepare().unwrap();
        for event in &version.events {
            let name = event.event_name();
            let validator = jsonschema::options()
                .with_registry(&registry)
                .with_base_uri(format!(
                    "json-schema:///v{}/{}.schema.json",
                    version.number, event.name
                ))
                .should_validate_formats(true)
                .build(&event.schema)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            validators.push((name, &event.schema, validator));
        }
    }
    validators
}

/// Holds each example of each event or body of `schema` to its file's JSON
/// Schema as valid, and each instance `refused` names under its name
/// `v<N>.<Name>` as refused, each with its formats checked, and gives each
/// name in order. Each name must give an example and have a refused
/// instance, and `refused` names no other.
pub(crate) fn holds_its_instances(
    schema: &Schema,
    refused: &serde_json::Map<String, Value>,
) -> Vec<String> {
    let mut names = Vec::new();
    for (name, file, validator) in validators(schema) {
        let examples = file["examples"].as_array().unwrap();
        assert!(!examples.is_empty(), "{name} gives no example");
        for example in examples {
            let errors: Vec<String> = validator
                .iter_errors(example)
                .map(|error| error.to_string())
                .collect();
            assert!(errors.is_empty(), "{name} refuses {example}: {errors:?}");
        }
        let instances = refused[&name].as_array().unwrap();
        assert!(!instances.is_empty(), "{name} has no refused instance");
        for instance in instances {
            assert!(!validator.is_valid(instance), "{name} accepts {instance}");
        }
        names.push(name);
    }
    let mut named: Vec<&String> = refused.keys().collect();
    named.sort();
    assert_eq!(named, names.iter().collect::<Vec<_>>());
    names
}

/// Holds what the generator writes to the file committed at `path`, byte
/// for byte. With `WEIR_SCHEMA_WRITE=1` in its environment, the test writes
/// the file instead, as the way to commit it again after a change that
/// moves it; the gate never sets it.
pub(crate) fn committed(path: &std::path::Path, written: &str) {
    if std::env::var_os("WEIR_SCHEMA_WRITE").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, written).unwrap();
        return;
    }
    let committed = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        written == committed,
        "{} differs from what the generator writes from the test schema; \
         `WEIR_SCHEMA_WRITE=1 cargo test -p weir-schema` writes it again",
        path.display()
    );
}

/// The test schema's table of date-times: each text that a date-time's
/// check takes, and each that it refuses, which the emitter's tests read
/// too.
fn date_times() -> (Vec<String>, Vec<String>) {
    let bytes = std::fs::read(fixtures().join("date-times.json")).unwrap();
    let table: serde_json::Map<String, Value> = serde_json::from_slice(&bytes).unwrap();
    let texts = |key: &str| -> Vec<String> {
        table[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|text| text.as_str().unwrap().to_string())
            .collect()
    };
    (texts("taken"), texts("refused"))
}

#[test]
fn the_date_times_read_alike() {
    let schema = notes();
    let (_, file, validator) = validators(&schema)
        .into_iter()
        .find(|(name, _, _)| name == "v1.NoteWritten")
        .unwrap();
    let (taken, refused) = date_times();
    assert!(!taken.is_empty() && !refused.is_empty());
    let with = |text: &str| {
        let mut note = file["examples"][0].clone();
        note["written_at"] = Value::from(text);
        validator.is_valid(&note)
    };
    for text in &taken {
        assert!(with(text), "v1.NoteWritten refuses the date-time {text:?}");
    }
    for text in &refused {
        assert!(!with(text), "v1.NoteWritten takes {text:?} as a date-time");
    }
}

#[test]
fn the_documents_are_the_committed_ones() {
    committed(
        &emitter_notes().join("documents.json"),
        &documents(&notes()),
    );
}

/// Copies the folder at `from` into a new folder at `to`.
pub(crate) fn copy(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn two_folders_one_schema() {
    let here = fixtures().join("schema");
    let scratch = tempfile::tempdir().unwrap();
    let there = scratch.path().join("elsewhere/a store's schema");
    copy(&here, &there);
    let read = |folder: &std::path::Path| {
        let schema = check_schema(&read_schema(folder).unwrap(), Form::Store).unwrap();
        (documents(&schema), rust(&schema).unwrap())
    };
    let (documents_here, rust_here) = read(&here);
    let (documents_there, rust_there) = read(&there);
    assert!(documents_here == documents_there, "the documents differ");
    assert!(rust_here == rust_there, "the Rust differs");
    let folders = [here.display().to_string(), there.display().to_string()];
    for (name, text) in rust_here
        .iter()
        .chain([(&"documents.json".to_string(), &documents_here)])
    {
        for folder in &folders {
            assert!(!text.contains(folder.as_str()), "{name} holds {folder}");
        }
        assert!(!text.contains("elsewhere"), "{name} holds the copy's path");
    }
}
