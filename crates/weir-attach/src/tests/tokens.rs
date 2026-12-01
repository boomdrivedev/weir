//! A sync token, given, held by its caller and renewed before its end
//! (host-sync-tokens).

use std::path::PathBuf;

use serde_json::json;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::Halt;

use super::attachment::attached;
use super::calls::LIMIT;
use super::key::{rfc_8032_key, MemoryStore};
use super::statement::example;
use super::worker::{Answer, Worker};
use crate::tokens::sync_token_within;
use crate::{write_attachment, CallError, Failure, KeyName, KeyStore, Origin, SyncToken};

/// A time of 2026-12-01, in UTC, at `clock`, `hh:mm:ss`.
fn at(clock: &str) -> OffsetDateTime {
    OffsetDateTime::parse(&format!("2026-12-01T{clock}Z"), &Rfc3339).unwrap()
}

/// The Worker's answer of a token `token` for `store`, ending at `ends`.
fn given(token: &str, store: &str, ends: &str) -> Answer {
    Answer::Json(
        200,
        json!({"token": token, "store": store, "expires_at": format!("2026-12-01T{ends}Z")}),
    )
}

/// A host attached to the cloud at `worker`'s origin, its `host.toml` in a
/// scratch folder, and RFC 8032's first test key kept for it in memory.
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

/// Asks for a sync token of `store_id` at `now`, holding `held`.
fn ask(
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
    )
}

#[test]
fn a_token_given() {
    let worker = Worker::start(vec![given("bds1.abc", "test_atlas", "10:15:00")]);
    let host = host(&worker);
    let token = ask(&host, "test_atlas", None, at("10:00:00")).unwrap();
    assert_eq!(token.token(), "bds1.abc");
    assert_eq!(token.store(), "test_atlas");
    assert_eq!(token.ends(), at("10:15:00"));
    let debug = format!("{token:?}");
    assert!(!debug.contains("abc"), "{debug}");
    assert!(debug.contains("test_atlas"), "{debug}");
}

#[test]
fn a_token_of_another_store() {
    let worker = Worker::start(vec![given("bds1.abc", "test_boreas", "10:15:00")]);
    let host = host(&worker);
    let error = ask(&host, "test_atlas", None, at("10:00:00")).unwrap_err();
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
    let error = ask(&host, "test_atlas", None, at("10:00:00")).unwrap_err();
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
