//! The two calls of a device sign-in: each sends its one field with no
//! `Authorization`, tries again under the sync token call's policy, and
//! holds no secret in its words
//! (a-machine-attaches-once-through-weir-attach-for-every-tool,
//! weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
//! no-record-of-weirs-holds-a-secret).

use std::time::Duration;

use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::Halt;
use zeroize::Zeroizing;

use super::calls::LIMIT;
use super::worker::{Answer, Worker};
use crate::policy::Policy;
use crate::sign_in::{ask_attach_code, ask_sign_in_code, SignIn};
use crate::{CallError, Failure, Origin};

/// The sign-in code that the tests' Worker gives.
pub(crate) const SIGN_IN_CODE: &str = "WDJB-MJHT";

/// The sign-in's secret that the tests' Worker gives: 43 characters of
/// base64url, and no real credential.
pub(crate) const SIGN_IN_SECRET: &str = "c2lnbi1pbi1zZWNyZXQtb2YtdGhlLXRlc3RzLTEyMzQ";

/// The secret of the attach code that the tests' Worker gives.
pub(crate) const ATTACH_SECRET: &str = "YXR0YWNoLWNvZGUtb2YtdGhlLXRlc3RzLTU2Nzg5MDE";

/// The attach code of the account `account` that the tests' Worker gives.
pub(crate) fn attach_code(account: &str) -> String {
    format!("bda1.{account}.code-1.{ATTACH_SECRET}")
}

/// The body of a sign-in code whose confirm page is at `origin`.
fn sign_in_body(origin: &str) -> Value {
    json!({
        "code": SIGN_IN_CODE,
        "secret": SIGN_IN_SECRET,
        "address": format!("{origin}/confirm"),
        "link": format!("{origin}/confirm?code={SIGN_IN_CODE}"),
        "lapses_at": "2026-12-18T10:10:00Z",
        "interval": 5
    })
}

/// The Worker's answer giving a sign-in code whose confirm page is at
/// `origin`.
pub(crate) fn sign_in_answer(origin: &str) -> Answer {
    Answer::Json(200, sign_in_body(origin))
}

/// The Worker's answer to an ask for an attach code: `code`, or none while
/// the sign-in waits.
pub(crate) fn attach_code_answer(code: Option<&str>) -> Answer {
    Answer::Json(
        200,
        json!({"code": code, "lapses_at": "2026-12-18T10:14:30Z"}),
    )
}

/// The Worker's refusal `refused` of a call, with `words`.
pub(crate) fn refusal(refused: &str, words: &str) -> Answer {
    Answer::Json(403, json!({"refused": refused, "words": words}))
}

/// A test's policy of three tries, 20 ms apart.
fn short() -> Policy {
    Policy::fixed(3, Duration::from_millis(20))
}

/// Asks `worker` for a sign-in code for the machine `studio`.
async fn sign_in(worker: &Worker) -> Result<SignIn, CallError> {
    let origin = Origin::read(&worker.origin).unwrap();
    ask_sign_in_code(&origin, "studio", &Halt::default(), LIMIT, &short()).await
}

/// A sign-in that waits, given by a Worker of its own.
async fn waiting() -> SignIn {
    let worker = Worker::given(|origin| vec![sign_in_answer(origin)]);
    sign_in(&worker).await.unwrap()
}

/// Asks `worker` for the attach code of a sign-in that waits.
async fn code(worker: &Worker) -> Result<Option<Zeroizing<String>>, CallError> {
    let origin = Origin::read(&worker.origin).unwrap();
    ask_attach_code(&origin, &waiting().await, &Halt::default(), LIMIT, &short()).await
}

#[tokio::test]
async fn a_sign_in_code_asked_for() {
    let worker = Worker::given(|origin| vec![sign_in_answer(origin)]);
    let given = sign_in(&worker).await.unwrap();
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path, "/host/v7/sign-in-code");
    assert_eq!(requests[0].body, br#"{"machine":"studio"}"#);
    assert_eq!(requests[0].header("authorization"), None);
    let confirm = given.confirm();
    assert_eq!(confirm.code, SIGN_IN_CODE);
    assert_eq!(confirm.address, format!("{}/confirm", worker.origin));
    assert_eq!(
        confirm.link,
        format!("{}/confirm?code={SIGN_IN_CODE}", worker.origin)
    );
    assert_eq!(
        confirm.lapses,
        OffsetDateTime::parse("2026-12-18T10:10:00Z", &Rfc3339).unwrap()
    );
    assert_eq!(given.interval(), Duration::from_secs(5));
}

#[tokio::test]
async fn a_confirm_page_at_another_origin() {
    for field in ["address", "link"] {
        let worker = Worker::given(|origin| {
            let mut body = sign_in_body(origin);
            body[field] = sign_in_body("https://other.example")[field].clone();
            vec![Answer::Json(200, body)]
        });
        let error = sign_in(&worker).await.unwrap_err();
        assert!(
            matches!(error.failure(), Some(Failure::Unreadable(_))),
            "{error:?}"
        );
        let words = error.to_string();
        for part in [
            "the sign-in code call",
            "https://other.example",
            &worker.origin,
        ] {
            assert!(words.contains(part), "{words} names no {part}");
        }
        assert!(!words.contains(SIGN_IN_CODE), "{words}");
    }
}

#[tokio::test]
async fn a_sign_in_that_waits() {
    let worker = Worker::start(vec![attach_code_answer(None)]);
    assert!(code(&worker).await.unwrap().is_none());
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path, "/host/v7/attach-code");
    assert_eq!(requests[0].json(), json!({"secret": SIGN_IN_SECRET}));
    assert_eq!(requests[0].header("authorization"), None);
}

#[tokio::test]
async fn a_sign_in_confirmed() {
    let given = attach_code("acct-1");
    let worker = Worker::start(vec![attach_code_answer(Some(&given))]);
    let read = code(&worker).await.unwrap().unwrap();
    assert_eq!(read.as_str(), given);
}

#[tokio::test]
async fn a_busy_worker_at_a_sign_in() {
    let worker = Worker::given(|origin| {
        vec![
            Answer::Raw(503, Vec::new(), b"{}".to_vec()),
            sign_in_answer(origin),
        ]
    });
    let given = sign_in(&worker).await.unwrap();
    assert_eq!(given.confirm().code, SIGN_IN_CODE);
    assert_eq!(worker.requests().len(), 2);
}

#[tokio::test]
async fn a_sign_in_code_that_lapsed() {
    let worker = Worker::start(vec![refusal("lapsed", "The sign-in code lapsed.")]);
    let error = code(&worker).await.unwrap_err();
    assert_eq!(worker.requests().len(), 1, "the ask was tried again");
    let words = error.to_string();
    for part in [
        "the attach code call",
        "403",
        "`lapsed`",
        "The sign-in code lapsed.",
    ] {
        assert!(words.contains(part), "{words} names no {part}");
    }
}

#[tokio::test]
async fn the_words_of_a_sign_in_that_fails() {
    let given = attach_code("acct-1");
    // An address of this machine where nothing listens.
    let nowhere = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        Origin::read(&format!("http://{}", listener.local_addr().unwrap())).unwrap()
    };
    let sign_in_of = waiting().await;
    let mut texts = vec![format!("{sign_in_of:?}")];
    let mut said = |error: CallError| texts.extend([error.to_string(), format!("{error:?}")]);
    for answer in [
        refusal("body", "The body was not taken."),
        // A body of another form, which holds the secret.
        Answer::Json(200, json!({"secret": SIGN_IN_SECRET, "code": 1})),
    ] {
        said(sign_in(&Worker::start(vec![answer])).await.unwrap_err());
    }
    for answer in [
        refusal("lapsed", "The sign-in code lapsed."),
        // A body of another form, which holds the attach code.
        Answer::Json(200, json!({"code": given})),
    ] {
        said(code(&Worker::start(vec![answer])).await.unwrap_err());
    }
    let halt = Halt::default();
    said(
        ask_sign_in_code(&nowhere, "studio", &halt, LIMIT, &short())
            .await
            .unwrap_err(),
    );
    said(
        ask_attach_code(&nowhere, &sign_in_of, &halt, LIMIT, &short())
            .await
            .unwrap_err(),
    );
    assert_eq!(texts.len(), 13);
    for text in texts {
        for secret in [SIGN_IN_SECRET, given.as_str(), ATTACH_SECRET] {
            assert!(!text.contains(secret), "{text} holds a secret");
        }
    }
}
