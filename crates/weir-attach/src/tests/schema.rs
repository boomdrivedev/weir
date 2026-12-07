//! The calls' bodies, defined by the JSON Schemas in the crate's `schema`
//! folder: each is closed to unknown fields and carries the limits that
//! the Worker checks
//! (a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins).

use std::path::PathBuf;

use serde_json::{json, Value};
use weir_schema::{check_schema, read_schema, Form, Schema};

/// The folder of the crate's call schemas.
pub(crate) fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema")
}

/// The crate's call schemas, read and checked by weir's generator.
fn schema() -> Schema {
    let tree = read_schema(&folder()).unwrap();
    match check_schema(&tree, Form::Calls) {
        Ok(schema) => schema,
        Err(refusals) => panic!("the schema of calls is refused: {refusals:#?}"),
    }
}

/// Whether `instance` passes the version 1 JSON Schema of `body`, read from
/// the schema's files with the shared definitions registered locally, so
/// nothing is fetched.
fn takes(body: &str, instance: &Value) -> bool {
    let schema = schema();
    let version = &schema.versions[0];
    let registry = jsonschema::Registry::new()
        .add(
            "json-schema:///v1/shared.schema.json",
            version.shared.clone().unwrap(),
        )
        .unwrap()
        .prepare()
        .unwrap();
    let file = version
        .events
        .iter()
        .find(|file| file.name == body)
        .unwrap_or_else(|| panic!("version 1 holds no body {body}"));
    jsonschema::options()
        .with_registry(&registry)
        .with_base_uri(format!("json-schema:///v1/{body}.schema.json"))
        .build(&file.schema)
        .unwrap()
        .is_valid(instance)
}

#[test]
fn the_schema_read() {
    let schema = schema();
    assert_eq!(schema.form, Form::Calls);
    let numbers: Vec<u32> = schema.versions.iter().map(|v| v.number).collect();
    assert_eq!(numbers, [1]);
    let version = &schema.versions[0];
    let bodies: Vec<&str> = version.events.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(
        bodies,
        [
            "AttachAnswer",
            "AttachRequest",
            "ForgeTokenAnswer",
            "ForgeTokenRequest",
            "Refusal",
            "SyncTokenAnswer",
            "SyncTokenRequest"
        ]
    );
    let shared = version.shared.as_ref().unwrap();
    let mut definitions: Vec<&String> = shared["$defs"].as_object().unwrap().keys().collect();
    definitions.sort();
    assert_eq!(definitions, ["expires_at", "repository"]);
    for body in &version.events {
        let examples = body.schema["examples"].as_array().unwrap();
        assert!(!examples.is_empty(), "{} gives no example", body.name);
        for example in examples {
            assert!(
                takes(&body.name, example),
                "{} refuses {example}",
                body.name
            );
        }
    }
}

#[test]
fn a_field_the_version_does_not_name() {
    let instance = json!({"repository": "example/app", "drive": "d-1"});
    assert!(!takes("ForgeTokenRequest", &instance));
    assert!(takes(
        "ForgeTokenRequest",
        &json!({"repository": "example/app"})
    ));
}

#[test]
fn a_drive_with_no_name() {
    let answer = json!({
        "host": "hst-21fe31dfa154a261626bf854046fd227",
        "account": "acct-1",
        "drives": [{"id": "7c9e6679-7425-40de-944b-e07fc1f90ae7"}]
    });
    assert!(takes("AttachAnswer", &answer));
}

#[test]
fn an_empty_machine() {
    let request = |machine: &str| {
        json!({
            "key": "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo",
            "machine": machine,
            "signature": "AAAA"
        })
    };
    assert!(!takes("AttachRequest", &request("")));
    assert!(!takes("AttachRequest", &request(&"m".repeat(256))));
    assert!(takes("AttachRequest", &request(&"m".repeat(255))));
}

#[test]
fn a_refusal_of_no_check() {
    let refusal = |refused: &str| json!({"refused": refused, "words": "Refused."});
    assert!(!takes("Refusal", &refusal("expired")));
    assert!(takes("Refusal", &refusal("lapsed")));
}

#[test]
fn the_committed_rust() {
    let rust = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/bodies");
    let outputs = weir_schema::Outputs {
        form: Form::Calls,
        rust: Some(&rust),
        typescript: None,
    };
    let differences = weir_schema::check(&folder(), &outputs).unwrap();
    let named: Vec<String> = differences.iter().map(ToString::to_string).collect();
    assert_eq!(
        named,
        Vec::<String>::new(),
        "`weir schema gen crates/weir-attach/schema --calls --rust crates/weir-attach/src/bodies` writes it again"
    );
}
