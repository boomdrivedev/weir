//! A host's read of one follow's releases posts the drive, the follow and
//! the repository under a statement that the host's key signs, and gives
//! the answer whole, each move as the answer's text and none checked
//! (a-follow-reads-releases-and-nothing-else-of-the-drive,
//! a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! Each answer is the published schema's example of `FollowReleasesAnswer`,
//! its repository `example/app`.

use std::path::PathBuf;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::Halt;

use super::attachment::attached;
use super::calls::{LIMIT, TIME};
use super::key::{rfc_8032_key, MemoryStore};
use super::statement::{example, verifies};
use super::worker::{Answer, Worker};
use crate::bodies::{check, v7, Body};
use crate::follows::follow_releases_within;
use crate::policy::Policy;
use crate::{write_attachment, CallError, Failure, FollowReleases, KeyName, KeyStore, Origin};

/// The following drive of the tests' reads.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// The follow of the tests' reads, a version 4 UUID in lowercase.
const FOLLOW: &str = "3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e";

/// The followed repository of the tests' reads.
const REPOSITORY: &str = "example/app";

/// The envelope of each move of the published example, which no key signed.
const ENVELOPE: &str = "eyJwYXlsb2FkX3R5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIn0=";

/// The published schema's example `at` of `FollowReleasesAnswer`, as the
/// generated Rust holds it, its repository `example/app`.
pub(crate) fn published(at: usize) -> Value {
    let text = v7::SCHEMA
        .files
        .iter()
        .find(|(name, _)| *name == "FollowReleasesAnswer")
        .map(|(_, text)| *text)
        .unwrap();
    let schema: Value = serde_json::from_str(text).unwrap();
    let mut answer = schema["examples"][at].clone();
    answer["repository"] = json!(REPOSITORY);
    answer
}

/// The releases of `example/app` on the channel `stable`: the published
/// example of one component `web`, its head its second move, two moves and
/// two versions.
pub(crate) fn releases() -> Value {
    let mut answer = published(0);
    answer["channel"] = json!("stable");
    answer
}

/// A host attached to the cloud at `worker`'s origin, with its `host.toml`
/// in a scratch folder and RFC 8032's first test key stored for it in
/// memory.
pub(crate) struct Host {
    _scratch: tempfile::TempDir,
    pub(crate) path: PathBuf,
    pub(crate) store: MemoryStore,
}

pub(crate) fn host(worker: &Worker) -> Host {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let mut attachment = attached();
    attachment.cloud_origin = Origin::read(&worker.origin).unwrap();
    write_attachment(&path, &attachment).unwrap();
    let store = MemoryStore::default();
    store
        .keep(&KeyName::of(&path).unwrap(), &rfc_8032_key())
        .unwrap();
    Host {
        _scratch: scratch,
        path,
        store,
    }
}

/// The time of the tests' reads.
fn now() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(TIME).unwrap()
}

/// Reads the releases of `repository` under the follow `follow` of the
/// drive `drive`, for `host`, under the family's policy.
async fn read_of(
    host: &Host,
    drive: &str,
    follow: &str,
    repository: &str,
    halt: &Halt,
) -> Result<FollowReleases, CallError> {
    follow_releases_within(
        &example(),
        &host.path,
        &host.store,
        drive,
        follow,
        repository,
        now(),
        halt,
        LIMIT,
        &Policy::default(),
    )
    .await
}

/// Reads the releases of `example/app` under the tests' follow.
async fn read(host: &Host) -> Result<FollowReleases, CallError> {
    read_of(host, DRIVE, FOLLOW, REPOSITORY, &Halt::default()).await
}

#[tokio::test]
async fn a_follows_read() {
    let worker = Worker::start(vec![Answer::Json(200, releases())]);
    let host = host(&worker);
    read(&host).await.unwrap();
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/host/v7/follow-releases");
    assert_eq!(
        request.json(),
        json!({"drive": DRIVE, "follow": FOLLOW, "repository": REPOSITORY})
    );
}

#[tokio::test]
async fn a_read_for_a_host_that_is_not_attached() {
    let worker = Worker::start(vec![Answer::Json(200, releases())]);
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let store = MemoryStore::default();
    store
        .keep(&KeyName::of(&path).unwrap(), &rfc_8032_key())
        .unwrap();
    let error = follow_releases_within(
        &example(),
        &path,
        &store,
        DRIVE,
        FOLLOW,
        REPOSITORY,
        now(),
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap_err();
    assert!(matches!(error, CallError::NotAttached(_)), "{error:?}");
    assert!(error.to_string().contains("not attached"), "{error}");
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

#[tokio::test]
async fn a_read_signed_by_the_key_of_its_host_toml() {
    let worker = Worker::start(vec![Answer::Json(200, releases())]);
    let host = host(&worker);
    read(&host).await.unwrap();
    let requests = worker.requests();
    let header = requests[0].header("authorization").unwrap();
    let statement = header.strip_prefix("ExampleHost ").unwrap();
    let parts: Vec<&str> = statement.split('.').collect();
    assert_eq!(parts.len(), 4, "{statement}");
    assert_eq!(parts[0], URL_SAFE_NO_PAD.encode(rfc_8032_key().public()));
    assert_eq!(parts[1], "1796000000");
    let nonce = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
    assert_eq!(nonce.len(), 16);
    let mut message = b"example.v1 follow releases".to_vec();
    for field in [
        worker.origin.as_bytes(),
        &rfc_8032_key().public(),
        b"1796000000",
        &nonce,
        DRIVE.as_bytes(),
        FOLLOW.as_bytes(),
        REPOSITORY.as_bytes(),
    ] {
        message.push(0);
        message.extend_from_slice(field);
    }
    assert!(
        verifies(parts[3], &message),
        "the signature does not verify over the read's context"
    );
}

#[tokio::test]
async fn a_followed_repositorys_releases() {
    let worker = Worker::start(vec![Answer::Json(200, releases())]);
    let host = host(&worker);
    let releases = read(&host).await.unwrap();
    assert_eq!(releases.repository(), REPOSITORY);
    assert_eq!(releases.channel(), "stable");
    let [web] = releases.components() else {
        panic!("{releases:?}");
    };
    assert_eq!(web.component(), "web");
    let digest = |part: &str| format!("sha256:{}", part.repeat(16));
    assert_eq!(web.head().index(), digest("4300"));
    assert_eq!(web.head().digest(), digest("be03"));
    let [first, second] = web.moves() else {
        panic!("{web:?}");
    };
    assert_eq!(first.index(), digest("4200"));
    assert_eq!(first.digest(), digest("be02"));
    assert_eq!(first.predecessor(), None);
    assert_eq!(first.envelope(), ENVELOPE);
    assert_eq!(second.index(), digest("4300"));
    assert_eq!(second.digest(), web.head().digest());
    assert_eq!(second.predecessor(), Some(first.digest()));
    let [older, newer] = web.releases() else {
        panic!("{web:?}");
    };
    assert_eq!(older.version(), "0.42.0");
    assert_eq!(older.tag(), "web-v0.42.0");
    assert_eq!(older.revision(), "4200".repeat(10));
    assert_eq!(older.index(), digest("4200"));
    assert_eq!(
        older.published_at(),
        OffsetDateTime::parse("2026-12-09T11:31:00Z", &Rfc3339).unwrap()
    );
    assert_eq!(older.notes(), None);
    assert_eq!(newer.version(), "0.43.0");
    assert_eq!(newer.tag(), "web-v0.43.0");
    assert_eq!(newer.index(), digest("4300"));
    let notes = newer.notes().unwrap();
    assert_eq!(notes.last(), Some("web-v0.42.0"));
    assert_eq!(notes.commits(), ["4301".repeat(10), "4302".repeat(10)]);
}

#[tokio::test]
async fn a_channel_that_no_promotion_moved() {
    let edge = published(1);
    assert_eq!(edge["channel"], "edge");
    let worker = Worker::start(vec![Answer::Json(200, edge)]);
    let host = host(&worker);
    let releases = read(&host).await.unwrap();
    assert_eq!(releases.repository(), REPOSITORY);
    assert_eq!(releases.channel(), "edge");
    assert!(releases.components().is_empty(), "{releases:?}");
}

#[tokio::test]
async fn an_envelope_that_no_key_signed() {
    let mut answer = releases();
    let component = &mut answer["components"][0];
    let first = component["moves"][0].clone();
    component["moves"] = json!([first]);
    component["head"] = json!({"index": first["index"], "digest": first["digest"]});
    component["versions"] = json!([component["versions"][0].clone()]);
    let worker = Worker::start(vec![Answer::Json(200, answer)]);
    let host = host(&worker);
    let releases = read(&host).await.unwrap();
    let [moved] = releases.components()[0].moves() else {
        panic!("{releases:?}");
    };
    assert_eq!(moved.envelope(), ENVELOPE);
    assert_eq!(moved.envelope().as_bytes(), ENVELOPE.as_bytes());
}

#[tokio::test]
async fn the_body_of_a_follows_read() {
    let worker = Worker::start(vec![Answer::Json(200, releases())]);
    let host = host(&worker);
    read(&host).await.unwrap();
    let body = worker.requests()[0].json();
    assert_eq!(check(Body::FollowReleasesRequest, &body), Ok(()));
}

#[tokio::test]
async fn the_reads_refused_before_any_call() {
    let worker = Worker::start(vec![Answer::Json(200, releases())]);
    let host = host(&worker);
    let cases = [
        (
            "follow",
            DRIVE,
            "3F2B8C1D-5E6A-4B7C-9D8E-0F1A2B3C4D5E",
            REPOSITORY,
        ),
        ("drive", "7c9e6679 7425", FOLLOW, REPOSITORY),
        ("repository", DRIVE, FOLLOW, "app"),
    ];
    for (field, drive, follow, repository) in cases {
        let error = read_of(&host, drive, follow, repository, &Halt::default())
            .await
            .unwrap_err();
        assert!(matches!(error, CallError::Given(_)), "{field}: {error:?}");
        let words = error.to_string();
        assert!(words.contains(&format!("/{field} ")), "{field}: {words}");
        for other in ["drive", "follow", "repository"] {
            if other != field {
                assert!(!words.contains(&format!("/{other} ")), "{field}: {words}");
            }
        }
        assert!(words.contains("the follow releases call"), "{words}");
    }
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

/// Reads `example/app` from a Worker that answers `answer` with 200, and
/// gives the read's error, asserting that one request reached the Worker
/// and that the failure is not one its caller tries again.
async fn unread(answer: Value) -> CallError {
    let worker = Worker::start(vec![Answer::Json(200, answer)]);
    let host = host(&worker);
    let error = read(&host).await.unwrap_err();
    assert_eq!(worker.requests().len(), 1);
    assert!(!error.is_tried_again(), "{error:?}");
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    assert!(
        error.to_string().contains("the follow releases call"),
        "{error}"
    );
    error
}

#[tokio::test]
async fn another_repository_named() {
    let mut answer = releases();
    answer["repository"] = json!("example/other");
    let words = unread(answer).await.to_string();
    assert!(
        words.contains("example/other") && words.contains("example/app"),
        "{words}"
    );
}

#[tokio::test]
async fn the_repository_in_another_case() {
    let mut answer = releases();
    answer["repository"] = json!("Example/App");
    let worker = Worker::start(vec![Answer::Json(200, answer)]);
    let host = host(&worker);
    let releases = read(&host).await.unwrap();
    assert_eq!(releases.repository(), "Example/App");
    assert_eq!(releases.components().len(), 1);
}

#[tokio::test]
async fn an_answer_of_another_form() {
    let mut answer = releases();
    let version = answer["components"][0]["versions"][0]
        .as_object_mut()
        .unwrap();
    version.remove("notes");
    unread(answer).await;
}

#[tokio::test]
async fn a_publish_time_not_in_rfc_3339() {
    let mut answer = releases();
    answer["components"][0]["versions"][0]["published_at"] = json!("2026-12-09T23:59:60Z");
    assert_eq!(check(Body::FollowReleasesAnswer, &answer), Ok(()));
    let words = unread(answer).await.to_string();
    assert!(words.contains("2026-12-09T23:59:60Z"), "{words}");
}

/// Reads `example/app` from a Worker that refuses it with `status`,
/// `refused` and `words`, asserting that one request reached the Worker,
/// that the read fails with the refusal as the Worker gave it, naming the
/// call, and that its caller does not try it again.
async fn refused(status: u16, refused: &str, words: &str) {
    let worker = Worker::start(vec![Answer::Json(
        status,
        json!({"refused": refused, "words": words}),
    )]);
    let host = host(&worker);
    let error = read(&host).await.unwrap_err();
    assert_eq!(worker.requests().len(), 1);
    assert_eq!(
        error.failure(),
        Some(&Failure::Refused {
            status,
            refused: refused.into(),
            words: words.into(),
        })
    );
    assert!(!error.is_tried_again(), "{error:?}");
    let text = error.to_string();
    for part in [
        "the follow releases call",
        &status.to_string(),
        &format!("`{refused}`"),
        words,
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[tokio::test]
async fn a_follow_that_does_not_stand() {
    refused(
        404,
        "follow",
        "the drive holds no follow that stands by this id; ask again once the follow stands",
    )
    .await;
}

#[tokio::test]
async fn a_repository_that_the_follow_does_not_read() {
    refused(
        404,
        "repository",
        "the follow reads no repository of this name",
    )
    .await;
}

#[tokio::test]
async fn a_removed_hosts_read() {
    refused(401, "removed", "The host was removed.").await;
}

#[tokio::test]
async fn a_halted_read() {
    let worker = Worker::start(vec![Answer::Json(200, releases())]);
    let host = host(&worker);
    let halt = Halt::default();
    halt.halt();
    let error = read_of(&host, DRIVE, FOLLOW, REPOSITORY, &halt)
        .await
        .unwrap_err();
    assert_eq!(error.failure(), Some(&Failure::Halted), "{error:?}");
    assert_eq!(
        error.to_string(),
        weir_bounded::halted("the follow releases call", &worker.origin)
    );
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

#[tokio::test]
async fn a_refused_reads_error() {
    let worker = Worker::start(vec![Answer::Json(
        401,
        json!({"refused": "statement", "words": "The statement was not taken."}),
    )]);
    let host = host(&worker);
    let error = read(&host).await.unwrap_err();
    let requests = worker.requests();
    let header = requests[0].header("authorization").unwrap();
    let parts: Vec<&str> = header
        .strip_prefix("ExampleHost ")
        .unwrap()
        .split('.')
        .collect();
    let (nonce, signature) = (parts[2], parts[3]);
    let words = format!("{error} {error:?}");
    assert!(words.contains("`statement`"), "{words}");
    for secret in [nonce, signature] {
        assert!(!words.contains(secret), "{words}");
        assert!(!words.contains(&secret[..12]), "{words}");
    }
}
