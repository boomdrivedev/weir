//! A sync token request and a forge token request each send their one
//! field under a fresh statement, and every body sent passes its schema
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).

use std::time::Duration;

use serde_json::json;
use weir_bounded::Halt;

use super::key::rfc_8032_key;
use super::statement::{example, verifies};
use super::worker::{Answer, Worker};
use crate::bodies::{check, Body};
use crate::calls::{ask_forge_token, ask_sync_token};
use crate::policy::Policy;
use crate::{attach, Origin};

/// The time of the tests' statements, in whole Unix seconds.
pub(crate) const TIME: i64 = 1_796_000_000;

/// The timeout of the tests' requests.
pub(crate) const LIMIT: Duration = Duration::from_secs(5);

/// The Worker's answer to a forge token request for `example/app`.
fn forge_answer() -> Answer {
    Answer::Json(
        200,
        json!({
            "repository": "example/app",
            "token": "forge-token-of-the-test",
            "expires_at": "2026-12-01T11:00:00Z"
        }),
    )
}

#[tokio::test]
async fn a_forge_tokens_ask() {
    let worker = Worker::start(vec![forge_answer()]);
    let origin = Origin::read(&worker.origin).unwrap();
    ask_forge_token(
        &example(),
        &origin,
        &rfc_8032_key(),
        "example/app",
        TIME,
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap();
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.path, "/host/v1/forge-token");
    assert_eq!(request.body, br#"{"repository":"example/app"}"#);
    let header = request.header("authorization").unwrap();
    let statement = header.strip_prefix("ExampleHost ").unwrap();
    let parts: Vec<&str> = statement.split('.').collect();
    assert_eq!(parts.len(), 4, "{statement}");
    assert_eq!(parts[0], "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo");
    assert_eq!(parts[1], "1796000000");
    use base64::Engine;
    let nonce = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(parts[2])
        .unwrap();
    let mut message = b"example.v1 forge token".to_vec();
    for field in [
        worker.origin.as_bytes(),
        &rfc_8032_key().public(),
        b"1796000000",
        &nonce,
        b"example/app",
    ] {
        message.push(0);
        message.extend_from_slice(field);
    }
    assert!(verifies(parts[3], &message));
}

#[tokio::test]
async fn a_forge_token_given() {
    let worker = Worker::start(vec![forge_answer()]);
    let origin = Origin::read(&worker.origin).unwrap();
    let token = ask_forge_token(
        &example(),
        &origin,
        &rfc_8032_key(),
        "example/app",
        TIME,
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap();
    assert_eq!(token.repository(), "example/app");
    assert_eq!(token.token(), "forge-token-of-the-test");
    assert_eq!(token.ends().unix_timestamp(), 1_796_122_800);
    let debug = format!("{token:?}");
    assert!(!debug.contains("forge-token-of-the-test"), "{debug}");
    for repository in [
        "example",
        "example/app/x",
        "ex ample/app",
        "example/\0app",
        "",
    ] {
        let error = ask_forge_token(
            &example(),
            &origin,
            &rfc_8032_key(),
            repository,
            TIME,
            &Halt::default(),
            LIMIT,
            &Policy::default(),
        )
        .await
        .unwrap_err();
        assert!(error.failure().is_none(), "{repository}: {error:?}");
    }
    assert_eq!(
        worker.requests().len(),
        1,
        "a repository not owner/name was sent"
    );
}

#[tokio::test]
async fn the_bodies_of_the_three_calls() {
    let worker = Worker::start(vec![
        Answer::Json(
            200,
            json!({"host": "hst-21fe31dfa154a261626bf854046fd227", "account": "acct-1", "drives": []}),
        ),
        Answer::Json(
            200,
            json!({"token": "bds1.abc", "store": "test_atlas", "expires_at": "2026-12-01T10:15:00Z"}),
        ),
        forge_answer(),
    ]);
    let (labels, key, halt) = (example(), rfc_8032_key(), Halt::default());
    let origin = Origin::read(&worker.origin).unwrap();
    attach(
        &labels,
        &worker.origin,
        "bda1.acct.code.secret",
        &key,
        "studio",
        &halt,
    )
    .await
    .unwrap();
    ask_sync_token(
        &labels,
        &origin,
        &key,
        "test_atlas",
        TIME,
        &halt,
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap();
    ask_forge_token(
        &labels,
        &origin,
        &key,
        "example/app",
        TIME,
        &halt,
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap();
    let requests = worker.requests();
    assert_eq!(requests.len(), 3);
    for (request, body) in requests.iter().zip([
        Body::AttachRequest,
        Body::SyncTokenRequest,
        Body::ForgeTokenRequest,
    ]) {
        assert_eq!(check(body, &request.json()), Ok(()), "{}", body.name());
    }
    assert_eq!(requests[1].json(), json!({"store": "test_atlas"}));
}

/// A call runs on its caller's runtime of one thread: it starts no thread
/// and runs no blocking task of the crate's own that the runtime would
/// wait on
/// (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy).
#[tokio::test(flavor = "current_thread")]
async fn a_call_on_a_runtime_of_one_thread() {
    let worker = Worker::start(vec![Answer::Json(
        200,
        json!({"token": "bds1.abc", "store": "test_atlas", "expires_at": "2026-12-01T10:15:00Z"}),
    )]);
    let origin = Origin::read(&worker.origin).unwrap();
    let token = ask_sync_token(
        &example(),
        &origin,
        &rfc_8032_key(),
        "test_atlas",
        TIME,
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap();
    assert_eq!(token.token(), "bds1.abc");
    assert_eq!(token.store(), "test_atlas");
}
