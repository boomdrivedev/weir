//! An attach sends the code, the public key, the machine's name and the
//! key's signature, and returns the host's attachment, each drive with
//! the stores that the cloud's answer gives it.

use serde_json::json;
use weir_bounded::Halt;

use super::key::rfc_8032_key;
use super::statement::{example, verifies};
use super::worker::{Answer, Worker};
use crate::{attach, write_attachment, CallError, Drive, Failure};

/// The attach code the tests use: in the form the Worker accepts, and not
/// a real credential.
const CODE: &str = "bda1.acct.code.secret";

/// The Worker's answer to an attach with RFC 8032's first test key.
fn answered(host: &str) -> Answer {
    Answer::Json(
        200,
        json!({
            "host": host,
            "account": "acct-1",
            "drives": [
                {
                    "id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
                    "name": "atlas",
                    "stores": ["notes", "ledger"]
                },
                {
                    "id": "16fd2706-8baf-433b-82eb-8c7fada847da",
                    "name": "boreas",
                    "stores": []
                }
            ]
        }),
    )
}

const HOST: &str = "hst-21fe31dfa154a261626bf854046fd227";

#[tokio::test]
async fn the_attachs_body_and_signature() {
    let worker = Worker::start(vec![answered(HOST)]);
    attach(
        &example(),
        &worker.origin,
        CODE,
        &rfc_8032_key(),
        "studio",
        &Halt::default(),
    )
    .await
    .unwrap();
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/host/v3/attach");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer bda1.acct.code.secret")
    );
    let body = request.json();
    let mut fields: Vec<&String> = body.as_object().unwrap().keys().collect();
    fields.sort();
    assert_eq!(fields, ["key", "machine", "signature"]);
    assert_eq!(body["key"], "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo");
    assert_eq!(body["machine"], "studio");
    let mut message = b"example.v1 attach".to_vec();
    for field in [
        worker.origin.as_bytes(),
        b"sha256:cedec921e8cca17a5784562d25ee01702d7db4329d8ede993eb85c2a3e77a348",
        &rfc_8032_key().public(),
    ] {
        message.push(0);
        message.extend_from_slice(field);
    }
    assert!(verifies(body["signature"].as_str().unwrap(), &message));
}

#[tokio::test]
async fn a_code_that_cannot_be_sent() {
    let worker = Worker::start(vec![answered(HOST)]);
    for code in [
        "",
        "bda1 secret",
        "bda1.secret\n",
        "bda1\tsecret",
        "bda1.\u{7f}secret",
    ] {
        let error = attach(
            &example(),
            &worker.origin,
            code,
            &rfc_8032_key(),
            "studio",
            &Halt::default(),
        )
        .await
        .unwrap_err();
        assert!(matches!(error, CallError::Given(_)), "{error:?}");
        let words = format!("{error} {error:?}");
        assert!(words.contains("cannot be sent"), "{words}");
        assert!(!words.contains("secret"), "{words}");
    }
    assert!(worker.requests().is_empty(), "a code was sent");
}

#[tokio::test]
async fn an_attach_answered() {
    let worker = Worker::start(vec![answered(HOST)]);
    let attachment = attach(
        &example(),
        &worker.origin,
        CODE,
        &rfc_8032_key(),
        "studio",
        &Halt::default(),
    )
    .await
    .unwrap();
    assert_eq!(attachment.host_id, HOST);
    assert_eq!(attachment.account_id, "acct-1");
    assert_eq!(attachment.cloud_origin.as_str(), worker.origin);
    assert_eq!(
        attachment.drives,
        [
            Drive {
                id: "7c9e6679-7425-40de-944b-e07fc1f90ae7".into(),
                name: Some("atlas".into()),
                stores: Some(vec!["notes".into(), "ledger".into()]),
            },
            Drive {
                id: "16fd2706-8baf-433b-82eb-8c7fada847da".into(),
                name: Some("boreas".into()),
                stores: Some(Vec::new()),
            },
        ]
    );
    assert!(attachment.tools.is_empty());
}

#[tokio::test]
async fn another_host_named() {
    let other = "hst-00000000000000000000000000000000";
    let worker = Worker::start(vec![answered(other)]);
    let error = attach(
        &example(),
        &worker.origin,
        CODE,
        &rfc_8032_key(),
        "studio",
        &Halt::default(),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(words.contains(other) && words.contains(HOST), "{words}");
}

#[tokio::test]
async fn the_attach_writes_each_drives_stores() {
    let worker = Worker::start(vec![answered(HOST)]);
    let attachment = attach(
        &example(),
        &worker.origin,
        CODE,
        &rfc_8032_key(),
        "studio",
        &Halt::default(),
    )
    .await
    .unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    write_attachment(&path, &attachment).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let tables: Vec<&str> = text.split("[[drives]]").skip(1).collect();
    assert_eq!(tables.len(), 2, "{text}");
    let stores = |table: &str| -> Vec<String> {
        table
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("stores"))
            .map(str::to_string)
            .collect()
    };
    assert!(tables[0].contains("name = \"atlas\""), "{text}");
    assert_eq!(
        stores(tables[0]),
        [r#"stores = ["notes", "ledger"]"#],
        "{text}"
    );
    assert!(tables[1].contains("name = \"boreas\""), "{text}");
    assert_eq!(stores(tables[1]), ["stores = []"], "{text}");
}
