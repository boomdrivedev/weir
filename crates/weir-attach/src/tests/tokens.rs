//! A sync token is issued, held by its caller, and renewed before it
//! expires (a-sync-token-is-renewed-five-minutes-before-its-end). It keeps
//! the drive's registry that its answer names
//! (a-timber-sync-tokens-answer-names-the-drives-registry).

use std::path::PathBuf;

use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::{Halt, Stopped};

use super::attachment::attached;
use super::calls::LIMIT;
use super::key::{rfc_8032_key, MemoryStore};
use super::runs::TestRuns;
use super::statement::example;
use super::worker::{Answer, Worker};
use crate::policy::Policy;
use crate::tokens::sync_token_within;
use crate::{
    write_attachment, CallError, DriveRegistry, Failure, KeyError, KeyName, KeyStore, Keychain,
    Origin, SyncToken,
};

/// The time `clock`, written `hh:mm:ss`, on 2026-12-01 in UTC.
fn at(clock: &str) -> OffsetDateTime {
    OffsetDateTime::parse(&format!("2026-12-01T{clock}Z"), &Rfc3339).unwrap()
}

/// The Worker's answer giving the token `token` for `store`, expiring at
/// `ends`.
fn given(token: &str, store: &str, ends: &str) -> Answer {
    Answer::Json(
        200,
        json!({"token": token, "store": store, "expires_at": format!("2026-12-01T{ends}Z")}),
    )
}

/// A host attached to the cloud at `worker`'s origin, with its `host.toml`
/// in a scratch folder and RFC 8032's first test key stored for it in
/// memory.
struct Host {
    _scratch: tempfile::TempDir,
    path: PathBuf,
    store: MemoryStore,
}

fn host(worker: &Worker) -> Host {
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

/// Asks for a sync token for `store_id` at `now`, passing `held` as the
/// token already held.
async fn ask(
    host: &Host,
    store_id: &str,
    held: Option<SyncToken>,
    now: OffsetDateTime,
) -> Result<SyncToken, CallError> {
    sync_token_within(
        &example(),
        &host.path,
        &host.store,
        store_id,
        held,
        now,
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
}

#[tokio::test]
async fn a_token_given() {
    let worker = Worker::start(vec![given("bds1.abc", "test_atlas", "10:15:00")]);
    let host = host(&worker);
    let token = ask(&host, "test_atlas", None, at("10:00:00"))
        .await
        .unwrap();
    assert_eq!(token.token(), "bds1.abc");
    assert_eq!(token.store(), "test_atlas");
    assert_eq!(token.ends(), at("10:15:00"));
    let debug = format!("{token:?}");
    assert!(!debug.contains("abc"), "{debug}");
    assert!(debug.contains("test_atlas"), "{debug}");
}

#[tokio::test]
async fn a_token_of_another_store() {
    let worker = Worker::start(vec![given("bds1.abc", "test_boreas", "10:15:00")]);
    let host = host(&worker);
    let error = ask(&host, "test_atlas", None, at("10:00:00"))
        .await
        .unwrap_err();
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(
        words.contains("test_atlas") && words.contains("test_boreas"),
        "{words}"
    );
    let worker = Worker::start(vec![Answer::Json(
        200,
        json!({"token": "bds1.abc", "store": "test_atlas", "expires_at": "soon"}),
    )]);
    let host = self::host(&worker);
    let error = ask(&host, "test_atlas", None, at("10:00:00"))
        .await
        .unwrap_err();
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
}

#[test]
fn six_minutes_left() {
    let token = SyncToken::new("bds1.abc", "test_atlas", at("10:15:00"));
    assert!(!token.due(at("10:09:00")));
}

#[test]
fn five_minutes_left() {
    let token = SyncToken::new("bds1.abc", "test_atlas", at("10:15:00"));
    assert!(token.due(at("10:10:00")));
    assert!(token.due(at("10:15:00")));
    assert!(token.due(at("10:20:00")));
}

#[tokio::test]
async fn a_held_token_not_due() {
    let worker = Worker::start(vec![given("bds1.new", "test_atlas", "10:30:00")]);
    let host = host(&worker);
    let held = SyncToken::new("bds1.held", "test_atlas", at("10:15:00"));
    let token = ask(&host, "test_atlas", Some(held.clone()), at("10:05:00"))
        .await
        .unwrap();
    assert_eq!(token, held);
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

#[tokio::test]
async fn a_held_token_due() {
    let worker = Worker::start(vec![given("bds1.new", "test_atlas", "10:26:00")]);
    let host = host(&worker);
    let held = SyncToken::new("bds1.held", "test_atlas", at("10:15:00"));
    let token = ask(&host, "test_atlas", Some(held), at("10:11:00"))
        .await
        .unwrap();
    assert_eq!(token.token(), "bds1.new");
    assert_eq!(token.ends(), at("10:26:00"));
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].json(), json!({"store": "test_atlas"}));
    let time = at("10:11:00").unix_timestamp().to_string();
    let header = requests[0].header("authorization").unwrap();
    assert_eq!(header.split('.').nth(1), Some(time.as_str()), "{header}");
}

#[tokio::test]
async fn a_held_token_of_another_store() {
    let worker = Worker::start(vec![given("bds1.new", "test_atlas", "10:30:00")]);
    let host = host(&worker);
    let held = SyncToken::new("bds1.held", "test_boreas", at("10:15:00"));
    let token = ask(&host, "test_atlas", Some(held), at("10:05:00"))
        .await
        .unwrap();
    assert_eq!(token.store(), "test_atlas");
    assert_eq!(token.token(), "bds1.new");
    assert_eq!(worker.requests()[0].json(), json!({"store": "test_atlas"}));
}

#[tokio::test]
async fn a_host_that_is_not_attached() {
    let worker = Worker::start(vec![given("bds1.new", "test_atlas", "10:30:00")]);
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let store = MemoryStore::default();
    store
        .keep(&KeyName::of(&path).unwrap(), &rfc_8032_key())
        .unwrap();
    let error = sync_token_within(
        &example(),
        &path,
        &store,
        "test_atlas",
        None,
        at("10:05:00"),
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap_err();
    assert!(matches!(error, CallError::NotAttached(_)), "{error:?}");
    assert!(error.to_string().contains("not attached"), "{error}");
    let error = crate::tokens::forge_token_within(
        &example(),
        &path,
        &store,
        "example/app",
        at("10:05:00"),
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap_err();
    assert!(matches!(error, CallError::NotAttached(_)), "{error:?}");
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

#[tokio::test]
async fn a_forge_token_asked_under_host_toml() {
    let worker = Worker::start(vec![Answer::Json(
        200,
        json!({"repository": "example/app", "token": "forge-token-of-the-test", "expires_at": "2026-12-01T11:00:00Z"}),
    )]);
    let host = host(&worker);
    let token = crate::tokens::forge_token_within(
        &example(),
        &host.path,
        &host.store,
        "example/app",
        at("10:05:00"),
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap();
    assert_eq!(token.token(), "forge-token-of-the-test");
    assert_eq!(worker.requests()[0].path, "/host/v7/forge-token");
}

/// Asks for a sync token as `host`, its key in a store that reads through
/// `runs`, which runs nothing.
async fn ask_through(host: &Host, runs: &std::sync::Arc<TestRuns>) -> CallError {
    let store = Keychain::default_keychain().keys(runs.clone());
    sync_token_within(
        &example(),
        &host.path,
        &store,
        "test_atlas",
        None,
        at("10:00:00"),
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap_err()
}

#[tokio::test]
async fn a_halted_key_read_sends_nothing() {
    let worker = Worker::start(vec![given("bds1.abc", "test_atlas", "10:15:00")]);
    let host = host(&worker);
    let runs = TestRuns::stopped([Stopped::Halted]);
    let error = ask_through(&host, &runs).await;
    assert_eq!(error.failure(), Some(&Failure::Halted), "{error:?}");
    assert_eq!(
        error.to_string(),
        weir_bounded::halted("the sync token call", &worker.origin)
    );
    assert_eq!(runs.asked().len(), 1, "the key was not read once");
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

#[tokio::test]
async fn a_key_read_past_its_limit_passes() {
    let worker = Worker::start(vec![given("bds1.abc", "test_atlas", "10:15:00")]);
    let host = host(&worker);
    let runs = TestRuns::stopped([Stopped::AtLimit]);
    let error = ask_through(&host, &runs).await;
    assert!(
        matches!(error, CallError::Key(KeyError::Stopped { .. })),
        "{error:?}"
    );
    assert!(error.is_tried_again(), "the failure does not pass");
    let words = error.to_string();
    for part in ["security find-generic-password", "10s"] {
        assert!(words.contains(part), "{words} names no {part}");
    }
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

/// The Worker's answer giving `bds1.new` for `test_atlas`, expiring at
/// 10:30, with `registry` as its `registry`.
fn naming(registry: Value) -> Answer {
    Answer::Json(
        200,
        json!({
            "token": "bds1.new",
            "store": "test_atlas",
            "expires_at": "2026-12-01T10:30:00Z",
            "registry": registry,
        }),
    )
}

/// The registry `name`, with the drive's path `shop` in it.
fn registry(name: &str, hosted: bool) -> DriveRegistry {
    DriveRegistry {
        name: name.to_string(),
        path: "shop".to_string(),
        hosted,
    }
}

/// Asks for a sync token of `test_atlas` whose answer names the registry
/// `registry.example/acme` with `hosted`, and checks that the token holds
/// it and that its debug form shows it and no part of the token.
async fn keeps_the_registry(hosted: bool) {
    let worker = Worker::start(vec![naming(
        json!({"name": "registry.example/acme", "path": "shop", "hosted": hosted}),
    )]);
    let host = host(&worker);
    let token = ask(&host, "test_atlas", None, at("10:15:00"))
        .await
        .unwrap();
    assert_eq!(
        token.registry(),
        Some(&registry("registry.example/acme", hosted))
    );
    let debug = format!("{token:?}");
    assert!(debug.contains("registry.example/acme"), "{debug}");
    assert!(!debug.contains("bds1"), "{debug}");
}

#[tokio::test]
async fn a_token_whose_answer_names_a_registry() {
    keeps_the_registry(true).await;
}

#[tokio::test]
async fn a_registry_that_is_not_the_hosted_one() {
    keeps_the_registry(false).await;
}

#[tokio::test]
async fn a_token_whose_answer_names_no_registry() {
    let worker = Worker::start(vec![
        naming(Value::Null),
        given("bds1.new", "test_atlas", "10:30:00"),
    ]);
    let host = host(&worker);
    for answer in ["a null registry", "no registry"] {
        let token = ask(&host, "test_atlas", None, at("10:15:00"))
            .await
            .unwrap();
        assert_eq!(token.token(), "bds1.new", "{answer}");
        assert_eq!(token.registry(), None, "{answer}");
    }
    assert_eq!(worker.requests().len(), 2);
}

#[tokio::test]
async fn a_registry_of_another_form() {
    let worker = Worker::start(vec![naming(
        json!({"name": "registry.example/acme", "hosted": true}),
    )]);
    let host = host(&worker);
    let error = ask(&host, "test_atlas", None, at("10:15:00"))
        .await
        .unwrap_err();
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(words.contains("the sync token call"), "{words}");
    assert!(!words.contains("bds1.new"), "{words}");
}

#[tokio::test]
async fn a_held_token_with_a_registry_not_due() {
    let worker = Worker::start(vec![naming(Value::Null)]);
    let host = host(&worker);
    let held = SyncToken::new("bds1.held", "test_atlas", at("10:15:00"))
        .with_registry(registry("registry.example/acme", true));
    let token = ask(&host, "test_atlas", Some(held.clone()), at("10:05:00"))
        .await
        .unwrap();
    assert_eq!(token, held);
    assert_eq!(
        token.registry(),
        Some(&registry("registry.example/acme", true))
    );
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

#[tokio::test]
async fn a_registry_changed_at_the_renewal() {
    let worker = Worker::start(vec![naming(
        json!({"name": "registry.example/other", "path": "shop", "hosted": true}),
    )]);
    let host = host(&worker);
    let held = SyncToken::new("bds1.held", "test_atlas", at("10:15:00"))
        .with_registry(registry("registry.example/acme", true));
    let token = ask(&host, "test_atlas", Some(held), at("10:11:00"))
        .await
        .unwrap();
    assert_eq!(token.token(), "bds1.new");
    assert_eq!(
        token.registry(),
        Some(&registry("registry.example/other", true))
    );
}
