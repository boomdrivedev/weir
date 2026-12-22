//! An open store's head: the size and the root of the tree over its
//! history, a store with no backend's every event and a synced store's
//! events that its object took, and a shut store's refusal
//! (restored-histories, "An open store gives its head",
//! each-store-writes-its-signed-head-into-the-ledger).

use serde_json::json;
use tokio_util::task::TaskTracker;
use weir_tree::{chain_of, Document, Event};

use super::{local, note_id, write, Synced, COPY};
use crate::ledger_head::HeadAt;
use crate::store::{OpenStore, ReadError, SESSION};
use crate::tests::{note, runtime};

/// The root that the tree's crate gives over `events`, at their number.
fn root_over(events: Vec<Event>) -> HeadAt {
    let size = events.len() as u64;
    let document = Document {
        store: String::new(),
        class: String::new(),
        events,
        heads: Vec::new(),
        before: Vec::new(),
        consistency: Vec::new(),
        included: Vec::new(),
    };
    HeadAt {
        size,
        root: chain_of(&document).roots[&size],
    }
}

/// The tree's events of the first `count` notes that `store` wrote, in
/// order, each with the text `Milk.`.
fn written_by(store: &OpenStore, count: usize) -> Vec<Event> {
    (1..=count)
        .map(|number| Event {
            number: number as u64,
            parent: number as u64 - 1,
            name: "v1.NoteWritten".into(),
            args: json!({"id": note_id(number), "text": "Milk."}),
            client: store.client_id().to_string(),
            session: SESSION.to_string(),
        })
        .collect()
}

#[test]
fn the_head_of_a_store_with_no_backend() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = local(root.path(), &tasks, None).await.unwrap();
        write(&store, 1..=3).await;
        let head = store.head().unwrap();
        assert_eq!(head.size, 3);
        assert_eq!(head, root_over(written_by(&store, 3)));
        store.shut().await.unwrap();
    });
}

#[test]
fn the_head_of_a_synced_store() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        synced.object.hold_pushes_of(COPY);
        synced.put(2).await;
        let copy = synced.copy(None).await.unwrap();
        synced.holds(&copy, 2).await;
        copy.commit(vec![note("note-own", "Bread.").into()])
            .await
            .unwrap();
        let head = copy.head().unwrap();
        assert_eq!(head, synced.head(2));
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

#[test]
fn the_head_of_a_store_that_is_shut() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = local(root.path(), &tasks, None).await.unwrap();
        store.shut().await.unwrap();
        let error = store.head().unwrap_err();
        assert!(
            matches!(&error, ReadError::Shut { store } if store == "notes_local"),
            "{error:?}"
        );
        assert!(error.to_string().contains("notes_local"), "{error}");
    });
}
