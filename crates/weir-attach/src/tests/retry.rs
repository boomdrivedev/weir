//! The sync token, forge token, file uploads and file downloads calls and
//! the follow's read try again under one policy, each try of a token call
//! or of the follow's read with a statement of its own and each file
//! uploads and file downloads try with the same sync token, waiting as long
//! as the cloud's `Retry-After` names within the policy's bound; a refusal
//! and the attach make one try
//! (weirs-retry-policy-is-the-familys-backon,
//! every-call-to-a-remote-runs-under-one-retry-policy,
//! a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).

use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::json;
use weir_bounded::Halt;

use super::calls::{LIMIT, TIME};
use super::follows::releases;
use super::key::rfc_8032_key;
use super::statement::{example, verifies};
use super::worker::{Answer, Request, Worker};
use crate::calls::{
    ask_file_downloads, ask_file_uploads, ask_follow_releases, ask_forge_token, ask_sync_token,
};
use crate::policy::Policy;
use crate::{
    attach, CallError, Failure, FileDownload, FileDownloads, FileUpload, FileUploads, Origin,
    StoreFile, SyncToken,
};

/// The Worker's answer giving a sync token for `test_atlas`.
fn token() -> Answer {
    Answer::Json(
        200,
        json!({"token": "bds1.abc", "store": "test_atlas", "expires_at": "2026-12-01T10:15:00Z"}),
    )
}

/// An answer of `status` whose `Retry-After` is `wait`.
fn wait(status: u16, wait: &str) -> Answer {
    Answer::Raw(
        status,
        vec![("retry-after".into(), wait.into())],
        b"{}".to_vec(),
    )
}

/// A test's policy of `tries` tries and waits of 20 ms.
fn short(tries: usize) -> Policy {
    Policy::fixed(tries, Duration::from_millis(20))
}

/// Asks `worker` for a sync token for `test_atlas` under `policy`.
async fn ask_sync(worker: &Worker, policy: &Policy) -> Result<SyncToken, CallError> {
    let origin = Origin::read(&worker.origin).unwrap();
    ask_sync_token(
        &example(),
        &origin,
        &rfc_8032_key(),
        "test_atlas",
        TIME,
        &Halt::default(),
        LIMIT,
        policy,
    )
    .await
}

/// Asks `worker` for a forge token for `example/app` under `policy`.
async fn ask_forge(worker: &Worker, policy: &Policy) -> CallError {
    let origin = Origin::read(&worker.origin).unwrap();
    ask_forge_token(
        &example(),
        &origin,
        &rfc_8032_key(),
        "example/app",
        TIME,
        &Halt::default(),
        LIMIT,
        policy,
    )
    .await
    .unwrap_err()
}

/// The file `hello`, of five bytes.
fn hello() -> StoreFile {
    StoreFile::new(
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
        5,
    )
}

/// Asks `worker` for the upload of [`hello`] on the sync token `token` of
/// `test_atlas` under `policy`.
async fn ask_uploads(
    worker: &Worker,
    token: &str,
    policy: &Policy,
) -> Result<FileUploads, CallError> {
    let origin = Origin::read(&worker.origin).unwrap();
    let ends = time::OffsetDateTime::from_unix_timestamp(TIME).unwrap();
    ask_file_uploads(
        &origin,
        &SyncToken::new(token, "test_atlas", ends),
        &[hello()],
        &Halt::default(),
        LIMIT,
        policy,
    )
    .await
}

/// Asks `worker` for the download of [`hello`] on the sync token `token`
/// of `test_atlas` under `policy`.
async fn ask_downloads(
    worker: &Worker,
    token: &str,
    policy: &Policy,
) -> Result<FileDownloads, CallError> {
    let origin = Origin::read(&worker.origin).unwrap();
    let ends = time::OffsetDateTime::from_unix_timestamp(TIME).unwrap();
    ask_file_downloads(
        &origin,
        &SyncToken::new(token, "test_atlas", ends),
        &[hello()],
        &Halt::default(),
        LIMIT,
        policy,
    )
    .await
}

/// The requests `worker` received, once a late one would have come.
fn received(worker: &Worker) -> Vec<Request> {
    std::thread::sleep(Duration::from_millis(100));
    worker.requests()
}

/// The time and the nonce of a sync token request's statement, once its
/// signature verifies under RFC 8032's first test key.
fn signed(request: &Request, origin: &str) -> (i64, Vec<u8>) {
    let header = request.header("authorization").unwrap();
    let statement = header.strip_prefix("ExampleHost ").unwrap();
    let parts: Vec<&str> = statement.split('.').collect();
    assert_eq!(parts.len(), 4, "{statement}");
    let nonce = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
    let mut message = b"example.v1 sync".to_vec();
    for field in [
        origin.as_bytes(),
        &rfc_8032_key().public(),
        parts[1].as_bytes(),
        &nonce,
        b"test_atlas",
    ] {
        message.push(0);
        message.extend_from_slice(field);
    }
    assert!(verifies(parts[3], &message), "{statement}");
    (parts[1].parse().unwrap(), nonce)
}

#[tokio::test]
async fn a_busy_worker() {
    let worker = Worker::start(vec![Answer::Raw(503, Vec::new(), b"{}".to_vec()), token()]);
    let token = ask_sync(&worker, &Policy::default()).await.unwrap();
    assert_eq!(token.token(), "bds1.abc");
    assert_eq!(received(&worker).len(), 2);
}

#[tokio::test]
async fn a_worker_busy_to_the_end() {
    let busy = || Answer::Raw(502, Vec::new(), b"<html>".to_vec());
    let worker = Worker::start(vec![busy(), busy(), busy()]);
    let error = ask_forge(&worker, &short(3)).await;
    assert_eq!(received(&worker).len(), 3);
    assert_eq!(
        error.failure(),
        Some(&Failure::Busy {
            status: 502,
            wait: None
        }),
        "{error:?}"
    );
    assert!(error.is_tried_again(), "{error:?}");
    let words = error.to_string();
    for part in [
        "the forge token call",
        "502",
        "; the call made 3 tries",
        &worker.origin,
    ] {
        assert!(words.contains(part), "{words} names no {part}");
    }
}

#[tokio::test]
async fn two_tries_two_statements() {
    let worker = Worker::start(vec![Answer::Raw(503, Vec::new(), b"{}".to_vec()), token()]);
    ask_sync(&worker, &Policy::default()).await.unwrap();
    let requests = received(&worker);
    assert_eq!(requests.len(), 2);
    let (first, second) = (
        signed(&requests[0], &worker.origin),
        signed(&requests[1], &worker.origin),
    );
    assert_ne!(first.1, second.1, "the nonce was sent twice");
    assert!(first.0 >= TIME, "{} is before the caller's time", first.0);
    assert!(
        second.0 >= first.0,
        "the second try's time, {}, is before the first's, {}",
        second.0,
        first.0
    );
}

#[tokio::test]
async fn a_wait_the_cloud_names() {
    let worker = Worker::start(vec![wait(429, "1"), token()]);
    let token = ask_sync(&worker, &short(5)).await.unwrap();
    assert_eq!(token.token(), "bds1.abc");
    let requests = received(&worker);
    assert_eq!(requests.len(), 2);
    let answered = requests[0].answered.expect("the first answer");
    assert!(
        requests[1].at >= answered + Duration::from_secs(1),
        "the second try came {:?} after the first answer",
        requests[1].at.saturating_duration_since(answered)
    );
}

#[tokio::test]
async fn a_wait_past_the_bound() {
    let worker = Worker::start(vec![wait(503, "120"), token()]);
    let began = Instant::now();
    let error = ask_sync(&worker, &Policy::default()).await.unwrap_err();
    assert!(
        began.elapsed() < Duration::from_secs(1),
        "{:?}",
        began.elapsed()
    );
    assert_eq!(
        error.failure(),
        Some(&Failure::Busy {
            status: 503,
            wait: Some(Duration::from_secs(120))
        }),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(
        words.contains("503") && words.contains("120 seconds"),
        "{words}"
    );
    assert_eq!(received(&worker).len(), 1);
}

#[tokio::test]
async fn a_refusal_tried_once() {
    let worker = Worker::start(vec![
        Answer::Json(
            401,
            json!({"refused": "statement", "words": "The statement was not taken."}),
        ),
        token(),
    ]);
    let error = ask_sync(&worker, &Policy::default()).await.unwrap_err();
    assert_eq!(received(&worker).len(), 1);
    assert!(!error.is_tried_again(), "{error:?}");
    let words = error.to_string();
    assert!(
        words.contains("401") && words.contains("statement"),
        "{words}"
    );
    assert!(!words.contains("tries"), "{words}");
}

#[tokio::test]
async fn a_servers_error_tried_once() {
    let worker = Worker::start(vec![
        Answer::Json(500, json!({"error": "internal"})),
        token(),
    ]);
    let error = ask_forge(&worker, &Policy::default()).await;
    assert_eq!(received(&worker).len(), 1);
    assert!(error.to_string().contains("500"), "{error}");
}

#[tokio::test]
async fn an_attach_answered_503() {
    let worker = Worker::start(vec![
        Answer::Raw(503, Vec::new(), b"{}".to_vec()),
        Answer::Raw(503, Vec::new(), b"{}".to_vec()),
    ]);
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
    assert_eq!(received(&worker).len(), 1);
    let words = error.to_string();
    assert!(
        words.contains("the attach") && words.contains("503"),
        "{words}"
    );
}

#[tokio::test]
async fn a_busy_worker_asked_for_uploads() {
    let worker = Worker::start(vec![
        Answer::Raw(503, Vec::new(), b"{}".to_vec()),
        Answer::Json(
            200,
            json!({"store": "test_atlas", "files": [{
                "fingerprint": hello().fingerprint(), "size": 5, "held": true
            }]}),
        ),
    ]);
    let uploads = ask_uploads(&worker, "bds1.abc", &short(5)).await.unwrap();
    assert_eq!(uploads.files(), [FileUpload::Held(hello())]);
    let requests = received(&worker);
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(request.header("authorization"), Some("Bearer bds1.abc"));
    }
}

#[tokio::test]
async fn a_token_refused() {
    let worker = Worker::start(vec![
        Answer::Json(
            401,
            json!({"refused": "token", "words": "The sync token was not taken."}),
        ),
        Answer::Raw(503, Vec::new(), b"{}".to_vec()),
    ]);
    let error = ask_uploads(&worker, "bds1.abc", &short(5))
        .await
        .unwrap_err();
    assert_eq!(received(&worker).len(), 1);
    assert_eq!(
        error.failure(),
        Some(&Failure::Refused {
            status: 401,
            refused: "token".into(),
            words: "The sync token was not taken.".into(),
        })
    );
    assert!(!error.is_tried_again(), "{error:?}");
    let words = error.to_string();
    for part in ["the file uploads call", "401", "`token`"] {
        assert!(words.contains(part), "{words} names no {part}");
    }
}

#[tokio::test]
async fn a_busy_worker_asked_for_downloads() {
    let worker = Worker::start(vec![
        Answer::Raw(503, Vec::new(), b"{}".to_vec()),
        Answer::Json(
            200,
            json!({"store": "test_atlas", "files": [{
                "fingerprint": hello().fingerprint(), "size": 5, "held": false
            }]}),
        ),
    ]);
    let downloads = ask_downloads(&worker, "bds1.abc", &short(5)).await.unwrap();
    assert_eq!(downloads.files(), [FileDownload::NotHeld(hello())]);
    let requests = received(&worker);
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(request.header("authorization"), Some("Bearer bds1.abc"));
    }
}

/// Asks `worker`, which refuses the first ask for downloads with
/// `status` and the refusal `refused`, and asserts that the call made one
/// try and failed as a refusal its caller does not try again.
async fn refused_downloads(status: u16, refused: &str, words: &str) {
    let worker = Worker::start(vec![
        Answer::Json(status, json!({"refused": refused, "words": words})),
        Answer::Raw(503, Vec::new(), b"{}".to_vec()),
    ]);
    let error = ask_downloads(&worker, "bds1.abc", &short(5))
        .await
        .unwrap_err();
    assert_eq!(received(&worker).len(), 1);
    assert_eq!(
        error.failure(),
        Some(&Failure::Refused {
            status,
            refused: refused.into(),
            words: words.into(),
        })
    );
    assert!(!error.is_tried_again(), "{error:?}");
    let words = error.to_string();
    let status = status.to_string();
    let refused = format!("`{refused}`");
    for part in ["the file downloads call", &status, &refused] {
        assert!(words.contains(part), "{words} names no {part}");
    }
}

#[tokio::test]
async fn a_downloads_token_refused() {
    refused_downloads(401, "token", "The sync token was not taken.").await;
}

#[tokio::test]
async fn a_store_refused_downloads() {
    refused_downloads(404, "store", "The store's events list no files.").await;
}

/// Reads, from `worker` under `policy`, the releases of `example/app` that
/// the follow `3f2b8c1d-…` of the drive `7c9e6679-…` reads.
async fn read_follow(worker: &Worker, policy: &Policy) -> Result<crate::FollowReleases, CallError> {
    let origin = Origin::read(&worker.origin).unwrap();
    ask_follow_releases(
        &example(),
        &origin,
        &rfc_8032_key(),
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e",
        "example/app",
        TIME,
        &Halt::default(),
        LIMIT,
        policy,
    )
    .await
}

/// The nonce of a follow's read's statement, once its signature verifies
/// under RFC 8032's first test key over the read's context.
fn read_signed(request: &Request, origin: &str) -> Vec<u8> {
    let header = request.header("authorization").unwrap();
    let statement = header.strip_prefix("ExampleHost ").unwrap();
    let parts: Vec<&str> = statement.split('.').collect();
    assert_eq!(parts.len(), 4, "{statement}");
    let nonce = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
    let mut message = b"example.v1 follow releases".to_vec();
    for field in [
        origin.as_bytes(),
        &rfc_8032_key().public(),
        parts[1].as_bytes(),
        &nonce,
        b"7c9e6679-7425-40de-944b-e07fc1f90ae7",
        b"3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e",
        b"example/app",
    ] {
        message.push(0);
        message.extend_from_slice(field);
    }
    assert!(verifies(parts[3], &message), "{statement}");
    nonce
}

#[tokio::test]
async fn releases_not_ready() {
    let behind = Answer::Json(
        503,
        json!({"refused": "behind", "words": "the followed drive's releases are not ready yet; ask again"}),
    );
    let worker = Worker::start(vec![behind, Answer::Json(200, releases())]);
    let read = read_follow(&worker, &short(3)).await.unwrap();
    assert_eq!(read.repository(), "example/app");
    assert_eq!(read.components().len(), 1);
    let requests = received(&worker);
    assert_eq!(requests.len(), 2);
    let first = read_signed(&requests[0], &worker.origin);
    let second = read_signed(&requests[1], &worker.origin);
    assert_ne!(first, second, "two tries share a nonce");
}

#[tokio::test]
async fn a_forge_that_does_not_answer_to_the_end() {
    let unreachable = || {
        Answer::Json(
            502,
            json!({"refused": "unreachable", "words": "the cloud could not read the repository from GitHub; ask again"}),
        )
    };
    let worker = Worker::start(vec![unreachable(), unreachable(), unreachable()]);
    let error = read_follow(&worker, &short(3)).await.unwrap_err();
    assert_eq!(received(&worker).len(), 3);
    assert_eq!(
        error.failure(),
        Some(&Failure::Busy {
            status: 502,
            wait: None
        }),
        "{error:?}"
    );
    assert!(error.is_tried_again(), "{error:?}");
    let words = error.to_string();
    for part in ["the follow releases call", "502", "; the call made 3 tries"] {
        assert!(words.contains(part), "{words} names no {part}");
    }
}
