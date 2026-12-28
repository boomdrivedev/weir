//! A refused call names the Worker's check, an answer of the wrong shape
//! fails the call, no error message contains a credential, a busy status
//! fails `Busy` whatever its body, and only a call that did not reach the
//! Worker or found it busy may be called again later
//! (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff,
//! weirs-retry-policy-is-the-familys-backon).

use std::time::Duration;

use serde_json::json;
use weir_bounded::Halt;

use super::calls::{LIMIT, TIME};
use super::key::rfc_8032_key;
use super::statement::example;
use super::worker::{Answer, Worker};
use crate::calls::ask_sync_token;
use crate::policy::Policy;
use crate::{attach, Call, CallError, Failure, KeyError, Origin, SyncToken};

/// Asks the Worker for a sync token for `test_atlas`, which it does not
/// give.
async fn ask(worker: &Worker) -> CallError {
    asked(worker).await.unwrap_err()
}

/// Asks the Worker for a sync token for `test_atlas`, under a test's
/// policy of three tries, so a try the policy would try again shows.
async fn asked(worker: &Worker) -> Result<SyncToken, CallError> {
    let origin = Origin::read(&worker.origin).unwrap();
    ask_sync_token(
        &example(),
        &origin,
        &rfc_8032_key(),
        "test_atlas",
        TIME,
        &Halt::default(),
        LIMIT,
        &Policy::fixed(3, Duration::from_millis(20)),
    )
    .await
}

#[tokio::test]
async fn a_statement_refused() {
    let worker = Worker::start(vec![Answer::Json(
        401,
        json!({"refused": "statement", "words": "The statement was not taken."}),
    )]);
    let error = ask(&worker).await;
    assert_eq!(
        error.failure(),
        Some(&Failure::Refused {
            status: 401,
            refused: "statement".into(),
            words: "The statement was not taken.".into(),
        })
    );
    let words = error.to_string();
    for part in [
        "the sync token call",
        "401",
        "statement",
        "The statement was not taken.",
        &worker.origin,
    ] {
        assert!(words.contains(part), "{words} names no {part}");
    }
}

#[tokio::test]
async fn a_removed_hosts_ask() {
    let worker = Worker::start(vec![Answer::Json(
        401,
        json!({"refused": "removed", "words": "The host was removed."}),
    )]);
    let error = ask(&worker).await;
    assert_eq!(
        error.failure(),
        Some(&Failure::Refused {
            status: 401,
            refused: "removed".into(),
            words: "The host was removed.".into(),
        })
    );
    let words = error.to_string();
    for part in [
        "the sync token call",
        "401",
        "`removed`",
        "The host was removed.",
    ] {
        assert!(words.contains(part), "{words} names no {part}");
    }
}

#[tokio::test]
async fn a_drive_refused() {
    let words = "the host's account holds no drive by this id; ask for an identity of a drive of the host's account";
    let worker = Worker::start(vec![Answer::Json(
        404,
        json!({"refused": "drive", "words": words}),
    )]);
    let error = ask(&worker).await;
    assert_eq!(
        error.failure(),
        Some(&Failure::Refused {
            status: 404,
            refused: "drive".into(),
            words: words.into(),
        })
    );
    let said = error.to_string();
    for part in ["the sync token call", "404", "`drive`", words] {
        assert!(said.contains(part), "{said} names no {part}");
    }
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert_eq!(worker.requests().len(), 1, "the call was tried again");
    assert!(!error.is_tried_again(), "{error:?}");
}

#[tokio::test]
async fn an_answer_of_another_form() {
    let worker = Worker::start(vec![Answer::Json(
        200,
        json!({"token": "bds1.abc", "store": "test_atlas"}),
    )]);
    let error = ask(&worker).await;
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(words.contains("the sync token call"), "{words}");
    assert!(!words.contains("abc"), "{words}");
}

#[tokio::test]
async fn a_property_that_the_pinned_version_lacks() {
    let worker = Worker::start(vec![Answer::Json(
        200,
        json!({
            "token": "bds1.abc",
            "store": "test_atlas",
            "expires_at": "2026-12-01T10:15:00Z",
            "colour": "green"
        }),
    )]);
    let token = asked(&worker).await.unwrap();
    assert_eq!(token.token(), "bds1.abc");
    assert_eq!(token.store(), "test_atlas");
}

#[tokio::test]
async fn a_refusal_with_a_property_that_the_pinned_version_lacks() {
    let worker = Worker::start(vec![Answer::Json(
        403,
        json!({"refused": "removed", "words": "The host was removed.", "colour": "green"}),
    )]);
    let error = attach(
        &example(),
        &worker.origin,
        "bda1.acct.code.secret",
        &rfc_8032_key(),
        "studio",
        &Halt::default(),
    )
    .await
    .unwrap_err();
    let words = error.to_string();
    for part in ["the attach", "403", "`removed`", "The host was removed."] {
        assert!(words.contains(part), "{words} names no {part}");
    }
}

#[tokio::test]
async fn another_status_with_no_refusal() {
    let worker = Worker::start(vec![Answer::Raw(500, Vec::new(), b"<html>".to_vec())]);
    let error = ask(&worker).await;
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    assert!(error.to_string().contains("500"), "{error}");
}

#[tokio::test]
async fn a_busy_status_whatever_its_body() {
    for status in [429, 502, 503, 504] {
        let busy = || {
            Answer::Json(
                status,
                json!({"refused": "statement", "words": "The statement was not taken."}),
            )
        };
        let worker = Worker::start(vec![busy(), busy(), busy()]);
        let error = ask(&worker).await;
        assert_eq!(
            error.failure(),
            Some(&Failure::Busy { status, wait: None }),
            "{error:?}"
        );
        let words = error.to_string();
        for part in [
            "the sync token call",
            &status.to_string(),
            "cannot answer now",
            &worker.origin,
        ] {
            assert!(words.contains(part), "{words} names no {part}");
        }
    }
}

#[tokio::test]
async fn a_redirect_is_not_followed() {
    let worker = Worker::start(vec![Answer::Raw(
        302,
        vec![("location".into(), "/host/v1/elsewhere".into())],
        Vec::new(),
    )]);
    let error = ask(&worker).await;
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    assert_eq!(worker.requests().len(), 1, "the redirect was followed");
}

#[tokio::test]
async fn an_answer_past_64_kib() {
    let long = "x".repeat(70 * 1024);
    let body = serde_json::to_vec(&json!({
        "token": long, "store": "test_atlas", "expires_at": "2026-12-01T10:15:00Z"
    }))
    .unwrap();
    let worker = Worker::start(vec![Answer::Raw(200, Vec::new(), body)]);
    let error = ask(&worker).await;
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    assert!(error.to_string().contains("64 KiB"), "{error}");
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert_eq!(worker.requests().len(), 1, "the call was tried again");
}

#[tokio::test]
async fn a_refused_attachs_error() {
    let worker = Worker::start(vec![Answer::Json(
        401,
        json!({"refused": "code", "words": "The code was not taken: take a new one from the account's page."}),
    )]);
    let error = attach(
        &example(),
        &worker.origin,
        "bda1.acct.code.secret",
        &rfc_8032_key(),
        "studio",
        &Halt::default(),
    )
    .await
    .unwrap_err();
    let request = &worker.requests()[0];
    let signature = request.json()["signature"].as_str().unwrap().to_string();
    let words = format!("{error}\n{error:?}");
    assert!(words.contains("`code`"), "{words}");
    for secret in [
        "secret",
        "bda1.acct.code",
        "Bearer",
        signature.as_str(),
        &signature[..16],
    ] {
        assert!(!words.contains(secret), "{words} holds {secret}");
    }
}

#[test]
fn a_call_tried_again() {
    let failed =
        |failure: Failure| CallError::failed(Call::SyncToken, "https://cloud.example", failure);
    let tried_again = [
        failed(Failure::Halted),
        failed(Failure::Stopped { limit: LIMIT }),
        failed(Failure::Unreached("no connection was made".into())),
        failed(Failure::Busy {
            status: 503,
            wait: None,
        }),
        failed(Failure::Busy {
            status: 429,
            wait: Some(Duration::from_secs(120)),
        }),
    ];
    for error in &tried_again {
        assert!(error.is_tried_again(), "{error:?}");
    }
    let host_toml = std::path::PathBuf::from("/state/host.toml");
    let ended = [
        failed(Failure::Refused {
            status: 401,
            refused: "key".into(),
            words: "The host's key is revoked.".into(),
        }),
        failed(Failure::Unreadable(
            "it answered 500 with no refusal".into(),
        )),
        CallError::NotAttached(host_toml.clone()),
        CallError::Key(KeyError::NoneKept(host_toml)),
        CallError::Given("the store id is refused".into()),
    ];
    for error in &ended {
        assert!(!error.is_tried_again(), "{error:?}");
    }
}
