//! Each body is checked against its version 1 JSON Schema, which the
//! generated Rust holds
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).

use serde_json::{json, Value};

use crate::bodies::{check, v1, Body};

/// The text of a body's file, as the generated Rust holds it.
fn file(body: Body) -> &'static str {
    v1::SCHEMA
        .files
        .iter()
        .find(|(name, _)| *name == body.name())
        .map(|(_, text)| *text)
        .unwrap_or_else(|| panic!("version 1 holds no body {}", body.name()))
}

#[test]
fn the_check_holds_each_body_to_its_version() {
    for body in Body::ALL {
        let schema: Value = serde_json::from_str(file(body)).unwrap();
        let examples = schema["examples"].as_array().unwrap();
        assert!(!examples.is_empty(), "{} gives no example", body.name());
        for example in examples {
            assert_eq!(check(body, example), Ok(()), "{}: {example}", body.name());
        }
    }
    let refused = check(
        Body::ForgeTokenRequest,
        &json!({"repository": "example/app", "drive": "d-1"}),
    )
    .unwrap_err();
    assert!(refused.contains("ForgeTokenRequest"), "{refused}");
    assert!(refused.contains("additionalProperties"), "{refused}");
    let secret = check(
        Body::SyncTokenAnswer,
        &json!({"token": "bds1.secret", "store": "test_atlas"}),
    )
    .unwrap_err();
    assert!(!secret.contains("secret"), "{secret}");
}
