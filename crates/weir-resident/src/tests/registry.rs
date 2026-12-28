//! An open store gives its drive's registry from the sync token that its
//! sync holds or its next, by the rules of each ask for the store's token,
//! to the bound that its tool names and to the store's shut
//! (a-timber-sync-tokens-answer-names-the-drives-registry,
//! a-sync-token-is-renewed-five-minutes-before-its-end,
//! a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour,
//! no-wait-on-another-tool-holds-a-resident-past-its-bounds,
//! no-record-of-weirs-holds-a-secret).
//!
//! Each open store syncs with a fake sync server on 127.0.0.1. The tests of
//! the ask's order and of its bound call the ask itself, over a source, a
//! memory and a halt of their own, with no store open.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use time::OffsetDateTime;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{CallError, DriveRegistry, Failure, SyncToken};
use weir_bounded::{Halt, TRY_FOR};

use super::backend::{failed, refused_key};
use super::health::once;
use super::sync::{given_synced, paused, synced, within, Answer, FakeSync, OfAnother, STORE};
use super::{build, folders, note, runtime, schema, spoken, Asked};
use crate::health::Memory;
use crate::registry::{ask, RegistryError};
use crate::store::{open, Opening};
use crate::sync::{headers_from, GivenTokens, TokenSource, Tokens};

/// The registry of the tests' drive.
const ACME: &str = "registry.example/acme";

/// The registry that the drive's owner names after [`ACME`].
const OTHER: &str = "registry.example/other";

/// What each token of the tests' source holds, before its number.
const SECRET: &str = "secret-token";

/// A bound that no test of an answer reaches.
const LONG: Duration = Duration::from_secs(10);

/// The registry `name`, with the drive's path `shop` in it.
fn registry(name: &str) -> DriveRegistry {
    DriveRegistry {
        name: name.to_string(),
        path: "shop".to_string(),
        hosted: true,
    }
}

/// A token that the tests' source gives: the minutes it has left, and the
/// name of the registry it holds, or none.
type Gives = (i64, Option<&'static str>);

/// What the tests' source does with each ask past the tokens it gives.
#[derive(Clone, Copy)]
enum Then {
    /// It fails the ask with the error.
    Fails(fn() -> CallError),
    /// It holds the ask until its halt is set, as a sync token call does.
    Holds,
    /// It never answers, whatever its halt.
    Never,
}

/// A source of tokens that gives `secret-token-<n>` for its n-th ask while
/// it has tokens to give, then does as `then` says, and records the held
/// token of each ask.
struct Source {
    gives: Vec<Gives>,
    then: Then,
    asks: Mutex<Vec<Option<String>>>,
}

impl Source {
    fn new(gives: &[Gives], then: Then) -> Arc<Source> {
        Arc::new(Source {
            gives: gives.to_vec(),
            then,
            asks: Mutex::default(),
        })
    }

    fn asks(&self) -> Vec<Option<String>> {
        self.asks.lock().unwrap().clone()
    }
}

impl Tokens for Source {
    fn token<'a>(
        &'a self,
        store_id: &'a str,
        held: Option<SyncToken>,
        halt: &'a Halt,
    ) -> Asked<'a> {
        let count = {
            let mut asks = self.asks.lock().unwrap();
            asks.push(held.map(|held| held.token().to_string()));
            asks.len()
        };
        let given = self.gives.get(count - 1).copied();
        Box::pin(async move {
            if let Some((minutes, named)) = given {
                let ends = OffsetDateTime::now_utc() + time::Duration::minutes(minutes);
                let token = SyncToken::new(&format!("{SECRET}-{count}"), store_id, ends);
                return Ok(match named {
                    Some(name) => token.with_registry(registry(name)),
                    None => token,
                });
            }
            match self.then {
                Then::Fails(error) => Err(error()),
                Then::Holds => {
                    halt.wait().await;
                    Err(failed(Failure::Halted))
                }
                Then::Never => std::future::pending().await,
            }
        })
    }
}

/// The cloud's refusal of the host's key.
fn refuses() -> CallError {
    failed(refused_key())
}

/// The words of [`unreached`].
const UNREACHED: &str = "no connection was made";

/// The failure of an ask that reached no cloud.
fn unreached() -> CallError {
    failed(Failure::Unreached(UNREACHED.into()))
}

/// What the ask reads of an open store: its source of tokens, the memory of
/// its sync and its halt.
struct Parts {
    source: Arc<TokenSource>,
    memory: Arc<Memory>,
    halt: Halt,
}

impl Parts {
    /// The parts of a store that syncs as its tool gives, with `tokens` as
    /// the tool's source.
    fn of(tokens: Arc<dyn Tokens>) -> Parts {
        let halt = Halt::default();
        Parts {
            source: Arc::new(TokenSource::new(Arc::new(GivenTokens::new(tokens)))),
            memory: Memory::new(&halt),
            halt,
        }
    }

    /// The ask for the registry of [`STORE`] with the bound `within`.
    async fn ask(&self, within: Duration) -> Result<Option<DriveRegistry>, RegistryError> {
        ask(STORE, &self.source, &self.memory, &self.halt, within).await
    }
}

#[test]
fn the_registry_of_the_token_held() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Source::new(&[(15, Some(ACME))], Then::Never);
        let store = given_synced(state.path(), &server.origin, tokens.clone(), &tasks).await;
        server.upgrades_once(1).await;
        for _ in 0..2 {
            assert_eq!(store.registry(LONG).await, Ok(Some(registry(ACME))));
        }
        assert_eq!(tokens.asks(), vec![None]);
        store.shut().await.unwrap();
    });
}

#[test]
fn the_registry_of_the_next_token() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Source::new(&[(4, Some(ACME)), (15, Some(OTHER))], Then::Never);
        let store = given_synced(state.path(), &server.origin, tokens.clone(), &tasks).await;
        server.upgrades_once(1).await;
        assert_eq!(store.registry(LONG).await, Ok(Some(registry(OTHER))));
        // The token given is held from then on, so the next ask asks nothing.
        assert_eq!(store.registry(LONG).await, Ok(Some(registry(OTHER))));
        assert_eq!(tokens.asks(), vec![None, Some(format!("{SECRET}-1"))]);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_cloud_that_names_no_registry() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Source::new(&[(15, None)], Then::Never);
        let store = given_synced(state.path(), &server.origin, tokens.clone(), &tasks).await;
        server.upgrades_once(1).await;
        assert_eq!(store.registry(LONG).await, Ok(None));
        assert_eq!(tokens.asks(), vec![None]);
        store.shut().await.unwrap();
    });
}

#[test]
fn the_registry_of_a_store_with_no_backend() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let opening = Opening::new(
            &folders(state.path()),
            "notes",
            "local",
            schema(),
            spoken(),
            build(),
        );
        let store = open(opening, &TaskTracker::new(), CancellationToken::new())
            .await
            .unwrap();
        let refusal = store.registry(LONG).await.expect_err("no backend");
        assert_eq!(
            refusal,
            RegistryError::NoBackend {
                store: "notes_local".to_string()
            }
        );
        let words = refusal.to_string();
        for part in ["notes_local", "no backend"] {
            assert!(words.contains(part), "{words} names no {part}");
        }
        store.shut().await.unwrap();
    });
}

#[test]
fn a_registrys_ask_that_the_cloud_refuses() {
    paused().block_on(async {
        let tokens = Source::new(&[], Then::Fails(refuses));
        let parts = Parts::of(tokens.clone());
        let mut words = vec![];
        for _ in 0..2 {
            let failure = parts.ask(LONG).await.expect_err("the cloud refuses");
            assert!(
                matches!(&failure, RegistryError::Token { store, .. } if store == STORE),
                "{failure:?}"
            );
            words.push(failure.to_string());
        }
        let connects = headers_from(
            STORE,
            parts.source.clone(),
            None,
            &parts.halt,
            parts.memory.clone(),
        );
        words.push(connects().await.expect_err("no headers").to_string());
        for words in &words {
            assert!(words.contains(STORE), "{words}");
            assert!(words.contains("`key`"), "{words}");
        }
        assert_eq!(tokens.asks().len(), 1, "the cloud was asked again");
    });
}

#[test]
fn a_registrys_ask_after_a_connections_refusal() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Source::new(&[], Then::Fails(refuses));
        let store = synced(
            state.path(),
            scratch.path(),
            &server.origin,
            tokens.clone(),
            &tasks,
        )
        .await;
        once(&store, "the connection's refusal", |sync| {
            sync.token_refusal.is_some()
        })
        .await;
        let failure = store.registry(LONG).await.expect_err("the refusal is kept");
        assert!(failure.to_string().contains("`key`"), "{failure}");
        assert_eq!(tokens.asks().len(), 1, "the cloud was asked again");
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .expect("the store stays open");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_registrys_ask_that_reaches_no_cloud() {
    paused().block_on(async {
        let tokens = Source::new(&[], Then::Fails(unreached));
        let parts = Parts::of(tokens.clone());
        for asks in 1..=2 {
            let failure = parts.ask(LONG).await.expect_err("no cloud is reached");
            let words = failure.to_string();
            assert!(words.contains(STORE), "{words}");
            assert!(words.contains(UNREACHED), "{words}");
            assert_eq!(tokens.asks().len(), asks);
        }
        let health = parts.memory.cloud(false, 0, 0);
        assert_eq!(health.token_refusal, None);
        let last = health.last_error.expect("no last error");
        assert!(last.words.contains(UNREACHED), "{last:?}");
    });
}

#[test]
fn a_token_source_that_never_answers() {
    paused().block_on(async {
        for (bound, limit) in [
            (Duration::from_secs(2), Duration::from_secs(2)),
            (Duration::from_secs(60 * 60), TRY_FOR),
        ] {
            let parts = Parts::of(Source::new(&[], Then::Never));
            let begun = Instant::now();
            let failure = parts.ask(bound).await.expect_err("no answer came");
            let waited = begun.elapsed();
            assert!(
                waited >= limit && waited < limit + Duration::from_millis(100),
                "the ask ended after {waited:?}, not {limit:?}"
            );
            assert_eq!(
                failure,
                RegistryError::AtLimit {
                    store: STORE.to_string(),
                    limit,
                }
            );
            let words = failure.to_string();
            for part in [STORE, &weir_bounded::span(limit)] {
                assert!(words.contains(part), "{words} names no {part}");
            }
            let health = parts.memory.cloud(false, 0, 0);
            assert_eq!(health.last_error, None, "the bound left a last error");
        }
    });
}

#[test]
fn a_store_shut_during_the_registrys_ask() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Source::new(&[], Then::Holds);
        let store = given_synced(state.path(), &server.origin, tokens.clone(), &tasks).await;
        // The first ask is the first connection's, and the second the tool's.
        within(|| !tokens.asks().is_empty(), "the connection's ask").await;
        let asks = async {
            let failure = store.registry(LONG).await.expect_err("the store shuts");
            (failure, Instant::now())
        };
        let shuts = async {
            within(|| tokens.asks().len() == 2, "the registry's ask").await;
            let shut = Instant::now();
            store.shut().await.unwrap();
            shut
        };
        let ((failure, ended), shut) = tokio::join!(asks, shuts);
        assert_eq!(
            failure,
            RegistryError::Shut {
                store: STORE.to_string()
            }
        );
        assert!(failure.to_string().contains("is shut"), "{failure}");
        let after = ended.saturating_duration_since(shut);
        assert!(
            after < Duration::from_secs(1),
            "the ask ended {after:?} after the shut"
        );
    });
}

#[test]
fn the_registry_of_a_shut_store() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Source::new(&[(4, Some(ACME))], Then::Never);
        let store = given_synced(state.path(), &server.origin, tokens.clone(), &tasks).await;
        server.upgrades_once(1).await;
        store.shut().await.unwrap();
        let asks = tokens.asks();
        let failure = store.registry(LONG).await.expect_err("the store is shut");
        assert_eq!(
            failure,
            RegistryError::Shut {
                store: STORE.to_string()
            }
        );
        assert_eq!(tokens.asks(), asks, "a shut store asked for a token");
    });
}

#[test]
fn no_failure_holds_a_part_of_the_token() {
    paused().block_on(async {
        for then in [
            Then::Fails(refuses),
            Then::Fails(unreached),
            Then::Never,
            Then::Holds,
        ] {
            let tokens = Source::new(&[(4, Some(ACME))], then);
            let parts = Parts::of(tokens.clone());
            parts.ask(LONG).await.expect("the first token");
            if matches!(then, Then::Holds) {
                let halt = parts.halt.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    halt.halt();
                });
            }
            let failure = parts.ask(LONG).await.expect_err("the token held is due");
            assert_eq!(tokens.asks()[1], Some(format!("{SECRET}-1")));
            holds_no(SECRET, &failure);
        }
        let failure = Parts::of(Arc::new(OfAnother::default()))
            .ask(LONG)
            .await
            .expect_err("a token of another store");
        assert!(failure.to_string().contains("notes_other"), "{failure}");
        holds_no(OfAnother::TOKEN, &failure);
    });
}

/// Checks that neither the words of `failure` nor its debug form hold
/// `secret`.
fn holds_no(secret: &str, failure: &RegistryError) {
    for shown in [failure.to_string(), format!("{failure:?}")] {
        assert!(!shown.contains(secret), "{shown}");
    }
}
