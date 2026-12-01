//! A commit returns once the leader holds its events on disk, and a store
//! shuts once and then lets its lock go (tool-stores).

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use livestore::Store;
use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, SqlValue, Table};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{note, runtime, schema, NoteWritten};
use crate::store::{open, CommitError, OpenStore, Opening};

/// Opens `notes_local` in `state` with `schema`, stopped by `stop`.
async fn notes_with(
    state: &Path,
    schema: Arc<Schema>,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> OpenStore {
    open(Opening::new(state, "notes", "local", schema), tasks, stop)
        .await
        .expect("the store opens")
}

/// The notes that the store's table holds, `(id, text)`, in the order its
/// events wrote them.
pub(crate) fn notes_of(store: &Store) -> Vec<(String, String)> {
    store
        .query_raw(r#"select "id", "text" from "notes" order by rowid"#, &[])
        .expect("the notes read")
        .into_iter()
        .map(|row| {
            let text = |name: &str| row[name].as_str().expect("a text").to_string();
            (text("id"), text("text"))
        })
        .collect()
}

/// The note `(id, text)`.
fn pair(id: &str, text: &str) -> (String, String) {
    (id.to_string(), text.to_string())
}

#[test]
fn events_held_across_an_end() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        first
            .commit(vec![
                note("note-1", "Milk.").into(),
                note("note-2", "Bread.").into(),
            ])
            .await
            .unwrap();
        first.shut().await;
        let again = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        assert_eq!(
            notes_of(&again.store().unwrap()),
            vec![pair("note-1", "Milk."), pair("note-2", "Bread.")]
        );
        again.shut().await;
    });
}

/// The tests' schema, with a materializer that fails from its second
/// call on: the session's materializes a commit first, and then the
/// leader's fails, which stops the leader with its cause.
fn failing_on_the_leader() -> Arc<Schema> {
    let calls = Arc::new(AtomicUsize::new(0));
    Schema::builder()
        .table(
            Table::new("notes")
                .column(Column::text("id").primary_key())
                .column(Column::text("text")),
        )
        .materialize::<NoteWritten, _>(move |note, _| {
            if calls.fetch_add(1, Ordering::SeqCst) > 0 {
                return Err(MaterializeError::Other(
                    "the leader's materializer fails".to_string(),
                ));
            }
            Ok(SqlStatement::new(
                r#"insert into "notes" ("id", "text") values (?, ?)"#,
                vec![SqlValue::Text(note.id), SqlValue::Text(note.text)],
            ))
        })
        .build()
}

#[test]
fn a_commit_to_a_stopped_leader() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes_with(
            state.path(),
            failing_on_the_leader(),
            &tasks,
            CancellationToken::new(),
        )
        .await;
        let stopping = store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .expect_err("the leader stops");
        for refusal in [
            stopping,
            store
                .commit(vec![note("note-2", "Bread.").into()])
                .await
                .expect_err("the leader has stopped"),
        ] {
            assert!(
                matches!(&refusal, CommitError::Stopped { store, cause }
                    if store == "notes_local" && cause.contains("the leader's materializer fails")),
                "{refusal:?}"
            );
            let words = refusal.to_string();
            assert!(words.contains("notes_local"), "{words}");
            assert!(words.contains("the leader's materializer fails"), "{words}");
        }
        store.shut().await;
    });
}

#[test]
fn a_stop_token_cancelled() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let first = notes_with(state.path(), schema(), &tasks, stop.clone()).await;
        stop.cancel();
        tasks.close();
        tasks.wait().await;
        assert!(first.store().is_none(), "the store did not shut");
        let refusal = first
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .expect_err("a shut store takes no commit");
        assert!(
            matches!(&refusal, CommitError::Refused { .. }),
            "{refusal:?}"
        );
        let tasks = TaskTracker::new();
        let again = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        again
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        again.shut().await;
    });
}

#[test]
fn a_store_shut_then_its_stop_token_cancelled() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let first = notes_with(state.path(), schema(), &tasks, stop.clone()).await;
        first.shut().await;
        let again = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        stop.cancel();
        first.shut().await;
        tokio::task::yield_now().await;
        again
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let held = open(
            Opening::new(state.path(), "notes", "local", schema()),
            &tasks,
            CancellationToken::new(),
        )
        .await
        .expect_err("the second store still holds its lock");
        assert!(matches!(held, crate::store::OpenError::Held(_)), "{held:?}");
        again.shut().await;
    });
}

#[test]
fn a_store_opened_again_after_its_end() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        first
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        first.shut().await;
        let again = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        assert_eq!(
            notes_of(&again.store().unwrap()),
            vec![pair("note-1", "Milk.")]
        );
        again.shut().await;
        drop(first);
    });
}

/// Commits `notes` to `notes_local` in `state` through LiveStore's
/// in-process adapter alone, under the session `example-host` and the
/// client `atlas`, as a tool opened its store before weir did, and shuts
/// it, its databases let go.
async fn opened_on_its_own(state: &Path, notes: Vec<NoteWritten>) {
    use livestore::adapter::InMemoryAdapter;
    use livestore::{create_store, StoreOptions};
    use livestore_sync::{Leader, Storage};
    use std::sync::Mutex;

    let folder = state.join("stores").join("notes_local");
    std::fs::create_dir_all(&folder).unwrap();
    let booted: Arc<Mutex<Option<Leader>>> = Arc::default();
    let keep = booted.clone();
    let adapter = InMemoryAdapter {
        client_id: "atlas".into(),
        session_id: "example-host".into(),
        leader_builder: Some(Arc::new(move |builder| {
            builder.storage(Storage::Folder(folder.clone()))
        })),
        on_leader: Some(Arc::new(move |leader| {
            *keep.lock().unwrap() = Some(leader.clone());
        })),
        ..InMemoryAdapter::default()
    }
    .build();
    let store = create_store(StoreOptions::new(schema(), adapter, "notes_local"))
        .await
        .unwrap();
    store.commit(notes).unwrap();
    store.shutdown(None).await;
    let leader = booted.lock().unwrap().take().unwrap();
    leader.shutdown().await;
    let databases = Arc::downgrade(leader.db());
    drop((store, leader));
    while databases.strong_count() > 0 {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}

#[test]
fn a_store_that_a_tool_opened_on_its_own() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        opened_on_its_own(
            state.path(),
            vec![note("note-1", "Milk."), note("note-2", "Bread.")],
        )
        .await;
        let folder = state.path().join("stores").join("notes_local");
        assert!(!folder.join("client-id").exists());
        let tasks = TaskTracker::new();
        let mut opening = Opening::new(state.path(), "notes", "local", schema());
        opening.first_client_id = Some("atlas".to_string());
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .unwrap();
        assert_eq!(store.client_id(), "atlas");
        assert_eq!(
            notes_of(&store.store().unwrap()),
            vec![pair("note-1", "Milk."), pair("note-2", "Bread.")]
        );
        store
            .commit(vec![note("note-3", "Eggs.").into()])
            .await
            .unwrap();
        assert_eq!(
            notes_of(&store.store().unwrap()),
            vec![
                pair("note-1", "Milk."),
                pair("note-2", "Bread."),
                pair("note-3", "Eggs.")
            ]
        );
        store.shut().await;
        let tasks = TaskTracker::new();
        let again = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        assert_eq!(notes_of(&again.store().unwrap()).len(), 3);
        again.shut().await;
    });
}
