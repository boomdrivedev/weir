//! The test schema of calls' generated Rust, built with serde and
//! serde_json alone: each body reads its examples and writes them back, and
//! refuses a field its schema does not name
//! (a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins).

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
