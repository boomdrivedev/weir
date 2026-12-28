//! An open store answers its sync health: whether it is connected, how
//! many of its events wait to go, its sync's last error, and the cloud's
//! refusal of its push, and a store with no backend answers that it has
//! none (store-sync-health, store-sync,
//! a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend,
//! a-refused-push-waits-on-its-copy-and-is-shown).
//!
//! Each store with a backend syncs with LiveStore's own mock backend in
//! place of the cloud, from a `host.toml` that names the store's drive, so
//! no test reaches the network. The mock connects and falls on the test's
//! word, fails the pushes and the pulls that the test names, and takes
//! each other push. A push that the cloud's object refuses fails with the
//! cloud's answer as LiveStore's own client gives it.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use livestore_sync::testing::{
    ClientIdentity, EventFactory, MockSyncBackend, MockSyncBackendOptions, PullFailure, PushFailure,
};
use livestore_sync::{
    BackendIdMismatchError, PullError, PushError, ServerAheadError, UnknownError,
};
use livestore_sync_cf::map_rpc_client_error;
use livestore_sync_cf::transport::{SocketError, SocketErrorKind, SyncError};
use serde_json::json;
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::write_attachment;

use super::backend::{attachment, Refusing};
use super::commit::notes_of;
use super::{build, folders, note, runtime, schema, spoken};
use crate::health::{CloudSync, Heads, PushAnswer, SyncFailure, SyncHealth};
use crate::store::{open, open_with, OpenStore, Opening};
use crate::sync::{refusal_of, Attached, Refused};

/// The drive of the tests' stores, which `host.toml` names.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// How long a test waits for what it looks for.
const WAITS: Duration = Duration::from_secs(10);

/// The words of each push that the tests' backend fails.
const PUSH_FAILS: &str = "the test's backend takes no push";

/// The failure of a push that the backend fails, with [`PUSH_FAILS`].
fn push_fails() -> PushFailure {
    Arc::new(|_: &[_]| UnknownError::new(PUSH_FAILS).into())
}

/// The cloud's words of a refused push of a note, for want of a
/// permission.
const NEEDS_WRITE: &str = "v1.NoteWritten needs notes.write, which the caller does not hold";

/// The cloud's answer to a push that its object fails with `words`.
fn answer(words: &str) -> SyncError {
    SyncError::Unknown(json!({"cause": {"name": "PushRefused", "message": words}}))
}

/// The failure of a push that the cloud's object fails with `words`, as
/// LiveStore's client gives the cloud's answer.
fn answered(words: &str) -> PushError {
    map_rpc_client_error(answer(words))
}

/// The failure of each push that the backend fails with `words`, as the
/// cloud's object does.
fn answers(words: &'static str) -> PushFailure {
    Arc::new(move |_: &[_]| answered(words))
}

/// The cloud's words of a refused push of an event that no store of the
/// tests pushes.
const TASK_MOVED: &str = "v1.TaskMoved needs tasks.write, which the caller does not hold";

/// The cloud's words of a push that its object cannot check now, which
/// name no event.
const NO_ANSWER: &str = "R2 did not answer the head of a file the push lists";

/// The cloud's words of a refused push of a note that lists a file that the
/// cloud does not hold.
const NO_FILE: &str = "v1.NoteWritten lists a file that R2 does not hold";

/// The failure of each push that the backend fails, each push failed in
/// turn by the next of `failures`, and each push after the last by the
/// last.
fn in_turn(failures: Vec<PushFailure>) -> PushFailure {
    let pushes = AtomicUsize::new(0);
    Arc::new(move |batch: &[_]| {
        let push = pushes.fetch_add(1, Ordering::SeqCst);
        failures[push.min(failures.len() - 1)](batch)
    })
}

/// The words of each pull that the tests' backend fails.
const PULL_FAILS: &str = "the test's backend gives no pull";

/// The failure of a pull that the backend fails, with [`PULL_FAILS`].
fn pull_fails() -> PullFailure {
    Arc::new(|| PullError::from(UnknownError::new(PULL_FAILS)))
}

/// A mock backend that starts not connected and connects when the store's
/// sync connects.
fn mock() -> MockSyncBackend {
    MockSyncBackend::new(MockSyncBackendOptions::default())
}

/// Opens `notes_<drive>` with the folders of `root`, with a `host.toml` in
/// `scratch` that names the drive, its sync's backend made by `mock`'s
/// constructor.
async fn synced(
    root: &Path,
    scratch: &Path,
    mock: &MockSyncBackend,
    tasks: &TaskTracker,
) -> OpenStore {
    let host_toml = scratch.join("host.toml");
    write_attachment(&host_toml, &attachment("https://cloud.example", &[DRIVE])).unwrap();
    let mut opening = Opening::new(&folders(root), "notes", DRIVE, schema(), spoken(), build());
    opening.attached = Some(Attached {
        host_toml,
        tokens: Arc::new(Refusing::default()),
    });
    let mock = mock.clone();
    open_with(opening, tasks, CancellationToken::new(), move |_, _| {
        mock.constructor()
    })
    .await
    .expect("the store opens")
}

/// The sync of a store with the cloud as its backend, from its health.
pub(crate) fn cloud(store: &OpenStore) -> CloudSync {
    match store.health() {
        SyncHealth::Cloud(sync) => sync,
        SyncHealth::NoBackend => panic!("the store {} answers no backend", store.id()),
    }
}

/// The store's sync once `holds` holds of it, looking every 10 ms for at
/// most [`WAITS`], or a failure naming `what` and the sync last seen.
pub(crate) async fn once(
    store: &OpenStore,
    what: &str,
    holds: impl Fn(&CloudSync) -> bool,
) -> CloudSync {
    let found = tokio::time::timeout(WAITS, async {
        loop {
            let sync = cloud(store);
            if holds(&sync) {
                return sync;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    found.unwrap_or_else(|_| panic!("{what} did not come within {WAITS:?}: {:?}", cloud(store)))
}

/// Returns once `mock` holds `count` events, looking every 10 ms for at
/// most [`WAITS`].
async fn holding(mock: &MockSyncBackend, count: usize) {
    let held = tokio::time::timeout(WAITS, async {
        while mock.events().await.len() < count {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    held.unwrap_or_else(|_| panic!("the backend did not hold {count} events within {WAITS:?}"));
}

#[test]
fn a_store_of_the_drive_local() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let opening = Opening::new(
            &folders(state.path()),
            "notes",
            "local",
            schema(),
            spoken(),
            build(),
        );
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .expect("the store opens");
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        assert_eq!(store.health(), SyncHealth::NoBackend);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_store_whose_backend_takes_each_event() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        let opened = OffsetDateTime::now_utc();
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        holding(&backend, 1).await;
        let sync = once(
            &store,
            "no event waiting, and the note on the copy",
            |sync| sync.waiting == 0 && sync.heads.copy == 1,
        )
        .await;
        let answer = sync.last_answer.clone().expect("the object's answer");
        assert_eq!(answer.words, "the object took the push of 1 event");
        assert!(answer.at >= opened, "{answer:?}");
        assert_eq!(
            sync,
            CloudSync {
                connected: true,
                waiting: 0,
                caught_up: true,
                heads: Heads {
                    object: Some(0),
                    copy: 1,
                },
                last_error: None,
                token_refusal: None,
                push_refusal: None,
                facts_refusal: None,
                last_answer: Some(answer),
                head_refusal: None,
                proof: None,
            }
        );
        assert_eq!(sync.waits(store.id()), None);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_backend_that_falls_and_comes_back() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        once(&store, "the connection", |sync| sync.connected).await;
        backend.disconnect();
        once(&store, "the fall", |sync| !sync.connected).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(
            !cloud(&store).connected,
            "connected while the backend is down"
        );
        backend.connect();
        once(&store, "the connection again", |sync| sync.connected).await;
        store.shut().await.unwrap();
    });
}

#[test]
fn a_socket_that_closes_with_nothing_to_open_it() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        once(&store, "the connection", |sync| sync.connected).await;
        // LiveStore's mock pulls and pushes while it is down, so neither
        // opens it again: only the watch does.
        backend.disconnect();
        once(&store, "the fall", |sync| !sync.connected).await;
        let fell = tokio::time::Instant::now();
        once(&store, "the connection again", |sync| sync.connected).await;
        let again = fell.elapsed();
        assert!(
            again >= Duration::from_millis(700) && again <= Duration::from_secs(2),
            "the watch opened the socket again after {again:?}, not on its backoff"
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn the_words_of_what_waits() {
    let at = OffsetDateTime::from_unix_timestamp(1_797_564_920).unwrap();
    let ahead = CloudSync {
        connected: true,
        waiting: 1,
        caught_up: true,
        heads: Heads {
            object: Some(4),
            copy: 4,
        },
        last_error: None,
        token_refusal: None,
        push_refusal: None,
        facts_refusal: None,
        last_answer: Some(PushAnswer {
            words: "the object is ahead of the push (ServerAheadError: minimum expected 2, provided 1), \
                    so the sync pulls again from the store's head"
                .to_string(),
            at,
        }),
        head_refusal: None,
        proof: None,
    };
    assert_eq!(
        ahead.waits("notes_d1").as_deref(),
        Some(
            "the store notes_d1 holds 1 event that its object has not taken; \
             the object's last answer to a push of the store, at 2026-12-18T03:35:20Z: \
             the object is ahead of the push (ServerAheadError: minimum expected 2, provided 1), \
             so the sync pulls again from the store's head"
        )
    );
    let taken = CloudSync {
        waiting: 0,
        ..ahead
    };
    assert_eq!(taken.waits("notes_d1"), None);
}

#[test]
fn the_words_of_a_store_that_is_not_connected() {
    let at = OffsetDateTime::from_unix_timestamp(1_797_564_920).unwrap();
    let fallen = CloudSync {
        connected: false,
        waiting: 2,
        caught_up: true,
        heads: Heads {
            object: Some(4),
            copy: 4,
        },
        last_error: Some(SyncFailure {
            words: "IsOfflineError: socket closed".to_string(),
            at,
        }),
        token_refusal: None,
        push_refusal: None,
        facts_refusal: None,
        last_answer: None,
        head_refusal: None,
        proof: None,
    };
    assert_eq!(
        fallen.waits("notes_d1").as_deref(),
        Some(
            "the store notes_d1 holds 2 events that its object has not taken; \
             no push of the store has had an answer from the object; \
             the store is not connected to its object; \
             the sync's last error, at 2026-12-18T03:35:20Z: IsOfflineError: socket closed"
        )
    );
}

#[test]
fn two_notes_the_backend_does_not_take() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(push_fails()));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        for (id, text) in [("note-1", "Milk."), ("note-2", "Bread.")] {
            store.commit(vec![note(id, text).into()]).await.unwrap();
        }
        once(&store, "two events waiting", |sync| sync.waiting == 2).await;
        assert!(backend.events().await.is_empty(), "the backend took a push");
        backend.fail_next_pushes(0, None);
        holding(&backend, 2).await;
        once(&store, "no event waiting", |sync| sync.waiting == 0).await;
        store.shut().await.unwrap();
    });
}

#[test]
fn a_push_that_fails() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(push_fails()));
        let opened = OffsetDateTime::now_utc();
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let sync = once(&store, "the push's error", |sync| sync.last_error.is_some()).await;
        let failure = sync.last_error.unwrap();
        assert!(failure.words.contains(PUSH_FAILS), "{failure:?}");
        assert!(failure.at >= opened, "{failure:?} is earlier than {opened}");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_pull_that_fails() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pulls(1, Some(pull_fails()));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        let sync = once(&store, "the pull's error", |sync| sync.last_error.is_some()).await;
        let failure = sync.last_error.unwrap();
        assert!(failure.words.contains(PULL_FAILS), "{failure:?}");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_server_that_is_ahead() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        let answered = Arc::new(AtomicBool::new(false));
        let told = answered.clone();
        let ahead: PushFailure = Arc::new(move |_: &[_]| {
            told.store(true, Ordering::SeqCst);
            ServerAheadError {
                minimum_expected_num: 2,
                provided_num: 1,
            }
            .into()
        });
        backend.fail_next_pushes(1, Some(ahead));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        tokio::time::timeout(WAITS, async {
            while !answered.load(Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the store pushed nothing");
        let mut other = EventFactory::new(ClientIdentity::new("another"));
        let theirs = other.next(
            "v1.NoteWritten",
            serde_json::json!({"id": "note-2", "text": "Bread."}),
        );
        backend.advance(vec![theirs]).await;
        holding(&backend, 2).await;
        let sync = once(&store, "no event waiting", |sync| sync.waiting == 0).await;
        assert_eq!(sync.last_error, None);
        let held = backend.events().await;
        assert_eq!(held[1].args["id"], "note-1", "{held:?}");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_failure_that_the_sync_gets_past() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(1, Some(push_fails()));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        holding(&backend, 1).await;
        let sync = once(&store, "no event waiting", |sync| sync.waiting == 0).await;
        assert!(sync.connected, "{sync:?}");
        let failure = sync.last_error.expect("the push's error");
        assert!(failure.words.contains(PUSH_FAILS), "{failure:?}");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_store_shut_with_an_event_that_waits() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(push_fails()));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let open = once(&store, "the push's error", |sync| {
            sync.connected && sync.waiting == 1 && sync.last_error.is_some()
        })
        .await;
        store.shut().await.unwrap();
        let shut = cloud(&store);
        assert!(!shut.connected, "{shut:?}");
        assert_eq!(shut.waiting, 1, "{shut:?}");
        let failure = shut.last_error.expect("the push's error");
        assert!(failure.words.contains(PUSH_FAILS), "{failure:?}");
        assert_eq!(Some(failure), open.last_error);
    });
}

#[test]
fn a_push_that_the_cloud_refuses_for_a_permission() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(answers(NEEDS_WRITE)));
        let opened = OffsetDateTime::now_utc();
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let sync = once(&store, "the push's refusal", |sync| {
            sync.push_refusal.is_some() && sync.waiting == 1 && sync.last_error.is_some()
        })
        .await;
        let refusal = sync.push_refusal.expect("the push's refusal");
        assert_eq!(refusal.event, "v1.NoteWritten", "{refusal:?}");
        assert_eq!(refusal.reason, NEEDS_WRITE, "{refusal:?}");
        assert!(
            refusal.since >= opened,
            "{refusal:?} is earlier than {opened}"
        );
        let failure = sync.last_error.expect("the push's failure");
        assert_eq!(failure.words, answered(NEEDS_WRITE).to_string());
        store.shut().await.unwrap();
    });
}

#[test]
fn the_answer_of_a_server_that_is_ahead() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        let ahead: PushFailure = Arc::new(|_: &[_]| {
            ServerAheadError {
                minimum_expected_num: 2,
                provided_num: 1,
            }
            .into()
        });
        backend.fail_next_pushes(1, Some(ahead));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let sync = once(&store, "the object's answer", |sync| {
            sync.last_answer.is_some()
        })
        .await;
        assert_eq!(
            sync.last_answer.map(|answer| answer.words).as_deref(),
            Some(
                "the object is ahead of the push (ServerAheadError: minimum expected 2, provided 1), \
                 so the sync pulls again from the store's head"
            )
        );
        assert_eq!(sync.waiting, 1, "the note no longer waits");
        assert_eq!(sync.last_error, None);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_push_that_the_cloud_refuses() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(answers(NEEDS_WRITE)));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let sync = once(&store, "the object's answer", |sync| {
            sync.last_answer.is_some()
        })
        .await;
        assert_eq!(
            sync.last_answer.map(|answer| answer.words),
            Some(format!("the object refused the push: {NEEDS_WRITE}"))
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn a_push_refused_again_for_the_same_reason() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        let refusals = Arc::new(AtomicUsize::new(0));
        let counted = refusals.clone();
        let refuses: PushFailure = Arc::new(move |_: &[_]| {
            counted.fetch_add(1, Ordering::SeqCst);
            answered(NEEDS_WRITE)
        });
        backend.fail_next_pushes(usize::MAX, Some(refuses));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let mut seen = once(&store, "the first refusal", |sync| {
            sync.push_refusal.is_some()
        })
        .await;
        let first = seen.push_refusal.clone().expect("the first refusal");
        for count in [2, 3] {
            let before = seen.last_error.clone().expect("a refused push's failure");
            seen = once(&store, &format!("refusal {count}"), |sync| {
                refusals.load(Ordering::SeqCst) >= count
                    && sync
                        .last_error
                        .as_ref()
                        .is_some_and(|failure| failure.at > before.at)
            })
            .await;
        }
        assert_eq!(seen.push_refusal, Some(first));
        store.shut().await.unwrap();
    });
}

#[test]
fn a_push_refused_for_a_new_reason() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(
            usize::MAX,
            Some(in_turn(vec![answers(NEEDS_WRITE), answers(NO_FILE)])),
        );
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let first = once(&store, "the first refusal", |sync| {
            sync.push_refusal
                .as_ref()
                .is_some_and(|refusal| refusal.reason == NEEDS_WRITE)
        })
        .await
        .push_refusal
        .expect("the first refusal");
        let second = once(&store, "the second refusal", |sync| {
            sync.push_refusal
                .as_ref()
                .is_some_and(|refusal| refusal.reason == NO_FILE)
        })
        .await
        .push_refusal
        .expect("the second refusal");
        assert_eq!(second.event, "v1.NoteWritten", "{second:?}");
        assert!(
            second.since > first.since,
            "{second:?} is no later than {first:?}"
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn a_refusal_whose_cause_is_fixed() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(2, Some(answers(NEEDS_WRITE)));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        once(&store, "the push's refusal", |sync| {
            sync.push_refusal.is_some()
        })
        .await;
        holding(&backend, 1).await;
        let sync = once(&store, "no event waiting", |sync| {
            sync.waiting == 0 && sync.push_refusal.is_none()
        })
        .await;
        let failure = sync.last_error.expect("the refused push's failure");
        assert_eq!(failure.words, answered(NEEDS_WRITE).to_string());
        store.shut().await.unwrap();
    });
}

#[test]
fn a_failure_after_a_refusal() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(
            usize::MAX,
            Some(in_turn(vec![answers(NEEDS_WRITE), push_fails()])),
        );
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let refused = once(&store, "the push's refusal", |sync| {
            sync.push_refusal.is_some()
        })
        .await
        .push_refusal;
        let sync = once(&store, "the second push's error", |sync| {
            sync.last_error
                .as_ref()
                .is_some_and(|failure| failure.words.contains(PUSH_FAILS))
        })
        .await;
        assert_eq!(sync.push_refusal, refused);
        store.shut().await.unwrap();
    });
}

#[test]
fn an_object_that_cannot_check_the_push_now() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(answers(NO_ANSWER)));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let sync = once(&store, "the push's error", |sync| sync.last_error.is_some()).await;
        assert_eq!(sync.push_refusal, None, "{sync:?}");
        let failure = sync.last_error.expect("the push's error");
        assert_eq!(failure.words, answered(NO_ANSWER).to_string());
        store.shut().await.unwrap();
    });
}

#[test]
fn words_that_name_an_event_of_no_push() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(answers(TASK_MOVED)));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let sync = once(&store, "the push's error", |sync| sync.last_error.is_some()).await;
        assert_eq!(sync.push_refusal, None, "{sync:?}");
        let failure = sync.last_error.expect("the push's error");
        assert_eq!(failure.words, answered(TASK_MOVED).to_string());
        store.shut().await.unwrap();
    });
}

#[test]
fn a_refused_note_with_a_text_of_its_own() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(answers(NEEDS_WRITE)));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "private-text-1").into()])
            .await
            .unwrap();
        let sync = once(&store, "the push's refusal", |sync| {
            sync.push_refusal.is_some() && sync.last_error.is_some()
        })
        .await;
        let refusal = sync.push_refusal.expect("the push's refusal");
        let health = format!("{:?}", store.health());
        for (part, words) in [
            ("event", refusal.event.as_str()),
            ("reason", refusal.reason.as_str()),
            ("health", health.as_str()),
        ] {
            assert!(
                !words.contains("private-text-1"),
                "the {part} holds the note's text: {words}"
            );
        }
        store.shut().await.unwrap();
    });
}

#[test]
fn a_store_shut_while_its_push_is_refused() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(answers(NEEDS_WRITE)));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let open = once(&store, "the push's refusal", |sync| {
            sync.connected && sync.waiting == 1 && sync.push_refusal.is_some()
        })
        .await;
        store.shut().await.unwrap();
        let shut = cloud(&store);
        assert!(!shut.connected, "{shut:?}");
        assert_eq!(shut.waiting, 1, "{shut:?}");
        let refusal = shut.push_refusal.expect("the push's refusal");
        assert_eq!(refusal.event, "v1.NoteWritten", "{refusal:?}");
        assert_eq!(refusal.reason, NEEDS_WRITE, "{refusal:?}");
        assert_eq!(Some(refusal), open.push_refusal);
        let answer = shut.last_answer.expect("the object's answer");
        assert_eq!(
            answer.words,
            format!("the object refused the push: {NEEDS_WRITE}")
        );
        assert!(
            open.last_answer
                .is_some_and(|before| before.at <= answer.at),
            "{answer:?}"
        );
    });
}

#[test]
fn two_notes_refused_until_the_cause_is_fixed() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let backend = mock();
        backend.fail_next_pushes(usize::MAX, Some(answers(NEEDS_WRITE)));
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        let notes = [("note-1", "Milk."), ("note-2", "Bread.")];
        store
            .commit(vec![note(notes[0].0, notes[0].1).into()])
            .await
            .unwrap();
        once(&store, "the push's refusal", |sync| {
            sync.push_refusal.is_some()
        })
        .await;
        store
            .commit(vec![note(notes[1].0, notes[1].1).into()])
            .await
            .unwrap();
        once(&store, "two events waiting", |sync| {
            sync.waiting == 2 && sync.push_refusal.is_some()
        })
        .await;
        let held = notes_of(&store.store().expect("the store is open"));
        let written: Vec<(String, String)> = notes
            .iter()
            .map(|(id, text)| (id.to_string(), text.to_string()))
            .collect();
        assert_eq!(held, written);
        assert!(backend.events().await.is_empty(), "the backend took a push");
        backend.fail_next_pushes(0, None);
        holding(&backend, 2).await;
        let taken: Vec<(String, String)> = backend
            .events()
            .await
            .iter()
            .map(|event| (event.name.clone(), event.args["id"].to_string()))
            .collect();
        assert_eq!(
            taken,
            [
                ("v1.NoteWritten".to_string(), r#""note-1""#.to_string()),
                ("v1.NoteWritten".to_string(), r#""note-2""#.to_string()),
            ]
        );
        once(&store, "no event waiting", |sync| {
            sync.waiting == 0 && sync.push_refusal.is_none()
        })
        .await;
        store.shut().await.unwrap();
    });
}

#[test]
fn the_reading_of_a_pushs_failure() {
    let refused = |event: &str, reason: &str| {
        Some(Refused {
            event: event.to_string(),
            reason: reason.to_string(),
        })
    };
    let quoted = r#"v1.NoteWritten fails the check "notes\unique" of its table"#;
    let offline: PushError = map_rpc_client_error(SyncError::Socket(SocketError {
        kind: SocketErrorKind::Close { code: 1011 },
        message: answer(NEEDS_WRITE).to_string(),
    }));
    let panicked = PushError::from(UnknownError::with_note(
        format!(
            "called `Result::unwrap()` on an `Err` value: {}",
            answer(NEEDS_WRITE)
        ),
        "the sync's push panicked",
    ));
    let ahead = PushError::from(ServerAheadError {
        minimum_expected_num: 2,
        provided_num: 1,
    });
    let other_log = PushError::from(BackendIdMismatchError {
        expected: format!("{:?}", json!(NEEDS_WRITE)),
        received: "backend-2".to_string(),
    });
    let note: &[&str] = &["v1.NoteWritten"];
    let cases: [(&str, PushError, &[&str], Option<Refused>); 19] = [
        (
            "a size over the cap",
            answered(
                "v1.NoteWritten is 1200000 bytes in one message, over the 900000 a message carries",
            ),
            note,
            refused(
                "v1.NoteWritten",
                "v1.NoteWritten is 1200000 bytes in one message, over the 900000 a message carries",
            ),
        ),
        (
            "a version the store does not speak",
            answered("v2.NoteWritten is an event the store does not speak"),
            &["v2.NoteWritten"],
            refused(
                "v2.NoteWritten",
                "v2.NoteWritten is an event the store does not speak",
            ),
        ),
        (
            "a schema the arguments fail",
            answered("v1.NoteWritten does not match its schema"),
            note,
            refused("v1.NoteWritten", "v1.NoteWritten does not match its schema"),
        ),
        (
            "a permission",
            answered(NEEDS_WRITE),
            note,
            refused("v1.NoteWritten", NEEDS_WRITE),
        ),
        (
            "a maker",
            answered("v1.NoteWritten names its maker in author, and the caller is not them"),
            note,
            refused(
                "v1.NoteWritten",
                "v1.NoteWritten names its maker in author, and the caller is not them",
            ),
        ),
        (
            "a check of the tables",
            answered("v1.NoteWritten writes a note whose id the store holds"),
            note,
            refused(
                "v1.NoteWritten",
                "v1.NoteWritten writes a note whose id the store holds",
            ),
        ),
        (
            "a file that R2 does not hold",
            answered("v1.NoteWritten lists a file that R2 does not hold"),
            note,
            refused(
                "v1.NoteWritten",
                "v1.NoteWritten lists a file that R2 does not hold",
            ),
        ),
        (
            "a number out of order",
            answered("v1.NoteWritten has the number 4, which does not follow the head 2"),
            note,
            refused(
                "v1.NoteWritten",
                "v1.NoteWritten has the number 4, which does not follow the head 2",
            ),
        ),
        (
            "the second event of a push",
            answered("v1.NoteArchived needs notes.archive, which the caller does not hold"),
            &["v1.NoteWritten", "v1.NoteArchived"],
            refused(
                "v1.NoteArchived",
                "v1.NoteArchived needs notes.archive, which the caller does not hold",
            ),
        ),
        (
            "words with a quote and a backslash",
            answered(quoted),
            note,
            refused("v1.NoteWritten", quoted),
        ),
        (
            "an answer that the object cannot check the push now",
            answered(NO_ANSWER),
            note,
            None,
        ),
        (
            "words that name an event of no push",
            answered(TASK_MOVED),
            note,
            None,
        ),
        (
            "words that begin with a shorter name than a pushed event's",
            answered("v1.Note needs notes.write, which the caller does not hold"),
            note,
            None,
        ),
        (
            "words whose first name runs on past a pushed event's",
            answered(NEEDS_WRITE),
            &["v1.Note"],
            None,
        ),
        (
            "a pushed event's name with no words after it",
            answered("v1.NoteWritten"),
            note,
            None,
        ),
        ("a failure that reached no object", offline, note, None),
        (
            "a push that weir's retries failed on a panic",
            panicked,
            note,
            None,
        ),
        ("a server that is ahead", ahead, note, None),
        ("a different log", other_log, note, None),
    ];
    for (case, failure, pushed, expected) in cases {
        let pushed: Vec<String> = pushed.iter().map(ToString::to_string).collect();
        assert_eq!(
            refusal_of(&failure, &pushed),
            expected,
            "{case}: {failure:?}"
        );
    }
}
