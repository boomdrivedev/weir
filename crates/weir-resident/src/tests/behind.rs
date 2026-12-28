//! Each wait for a store's session ends as the session follows its leader,
//! and needs no move of the clock (resident-test-kit). The kit's clock is
//! paused, and it stands still while a core call runs, so a wait that slept
//! between two looks at the session would never return to the call.
//!
//! Each test holds the session behind its leader until the wait has seen
//! that the leader holds the events and the session does not.

use std::future::Future;
use std::pin::pin;
use std::time::Duration;

use futures::poll;
use serde_json::json;
use tokio::sync::watch;

use super::ahead::ids;
use super::{build, note, schema, spoken};
use crate::health::{CaughtUp, Heads};
use crate::kit::{self, Cloud, Kit, Setup};
use crate::store::{open, Folders, OpenStore, Opening};

/// The name of the tests' one event.
const WRITTEN: &str = "v1.NoteWritten";

/// How long a test runs on the system's clock before it fails, since a wait
/// that needs the clock would never end.
const LIMIT: Duration = Duration::from_secs(60);

/// The bound of a wait for the copy, on the clock that stands still.
const WITHIN: Duration = Duration::from_secs(10);

/// Runs `test` in a kit whose limit is [`LIMIT`].
fn run<F: Future<Output = ()>>(test: impl FnOnce(Kit) -> F) {
    let setup = Setup {
        limit: LIMIT,
        ..Setup::default()
    };
    kit::run(setup, test);
}

/// The kit's folders.
fn folders(kit: &Kit) -> Folders {
    Folders {
        data: kit.data().to_path_buf(),
        state: kit.state().to_path_buf(),
    }
}

/// Opens `opening` on the kit's tasks, with its session held behind its
/// leader until the sender gives false.
async fn held(kit: &Kit, mut opening: Opening) -> (OpenStore, watch::Sender<bool>) {
    let (hold, behind) = watch::channel(true);
    opening.behind = Some(behind);
    let tasks = kit.tasks();
    let store = open(opening, tasks.tracker(), tasks.token().child_token())
        .await
        .expect("the store opens");
    (store, hold)
}

/// Opens a store with no backend as [`held`] does.
async fn notes(kit: &Kit) -> (OpenStore, watch::Sender<bool>) {
    let opening = Opening::new(&folders(kit), "notes", "local", schema(), spoken(), build());
    held(kit, opening).await
}

/// Runs `call` inside a core call of the kit's, to its end.
async fn in_a_core_call<F, T>(kit: &Kit, call: impl FnOnce() -> F + Send + 'static) -> T
where
    F: Future<Output = T>,
    T: Send + 'static,
{
    let runtime = tokio::runtime::Handle::current();
    kit.tasks().core(move |_| runtime.block_on(call())).await
}

/// The answer of `wait` on `store`, whose session `hold` holds: it goes on
/// until the leader holds one event, looks at the session once more, and
/// only then does the session follow.
async fn once_behind<T>(
    store: &OpenStore,
    hold: watch::Sender<bool>,
    wait: impl Future<Output = T>,
) -> T {
    let mut wait = pin!(wait);
    let mut states = store.states().expect("the store is open");
    tokio::select! {
        biased;
        _ = &mut wait => panic!("the wait ended before the leader held the event"),
        held = states.wait_for(|state| state.local_head.global == 1) => {
            held.expect("the leader runs");
        }
    }
    assert!(
        poll!(wait.as_mut()).is_pending(),
        "the wait ended before the session followed"
    );
    hold.send_replace(false);
    wait.await
}

/// The caller's event that writes the note `note-1`.
fn asked() -> Vec<(String, serde_json::Value)> {
    vec![(
        WRITTEN.to_string(),
        json!({"id": "note-1", "text": "Milk."}),
    )]
}

#[test]
fn a_commit() {
    run(|kit| async move {
        let (store, hold) = notes(&kit).await;
        in_a_core_call(&kit, move || async move {
            let commit = store.commit(vec![note("note-1", "Milk.").into()]);
            once_behind(&store, hold, commit).await.unwrap();
            assert!(!store.session_waits().unwrap());
            assert_eq!(ids(&store), ["note-1"]);
        })
        .await;
    });
}

#[test]
fn a_callers_commit() {
    run(|kit| async move {
        let (store, hold) = notes(&kit).await;
        in_a_core_call(&kit, move || async move {
            let commit = store.commit_at(asked(), None);
            assert_eq!(once_behind(&store, hold, commit).await, Ok(vec![1]));
            assert_eq!(ids(&store), ["note-1"]);
        })
        .await;
    });
}

#[test]
fn a_wait_until_the_events_are_settled() {
    run(|kit| async move {
        let (store, hold) = notes(&kit).await;
        in_a_core_call(&kit, move || async move {
            let settled = async {
                // The leader holds the event, and its commit waits no more.
                let mut states = store.states().unwrap();
                tokio::select! {
                    answer = store.commit_at(asked(), None) => panic!("{answer:?}"),
                    held = states.wait_for(|state| state.local_head.global == 1) => {
                        held.expect("the leader runs");
                    }
                }
                store.settled().await
            };
            assert_eq!(once_behind(&store, hold, settled).await, Ok(()));
            assert_eq!(ids(&store), ["note-1"]);
        })
        .await;
    });
}

#[test]
fn a_wait_for_the_copy_to_catch_up() {
    run(|kit| async move {
        let cloud = Cloud::serve().await;
        cloud.write(WRITTEN, json!({"id": "note-1", "text": "Milk."}));
        let mut opening = Opening::ledger(&folders(&kit), "acct-1", schema(), spoken(), build());
        opening.attached = Some(cloud.attached(kit.state(), "acct-1"));
        let (store, hold) = held(&kit, opening).await;
        in_a_core_call(&kit, move || async move {
            let caught = once_behind(&store, hold, store.caught_up(WITHIN)).await;
            let heads = Heads {
                object: Some(1),
                copy: 1,
            };
            assert_eq!(caught, Ok(CaughtUp::At(heads)));
            assert_eq!(ids(&store), ["note-1"]);
        })
        .await;
    });
}
