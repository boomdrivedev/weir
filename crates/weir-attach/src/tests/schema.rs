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
            "FileDownloadsAnswer",
            "FileDownloadsRequest",
            "FileUploadsAnswer",
            "FileUploadsRequest",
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
    assert_eq!(
        definitions,
        ["expires_at", "fingerprint", "repository", "size"]
    );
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

/// The fingerprint of the five bytes `hello`.
const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

/// An uploads answer of the one file `file`.
fn uploads_answer(file: Value) -> Value {
    json!({"store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7", "files": [file]})
}

/// An uploads request of `files`.
fn uploads_request(files: Vec<Value>) -> Value {
    json!({"store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7", "files": files})
}

/// A file of `size` bytes whose fingerprint is `fingerprint`, as a request
/// names it.
fn file(fingerprint: &str, size: i64) -> Value {
    json!({"fingerprint": fingerprint, "size": size})
}

#[test]
fn a_file_not_held() {
    let answer = uploads_answer(json!({
        "fingerprint": HELLO,
        "size": 5,
        "held": false,
        "url": "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface",
        "headers": {
            "content-length": "5",
            "x-amz-checksum-sha256": "LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ="
        },
        "expires_at": "2026-12-01T10:15:00Z"
    }));
    assert!(takes("FileUploadsAnswer", &answer));
}

#[test]
fn a_file_held() {
    let answer = uploads_answer(json!({"fingerprint": HELLO, "size": 5, "held": true}));
    assert!(takes("FileUploadsAnswer", &answer));
}

#[test]
fn a_header_the_version_does_not_name() {
    let answer = |headers: Value| {
        uploads_answer(json!({
            "fingerprint": HELLO,
            "size": 5,
            "held": false,
            "url": "https://files.example/drives/d-1/files/2cf2",
            "headers": headers,
            "expires_at": "2026-12-01T10:15:00Z"
        }))
    };
    let named = json!({
        "content-length": "5",
        "x-amz-checksum-sha256": "LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ="
    });
    let mut unnamed = named.clone();
    unnamed["content-type"] = json!("application/octet-stream");
    assert!(!takes("FileUploadsAnswer", &answer(unnamed)));
    assert!(takes("FileUploadsAnswer", &answer(named)));
}

#[test]
fn a_fingerprint_in_upper_case() {
    let upper = HELLO.replace("cf", "CF");
    assert!(!takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(&upper, 5)])
    ));
    assert!(takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, 5)])
    ));
}

#[test]
fn a_negative_size() {
    assert!(!takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, -1)])
    ));
    assert!(takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, 0)])
    ));
}

#[test]
fn a_size_past_what_javascript_holds() {
    assert!(!takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, 9_007_199_254_740_992)])
    ));
    assert!(takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, 9_007_199_254_740_991)])
    ));
}

#[test]
fn too_many_files() {
    let files = |count: usize| vec![file(HELLO, 5); count];
    assert!(!takes("FileUploadsRequest", &uploads_request(files(65))));
    assert!(takes("FileUploadsRequest", &uploads_request(files(64))));
}

#[test]
fn no_file() {
    assert!(!takes("FileUploadsRequest", &uploads_request(Vec::new())));
}

/// A downloads answer of the one file `file`.
fn downloads_answer(file: Value) -> Value {
    json!({"store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7", "files": [file]})
}

/// A downloads request of `files`.
fn downloads_request(files: Vec<Value>) -> Value {
    json!({"store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7", "files": files})
}

#[test]
fn a_downloads_answer_of_a_held_file() {
    let answer = downloads_answer(json!({
        "fingerprint": HELLO,
        "size": 5,
        "held": true,
        "url": "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface",
        "expires_at": "2026-12-01T10:15:00Z"
    }));
    assert!(takes("FileDownloadsAnswer", &answer));
}

#[test]
fn a_downloads_answer_of_a_file_not_held() {
    let answer = downloads_answer(json!({"fingerprint": HELLO, "size": 5, "held": false}));
    assert!(takes("FileDownloadsAnswer", &answer));
}

#[test]
fn a_downloads_answer_with_headers() {
    let answer = downloads_answer(json!({
        "fingerprint": HELLO,
        "size": 5,
        "held": true,
        "url": "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface",
        "headers": {"content-length": "5"},
        "expires_at": "2026-12-01T10:15:00Z"
    }));
    assert!(!takes("FileDownloadsAnswer", &answer));
}

#[test]
fn download_requests_of_another_form() {
    let upper = HELLO.replace("cf", "CF");
    let refused = [
        ("no file", Vec::new()),
        ("65 files", vec![file(HELLO, 5); 65]),
        ("a fingerprint in upper case", vec![file(&upper, 5)]),
        ("a size of -1", vec![file(HELLO, -1)]),
        (
            "a size of 9007199254740992",
            vec![file(HELLO, 9_007_199_254_740_992)],
        ),
    ];
    for (case, files) in refused {
        assert!(
            !takes("FileDownloadsRequest", &downloads_request(files)),
            "{case}"
        );
    }
    assert!(takes(
        "FileDownloadsRequest",
        &downloads_request(vec![file(HELLO, 5); 64])
    ));
}

#[test]
fn the_refusals_of_a_token_and_of_a_removed_host() {
    for refused in ["token", "removed"] {
        let refusal = json!({"refused": refused, "words": "Refused."});
        assert!(takes("Refusal", &refusal), "{refused}");
    }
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
