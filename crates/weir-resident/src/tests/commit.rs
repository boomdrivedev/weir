//! A commit returns once the leader holds its events on disk, and a store
//! shuts once and then lets its lock go (tool-stores).

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};

use livestore::Store;
use livestore_schema::{
    Column, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use livestore_sync::Leader;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{build, folders, note, runtime, schema, spoken, NoteWritten};
use crate::store::{open, CommitError, OpenStore, Opening, HELD_WITHIN};

/// Opens `notes_local` with the folders of `root` and `schema`, stopped
/// by `stop`.
async fn notes_with(
    root: &Path,
    schema: SchemaBuilder,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> OpenStore {
    open(
        Opening::new(&folders(root), "notes", "local", schema, spoken(), build()),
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

/// The tests' schema, not yet built, with a materializer that fails from
/// its second call on: the session's materializes a commit first, and then
/// the leader's fails, which stops the leader with its cause.
pub(crate) fn failing_on_the_leader() -> SchemaBuilder {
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
            Opening::new(
                &folders(state.path()),
                "notes",
                "local",
                schema(),
                spoken(),
                build(),
            ),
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

#[test]
fn a_commit_whose_turn_does_not_come() {
    let state = tempfile::tempdir().unwrap();
    // The clock is paused, so the wait for the turn takes no real time.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .unwrap();
    runtime.block_on(async {
        let tasks = TaskTracker::new();
        let store = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        let turn = store.turn.clone().lock_owned().await;
        let refusal = store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .expect_err("the turn is another's");
        assert!(
            matches!(&refusal, CommitError::Busy { store, within }
                if store == "notes_local" && *within == HELD_WITHIN),
            "{refusal:?}"
        );
        let words = refusal.to_string();
        assert!(
            words.contains("notes_local") && words.contains("30 seconds"),
            "{words}"
        );
        assert_eq!(notes_of(&store.store().unwrap()), vec![]);
        drop(turn);
        store
            .commit(vec![note("note-2", "Bread.").into()])
            .await
            .unwrap();
        assert_eq!(
            notes_of(&store.store().unwrap()),
            vec![pair("note-2", "Bread.")]
        );
        store.shut().await.unwrap();
    });
}

/// Holds the database of the leader of `store` on a thread of its own, so
/// that the leader writes nothing, until the sender it gives sends or
/// drops.
pub(crate) fn hold_database(leader: Leader) -> mpsc::Sender<()> {
    let (held, holds) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        let _database = leader.db().lock().unwrap();
        held.send(()).unwrap();
        let _ = released.recv();
    });
    holds.recv().expect("the database is held");
    release
}

#[test]
fn a_shut_as_a_commit_is_written() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store =
            Arc::new(notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await);
        let release = hold_database(store.leader().unwrap());
        let writing = tokio::spawn({
            let store = store.clone();
            async move { store.commit(vec![note("note-1", "Milk.").into()]).await }
        });
        while notes_of(&store.store().unwrap()).is_empty() {
            tokio::task::yield_now().await;
        }
        let shut = tokio::spawn({
            let store = store.clone();
            async move { store.shut().await }
        });
        store.ending().cancelled().await;
        let late = store
            .commit(vec![note("note-2", "Bread.").into()])
            .await
            .expect_err("the store's shut has begun");
        assert!(matches!(&late, CommitError::Refused { .. }), "{late:?}");
        drop(release);
        writing.await.unwrap().expect("the commit is written");
        shut.await.unwrap().unwrap();
        let again = notes_with(state.path(), schema(), &tasks, CancellationToken::new()).await;
        assert_eq!(
            notes_of(&again.store().unwrap()),
            vec![pair("note-1", "Milk.")]
        );
        again.shut().await.unwrap();
    });
}

/// A commit to the test store is checked whole against the store as the
/// cloud speaks it before LiveStore takes any of its events
/// (commit-checks, tool-stores).
#[cfg(feature = "kit")]
mod the_test_store {
    use std::path::Path;

    use tokio_util::sync::CancellationToken;
    use tokio_util::task::TaskTracker;
    use weir_instance::{Failure, Refused};

    use super::{notes_of, pair};
    use crate::check::Unfit;
    use crate::store::{open, CommitError, OpenStore, Opening};
    use crate::tests::{build, folders, runtime, test_store, test_store_spoken, written};

    /// Opens the test store as `notes_local` with the folders of `root`,
    /// with the test store as the cloud speaks it.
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

    /// The refusal of `v1.NoteWritten` whose `id` fails its pattern.
    fn id_refused() -> Unfit {
        Unfit::Schema(Refused::Failed {
            name: "v1.NoteWritten".to_string(),
            failures: vec![Failure {
                at: "/id".to_string(),
                keyword: "pattern".to_string(),
            }],
        })
    }

    #[test]
    fn a_commit_refused_whole() {
        let state = tempfile::tempdir().unwrap();
        runtime().block_on(async {
            let tasks = TaskTracker::new();
            let store = notes(state.path(), &tasks).await;
            let refusal = store
                .commit(vec![
                    written("note-0a1b2c3d", "Milk."),
                    written("note-XYZ", "Bread."),
                ])
                .await
                .expect_err("the commit is refused");
            assert!(
                matches!(&refusal, CommitError::Unfit { at: 2, .. }),
                "{refusal:?}"
            );
            assert_eq!(notes_of(&store.store().unwrap()), vec![]);
            store.shut().await.unwrap();
        });
    }

    #[test]
    fn a_commit_that_passes() {
        let state = tempfile::tempdir().unwrap();
        runtime().block_on(async {
            let tasks = TaskTracker::new();
            let store = notes(state.path(), &tasks).await;
            store
                .commit(vec![
                    written("note-0a1b2c3d", "Milk."),
                    written("note-0a1b2c3e", "Bread."),
                ])
                .await
                .unwrap();
            assert_eq!(
                notes_of(&store.store().unwrap()),
                vec![
                    pair("note-0a1b2c3d", "Milk."),
                    pair("note-0a1b2c3e", "Bread.")
                ]
            );
            store.shut().await.unwrap();
        });
    }

    #[test]
    fn the_place_and_the_name_of_the_event() {
        let state = tempfile::tempdir().unwrap();
        runtime().block_on(async {
            let tasks = TaskTracker::new();
            let store = notes(state.path(), &tasks).await;
            let refusal = store
                .commit(vec![
                    written("note-0a1b2c3d", "Milk."),
                    written("note-XYZ", "Bread."),
                    written("note-0a1b2c3e", "Eggs."),
                ])
                .await
                .expect_err("the commit is refused");
            match &refusal {
                CommitError::Unfit {
                    store,
                    at,
                    event,
                    why,
                } => {
                    assert_eq!(
                        (store.as_str(), *at, event.as_str(), why),
                        ("notes_local", 2, "v1.NoteWritten", &id_refused())
                    );
                }
                other => panic!("{other:?}"),
            }
            let words = refusal.to_string();
            for named in [
                "`notes_local`",
                "`2`",
                "`v1.NoteWritten`",
                "/id fails `pattern`",
            ] {
                assert!(words.contains(named), "{named} in {words}");
            }
            store.shut().await.unwrap();
        });
    }

    #[test]
    fn the_test_store_as_the_cloud_speaks_it() {
        let state = tempfile::tempdir().unwrap();
        runtime().block_on(async {
            let tasks = TaskTracker::new();
            let store = notes(state.path(), &tasks).await;
            store
                .commit(vec![written("note-0a1b2c3d", "Milk.")])
                .await
                .unwrap();
            assert_eq!(
                notes_of(&store.store().unwrap()),
                vec![pair("note-0a1b2c3d", "Milk.")]
            );
            store.shut().await.unwrap();
        });
    }
}
