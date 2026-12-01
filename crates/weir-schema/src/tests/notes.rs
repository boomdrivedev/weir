//! The test schema, a store of notes in two versions that uses each shape
//! and limit of the set (design 11).

use std::path::PathBuf;

use serde_json::Value;

use crate::{check_schema, read_schema, Schema};

/// The test schema's folder, and the files beside it.
pub(crate) fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/notes")
}

/// The test schema, read and checked.
pub(crate) fn notes() -> Schema {
    let tree = read_schema(&fixtures().join("schema")).unwrap();
    match check_schema(&tree) {
        Ok(schema) => schema,
        Err(refusals) => panic!("the test schema is refused: {refusals:#?}"),
    }
}

/// The instances each event's JSON Schema refuses, by the event's name.
fn refused() -> serde_json::Map<String, Value> {
    let bytes = std::fs::read(fixtures().join("refused.json")).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn the_test_schema_is_a_store_schema() {
    let schema = notes();
    let refused = refused();
    let mut events = Vec::new();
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
            events.push(name.clone());
            let validator = jsonschema::options()
                .with_registry(&registry)
                .with_base_uri(format!(
                    "json-schema:///v{}/{}.schema.json",
                    version.number, event.name
                ))
                .build(&event.schema)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            let examples = event.schema["examples"].as_array().unwrap();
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
        }
    }
    assert_eq!(
        events,
        ["v1.NoteArchived", "v1.NoteWritten", "v2.NoteWritten"]
    );
    let mut named: Vec<&String> = refused.keys().collect();
    named.sort();
    assert_eq!(named, events.iter().collect::<Vec<_>>());
}
