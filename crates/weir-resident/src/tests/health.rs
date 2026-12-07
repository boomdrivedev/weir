//! An open store answers its sync health: whether it is connected, how
//! many of its events wait to go, and its sync's last error, and a store
//! with no backend answers that it has none (store-sync-health,
//! a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend).
//!
//! Each store with a backend syncs with LiveStore's own mock backend in
//! place of the cloud, from a `host.toml` that names the store's drive, so
//! no test reaches the network. The mock connects and falls on the test's
//! word, fails the pushes and the pulls that the test names, and takes
//! each other push.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use livestore_sync::testing::{
    ClientIdentity, EventFactory, MockSyncBackend, MockSyncBackendOptions, PullFailure, PushFailure,
};
use livestore_sync::{PullError, ServerAheadError, UnknownError};
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::write_attachment;

use super::backend::{attachment, Refusing};
use super::{note, runtime, schema};
use crate::health::{CloudSync, SyncHealth};
use crate::store::{open, open_with, OpenStore, Opening};
use crate::sync::Attached;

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

/// Opens `notes_<drive>` in `state`, with a `host.toml` in `scratch` that
/// names the drive, its sync's backend made by `mock`'s constructor.
async fn synced(
    state: &Path,
    scratch: &Path,
    mock: &MockSyncBackend,
    tasks: &TaskTracker,
) -> OpenStore {
    let host_toml = scratch.join("host.toml");
    write_attachment(&host_toml, &attachment("https://cloud.example", &[DRIVE])).unwrap();
    let mut opening = Opening::new(state, "notes", DRIVE, schema());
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
        let opening = Opening::new(state.path(), "notes", "local", schema());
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
        let store = synced(state.path(), scratch.path(), &backend, &tasks).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        holding(&backend, 1).await;
        let sync = once(&store, "no event waiting", |sync| sync.waiting == 0).await;
        assert_eq!(
            sync,
            CloudSync {
                connected: true,
                waiting: 0,
                last_error: None,
                token_refusal: None,
                push_refusal: None,
            }
        );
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
