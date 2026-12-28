//! A tool waits until its store's events have their place in the order of
//! the store's object (store-sync-health). The object is the kit's fake
//! cloud on 127.0.0.1, which holds a client's pushes until the test lets
//! them go, so the tests force the order and run on a real clock.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use tokio::task::JoinHandle;
use tokio_util::task::TaskTracker;

use super::ahead::{client, ids, within};
use super::{note, runtime, schema, spoken};
use crate::kit::{self, Cloud, Setup};
use crate::store::OpenStore;
use crate::wait::Ended;

/// How long a test waits for a step of its order.
const STEP: Duration = Duration::from_secs(10);

/// The client's token.
const TOKEN: &str = "token-settled";

/// Runs `test` with an object that holds the pushes of the client of
/// [`TOKEN`], and that client's store, which it shuts after it.
fn with_held<F: Future<Output = ()>>(test: impl FnOnce(Arc<Cloud>, Arc<OpenStore>) -> F) {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let object = Arc::new(Cloud::serve().await);
        object.hold_pushes_of(TOKEN);
        let store = Arc::new(client(root.path(), &object, TOKEN, &TaskTracker::new()).await);
        test(object, store.clone()).await;
        store.shut().await.unwrap();
    });
}

/// Commits the note `id` to `store`, and waits until its push is the
/// `pushes`th that the object holds.
async fn pushed(object: &Cloud, store: &OpenStore, id: &str, pushes: usize) {
    store.commit(vec![note(id, "Milk.").into()]).await.unwrap();
    within(
        STEP,
        || object.pushes_of(TOKEN).len() == pushes,
        "the push of the note",
    )
    .await;
}

/// A wait on `store`, begun before this returns.
async fn waiting(store: &Arc<OpenStore>) -> JoinHandle<Result<(), Ended>> {
    let (begun, begins) = tokio::sync::oneshot::channel();
    let store = store.clone();
    let waits = tokio::spawn(async move {
        let mut settled = Box::pin(store.settled());
        let first = futures::poll!(settled.as_mut());
        let _ = begun.send(());
        match first {
            std::task::Poll::Ready(answer) => answer,
            std::task::Poll::Pending => settled.await,
        }
    });
    begins.await.unwrap();
    waits
}

/// The answer of `waits`, within [`STEP`].
async fn answer(waits: JoinHandle<Result<(), Ended>>) -> Result<(), Ended> {
    tokio::time::timeout(STEP, waits)
        .await
        .expect("the wait ends")
        .unwrap()
}

#[test]
fn events_that_the_object_has_not_taken() {
    with_held(|object, store| async move {
        pushed(&object, &store, "note-1", 1).await;
        let waits = waiting(&store).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(!waits.is_finished(), "the object holds the push");
        object.let_pushes_go(TOKEN);
        assert_eq!(answer(waits).await, Ok(()));
        assert_eq!(object.log(), [(1, 0, "note-1".to_string())]);
        assert!(store.states().unwrap().borrow().pending.is_empty());
    });
}

#[test]
fn an_event_that_gets_a_later_number() {
    with_held(|object, store| async move {
        pushed(&object, &store, "note-1", 1).await;
        let waits = waiting(&store).await;
        object.write("v1.NoteWritten", json!({"id": "note-0", "text": "Bread."}));
        within(
            STEP,
            || ids(&store).len() == 2,
            "the other host's note in the tables",
        )
        .await;
        assert!(!waits.is_finished(), "the object holds the push");
        object.let_pushes_go(TOKEN);
        assert_eq!(answer(waits).await, Ok(()));
        assert_eq!(
            object.log(),
            [(1, 0, "note-0".to_string()), (2, 1, "note-1".to_string())]
        );
    });
}

#[test]
fn an_event_that_comes_during_the_wait() {
    with_held(|object, store| async move {
        pushed(&object, &store, "note-1", 1).await;
        let waits = waiting(&store).await;
        store
            .commit(vec![note("note-2", "Bread.").into()])
            .await
            .unwrap();
        // The object takes the push that it holds, and holds the next.
        object.let_pushes_go(TOKEN);
        object.hold_pushes_of(TOKEN);
        assert_eq!(answer(waits).await, Ok(()));
        assert_eq!(object.log(), [(1, 0, "note-1".to_string())]);
        let waiting = store.states().unwrap().borrow().pending.len();
        assert_eq!(waiting, 1, "the second note still waits");
    });
}

#[test]
fn a_store_with_no_backend_settles_at_once() {
    kit::run(Setup::default(), |kit| async move {
        let store = kit.store(schema(), spoken()).await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let began = tokio::time::Instant::now();
        assert_eq!(store.settled().await, Ok(()));
        assert_eq!(began.elapsed(), Duration::ZERO);
    });
}

#[test]
fn a_store_that_shuts_during_the_wait() {
    with_held(|object, store| async move {
        pushed(&object, &store, "note-1", 1).await;
        let waits = waiting(&store).await;
        store.shut().await.unwrap();
        let ended = answer(waits).await.expect_err("the store is shut");
        assert_eq!(ended, Ended::Shut);
        assert!(ended.to_string().contains("its store is shut"), "{ended}");
        assert_eq!(store.settled().await, Err(Ended::Shut));
    });
}
