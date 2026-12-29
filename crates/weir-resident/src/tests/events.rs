//! A tool reads the events of its store's log by name, in the log's
//! order, however long the log is, and a store that is shut refuses the
//! read (tool-stores, "A tool reads the events of its store's log by
//! name").

use std::path::Path;

use serde_json::json;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{archived, build, folders, runtime, test_store, test_store_spoken, written};
use crate::store::{open, Logged, OpenStore, Opening, ReadError};

/// The first note's id, of the form the test store's check takes.
const NOTE_1: &str = "note-00000001";

/// The second note's id.
const NOTE_2: &str = "note-00000002";

/// Opens the test store as `notes_local` with the folders of `root`, with
/// the test store as the cloud speaks it.
async fn notes(root: &Path, tasks: &TaskTracker) -> OpenStore {
    open(
        Opening::new(
            &folders(root),
            "notes",
            "local",
            test_store(),
            test_store_spoken(),
            build(),
        ),
        tasks,
        CancellationToken::new(),
    )
    .await
    .expect("the store opens")
}

/// The ids of the notes that `read` names, in its order.
fn ids(read: &[Logged]) -> Vec<String> {
    read.iter()
        .map(|logged| logged.args["id"].as_str().expect("an id").to_string())
        .collect()
}

#[test]
fn events_read_by_name() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), &tasks).await;
        store
            .commit(vec![
                written(NOTE_1, "Milk."),
                archived(NOTE_1),
                written(NOTE_2, "Bread."),
            ])
            .await
            .unwrap();
        let read = store.events(&["v1.NoteWritten"]).unwrap();
        assert_eq!(read.len(), 2, "{read:?}");
        assert!(read.iter().all(|logged| logged.name == "v1.NoteWritten"));
        assert_eq!(read[0].args, json!({"id": NOTE_1, "text": "Milk."}));
        assert_eq!(read[1].args, json!({"id": NOTE_2, "text": "Bread."}));
        assert!(read[0].number < read[1].number, "{read:?}");
        store.shut().await.unwrap();
    });
}

/// tool-stores, "A tool reads its store's whole history".
#[test]
fn the_history_of_a_store_with_no_backend() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), &tasks).await;
        store
            .commit(vec![written(NOTE_1, "Milk."), written(NOTE_2, "Bread.")])
            .await
            .unwrap();
        let read = store.history().unwrap();
        let placed: Vec<(u64, u64, &str)> = read
            .iter()
            .map(|event| {
                let id = event.args["id"].as_str().expect("an id");
                (event.number, event.parent, id)
            })
            .collect();
        assert_eq!(placed, [(1, 0, NOTE_1), (2, 1, NOTE_2)]);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_long_log() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), &tasks).await;
        let committed: Vec<String> = (0..250).map(|n| format!("note-{n:08}")).collect();
        store
            .commit(committed.iter().map(|id| written(id, "Milk.")).collect())
            .await
            .unwrap();
        let read = store.events(&["v1.NoteWritten"]).unwrap();
        assert_eq!(ids(&read), committed);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_name_that_no_event_holds() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), &tasks).await;
        store.commit(vec![written(NOTE_1, "Milk.")]).await.unwrap();
        assert_eq!(store.events(&["v1.NoteArchived"]).unwrap(), vec![]);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_store_that_is_shut() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), &tasks).await;
        store.shut().await.unwrap();
        let refusal = store
            .events(&["v1.NoteWritten"])
            .expect_err("a shut store refuses the read");
        assert_eq!(
            refusal,
            ReadError::Shut {
                store: "notes_local".to_string()
            }
        );
        let words = refusal.to_string();
        assert!(words.contains("`notes_local`"), "{words}");
    });
}
