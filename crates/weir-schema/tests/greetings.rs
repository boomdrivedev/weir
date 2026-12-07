//! The test schema of calls' generated Rust, which builds with serde,
//! serde_json and weir-instance alone: each body reads its examples and
//! writes them back, refuses a field its schema does not name, and is held
//! to its version by the generated `check`
//! (a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins,
//! weir-instance-holds-the-one-check-of-a-value-against-its-version).

// The generated Rust as weir-schema wrote it, which its tests hold byte for
// byte, so the crate's format task leaves it as prettyplease laid it out.
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "fixtures/greetings/rust/mod.rs"]
mod greetings;

use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

/// The examples a body's file gives.
fn examples(body: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/greetings/schema/v1/{body}.schema.json"
    ));
    let schema: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    schema["examples"].as_array().unwrap().clone()
}

/// Reads each of a body's examples through `T` and writes it back as the
/// same JSON value.
fn reads_and_writes_back<T: Serialize + DeserializeOwned>(body: &str) {
    let examples = examples(body);
    assert!(!examples.is_empty(), "{body} gives no example");
    for example in examples {
        let read: T = serde_json::from_value(example.clone())
            .unwrap_or_else(|error| panic!("{body} refuses {example}: {error}"));
        assert_eq!(serde_json::to_value(&read).unwrap(), example, "{body}");
    }
}

#[test]
fn a_body_reads_its_example_and_writes_it_back() {
    reads_and_writes_back::<greetings::v1::GreetRequest>("GreetRequest");
    reads_and_writes_back::<greetings::v1::GreetAnswer>("GreetAnswer");
}

#[test]
fn an_unknown_field_in_a_body_is_refused() {
    let mut json = examples("GreetRequest").remove(0);
    json["mood"] = Value::from("glad");
    let read = serde_json::from_value::<greetings::v1::GreetRequest>(json);
    assert!(read.is_err(), "{read:?}");
}

/// The instances each body's file refuses, by the body's name.
fn refused() -> serde_json::Map<String, Value> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/greetings/refused.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn the_test_schema_of_calls_lists() {
    assert_eq!(greetings::VERSIONS, [1]);
    assert_eq!(greetings::NAMES, ["v1.GreetAnswer", "v1.GreetRequest"]);
    let written = include_str!("fixtures/greetings/rust/mod.rs");
    assert!(!written.contains("enum Event"), "{written}");
}

#[test]
fn the_bodies_instances_in_rust() {
    let refused = refused();
    for name in greetings::NAMES {
        let body = name.strip_prefix("v1.").unwrap();
        for example in examples(body) {
            let held = greetings::check(name, &example);
            assert!(held.is_ok(), "{name} refuses {example}: {held:?}");
        }
        let instances = refused[*name].as_array().unwrap();
        assert!(!instances.is_empty(), "{name} has no refused instance");
        for instance in instances {
            let held = greetings::check(name, instance);
            assert!(
                matches!(held, Err(weir_instance::Refused::Failed { .. })),
                "{name} does not refuse {instance}: {held:?}"
            );
        }
    }
}
