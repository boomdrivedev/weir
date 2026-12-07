//! A commit returns once the leader holds its events on disk, and a store
//! shuts once and then lets its lock go (tool-stores).

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use livestore::Store;
use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, SqlValue, Table};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{note, runtime, schema, spoken, NoteWritten};
use crate::store::{open, CommitError, OpenStore, Opening};

/// Opens `notes_local` in `state` with `schema`, stopped by `stop`.
async fn notes_with(
    state: &Path,
    schema: Arc<Schema>,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> OpenStore {
    open(
        Opening::new(state, "notes", "local", schema, spoken()),
        tasks,
        stop,
    )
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
        first.shut().await.unwrap();
        let again = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        assert_eq!(
            notes_of(&again.store().unwrap()),
            vec![pair("note-1", "Milk."), pair("note-2", "Bread.")]
        );
        again.shut().await.unwrap();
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
        store.shut().await.unwrap();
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
        again.shut().await.unwrap();
    });
}

#[test]
fn a_store_shut_then_its_stop_token_cancelled() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let first = notes_with(state.path(), schema(), &tasks, stop.clone()).await;
        first.shut().await.unwrap();
        let again = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        stop.cancel();
        first.shut().await.unwrap();
        tokio::task::yield_now().await;
        again
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        let held = open(
            Opening::new(state.path(), "notes", "local", schema(), spoken()),
            &tasks,
            CancellationToken::new(),
        )
        .await
        .expect_err("the second store still holds its lock");
        assert!(matches!(held, crate::store::OpenError::Held(_)), "{held:?}");
        again.shut().await.unwrap();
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
        first.shut().await.unwrap();
        let again = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        assert_eq!(
            notes_of(&again.store().unwrap()),
            vec![pair("note-1", "Milk.")]
        );
        again.shut().await.unwrap();
        drop(first);
    });
}
