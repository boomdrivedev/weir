//! A store's snapshot ask, on its sync token at the cloud's sync door, its
//! answer read against `calls/sync`'s `SnapshotAnswer`, and its tries under
//! the sync token call's policy
//! (a-hosts-snapshot-ask-cuts-its-account-ledger,
//! each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published,
//! every-call-to-a-remote-runs-under-one-retry-policy,
//! no-record-of-weirs-holds-a-secret).

use std::time::Duration;

use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::Halt;

use super::calls::LIMIT;
use super::worker::{Answer, Worker};
use crate::policy::Policy;
use crate::snapshot::snapshot_within;
use crate::{CallError, Failure, Origin, StoreSnapshot, SyncToken};

/// A head of `ledger_acct-1` at size 2, as the cloud's object writes one.
const CHECKPOINT: &str = "example.dev/Ledger/ledger_acct-1\n2\nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\n\n— example.dev/Ledger/ledger_acct-1 AAAA\n";

/// A SHA-256 of a snapshot's bytes.
const SHA256: &str = "e59112e7e7f0085c60ee4c71e1769975424f828d9a29b0c1d7ee0a535f8580cf";

/// The sync token `token` of the store `ledger_acct-1`.
fn token_of(token: &str) -> SyncToken {
    let ends = OffsetDateTime::parse("2026-12-01T10:15:00Z", &Rfc3339).unwrap();
    SyncToken::new(token, "ledger_acct-1", ends)
}

/// The snapshot of `ledger_acct-1` at event 2, its checkpoint a head at
/// size 2.
fn at_two() -> Value {
    json!({
        "event": 2,
        "checkpoint": CHECKPOINT,
        "sha256": SHA256,
        "size": 4096,
        "tables": null
    })
}

/// A 200 answer of the store `store` with `snapshot`.
fn answer(store: &str, snapshot: Value) -> Answer {
    Answer::Json(200, json!({"store": store, "snapshot": snapshot}))
}

/// Asks `worker` for the snapshot of `ledger_acct-1` on `token`, under
/// `policy` and `halt`.
async fn ask_with(
    worker: &Worker,
    token: &SyncToken,
    halt: &Halt,
    policy: &Policy,
) -> Result<StoreSnapshot, CallError> {
    let origin = Origin::read(&worker.origin).unwrap();
    snapshot_within(&origin, token, halt, LIMIT, policy).await
}

/// Asks `worker` for the snapshot of `ledger_acct-1` on `bds1.abc`, under
/// the family's policy.
async fn ask(worker: &Worker) -> Result<StoreSnapshot, CallError> {
    ask_with(
        worker,
        &token_of("bds1.abc"),
        &Halt::default(),
        &Policy::default(),
    )
    .await
}

#[tokio::test]
async fn an_ask_for_the_ledgers_snapshot() {
    let worker = Worker::start(vec![answer("ledger_acct-1", Value::Null)]);
    ask(&worker).await.unwrap();
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, "/sync/snapshot?storeId=ledger_acct-1");
    assert_eq!(request.header("authorization"), Some("Bearer bds1.abc"));
    assert!(request.body.is_empty(), "the ask sent a body");
}

#[tokio::test]
async fn a_snapshot_answered() {
    let worker = Worker::start(vec![answer("ledger_acct-1", at_two())]);
    let answered = ask(&worker).await.unwrap();
    assert_eq!(answered.store(), "ledger_acct-1");
    let snapshot = answered.snapshot().unwrap();
    assert_eq!(snapshot.event(), 2);
    assert_eq!(snapshot.checkpoint(), CHECKPOINT);
    assert_eq!(snapshot.sha256(), SHA256);
    assert_eq!(snapshot.size(), 4096);
    assert_eq!(snapshot.tables(), None);
}

#[tokio::test]
async fn no_snapshot_answered() {
    let worker = Worker::start(vec![answer("ledger_acct-1", Value::Null)]);
    let answered = ask(&worker).await.unwrap();
    assert_eq!(answered.store(), "ledger_acct-1");
    assert_eq!(answered.snapshot(), None);
}

#[tokio::test]
async fn a_snapshot_of_another_store() {
    let worker = Worker::start(vec![answer("ledger_acct-2", at_two())]);
    let error = ask(&worker).await.unwrap_err();
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    let words = error.to_string();
    for part in ["the snapshot ask", "ledger_acct-1", "ledger_acct-2"] {
        assert!(words.contains(part), "{words} names no {part}");
    }
}

#[tokio::test]
async fn a_snapshot_not_of_its_schema() {
    let mut snapshot = at_two();
    snapshot["sha256"] = json!("E59112E7");
    let worker = Worker::start(vec![answer("ledger_acct-1", snapshot)]);
    let error = ask(&worker).await.unwrap_err();
    let words = error.to_string();
    assert!(
        words.contains("SnapshotAnswer is not of its schema of version 1"),
        "{words}"
    );
    assert_eq!(worker.requests().len(), 1, "the ask was tried again");
}

#[tokio::test]
async fn a_snapshot_with_a_property_that_the_pinned_version_lacks() {
    let mut snapshot = at_two();
    snapshot["colour"] = json!("blue");
    let worker = Worker::start(vec![Answer::Json(
        200,
        json!({"store": "ledger_acct-1", "snapshot": snapshot, "colour": "blue"}),
    )]);
    let answered = ask(&worker).await.unwrap();
    assert_eq!(answered.store(), "ledger_acct-1");
    assert_eq!(answered.snapshot().unwrap().event(), 2);
}

#[tokio::test]
async fn a_busy_cloud_asked_a_snapshot() {
    let worker = Worker::start(vec![
        Answer::Raw(503, Vec::new(), Vec::new()),
        answer("ledger_acct-1", Value::Null),
    ]);
    let answered = ask_with(
        &worker,
        &token_of("bds1.abc"),
        &Halt::default(),
        &Policy::fixed(3, Duration::from_millis(20)),
    )
    .await
    .unwrap();
    assert_eq!(answered.snapshot(), None);
    let requests = worker.requests();
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(request.header("authorization"), Some("Bearer bds1.abc"));
    }
}

#[tokio::test]
async fn a_snapshot_ask_refused() {
    let worker = Worker::start(vec![Answer::Raw(401, Vec::new(), Vec::new())]);
    let error = ask(&worker).await.unwrap_err();
    let words = error.to_string();
    assert!(words.contains("the snapshot ask"), "{words}");
    assert!(words.contains("401"), "{words}");
    assert!(!error.is_tried_again(), "{error:?}");
    assert_eq!(worker.requests().len(), 1, "the ask was tried again");
}

#[tokio::test]
async fn a_halted_ask() {
    let worker = Worker::start(vec![Answer::Silent]);
    let halt = Halt::default();
    halt.halt();
    let error = ask_with(&worker, &token_of("bds1.abc"), &halt, &Policy::default())
        .await
        .unwrap_err();
    assert_eq!(error.failure(), Some(&Failure::Halted));
    assert_eq!(
        error.to_string(),
        weir_bounded::halted("the snapshot ask", &worker.origin)
    );
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(worker.connections(), 0, "a connection reached the cloud");
}

#[tokio::test]
async fn a_refused_asks_words() {
    let worker = Worker::start(vec![Answer::Raw(401, Vec::new(), Vec::new())]);
    let error = ask_with(
        &worker,
        &token_of("bds1.secret"),
        &Halt::default(),
        &Policy::default(),
    )
    .await
    .unwrap_err();
    assert_eq!(
        worker.requests()[0].header("authorization"),
        Some("Bearer bds1.secret")
    );
    for words in [error.to_string(), format!("{error:?}")] {
        for part in ["bds1.secret", "secret"] {
            assert!(!words.contains(part), "{words} holds {part}");
        }
    }
}
