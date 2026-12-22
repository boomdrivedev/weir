//! A caller's commit is numbered for the leader's head and pushed to the
//! leader, which takes it whole at that head or not at all, whatever the
//! cloud or another commit brings in between (store-serving). The tests of
//! the ask that carries it are in `serve/commit.rs`.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use livestore_schema::SchemaBuilder;
use proptest::prelude::*;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::ahead::{client, ids, within};
use super::commit::{failing_on_the_leader, hold_database, notes_of};
use super::{build, folders, note, runtime, schema, spoken};
use crate::kit::Cloud;
use crate::store::{open, AfterTry, CommitAtError, OpenStore, Opening};

/// The name of the tests' one event.
const WRITTEN: &str = "v1.NoteWritten";

/// The token of the tests' client, which names it to the object.
const TOKEN: &str = "token-caller";

/// How long a test waits for a step of its order.
const STEP: Duration = Duration::from_secs(10);

/// Opens `notes_local` with the folders of `root` and `schema`.
async fn notes_with(root: &Path, schema: SchemaBuilder, tasks: &TaskTracker) -> OpenStore {
    open(
        Opening::new(&folders(root), "notes", "local", schema, spoken(), build()),
        tasks,
        CancellationToken::new(),
    )
    .await
    .expect("the store opens")
}

/// Opens `notes_local`, whose table of notes refuses a second note of one
/// id, with the folders of `root`.
async fn notes(root: &Path, tasks: &TaskTracker) -> OpenStore {
    notes_with(root, schema(), tasks).await
}

/// The caller's event that writes the note `id`.
fn a_note(id: &str) -> (String, Value) {
    (WRITTEN.to_string(), json!({"id": id, "text": "Milk."}))
}

/// The number and the note's id of each event of the store's log.
fn log(store: &OpenStore) -> Vec<(i64, String)> {
    store
        .events(&[WRITTEN])
        .expect("the log reads")
        .into_iter()
        .map(|event| {
            let id = event.args["id"].as_str().expect("an id").to_string();
            (event.number, id)
        })
        .collect()
}

/// The number of the leader's last event.
fn head(store: &OpenStore) -> i64 {
    let leader = store.leader().expect("the store is open");
    let head = leader.sync_state().borrow().local_head.global;
    head
}

/// Opens a synced store whose object and whose leader hold `count` events
/// of another host.
async fn synced(root: &Path, count: i64, tasks: &TaskTracker) -> (Arc<Cloud>, OpenStore) {
    let object = Arc::new(Cloud::serve().await);
    for number in 1..=count {
        object.write(WRITTEN, a_note(&format!("cloud-{number}")).1);
    }
    let store = client(root, &object, TOKEN, tasks).await;
    within(STEP, || head(&store) == count, "the object's events").await;
    (object, store)
}

/// A call that has the object write one event the first time it runs, and
/// returns once the leader holds it.
fn the_clouds_event_comes(object: Arc<Cloud>) -> AfterTry {
    let came = Arc::new(AtomicBool::new(false));
    Arc::new(move |leader| {
        let first = !came.swap(true, Ordering::SeqCst);
        let object = object.clone();
        Box::pin(async move {
            if first {
                let number = object.write(WRITTEN, a_note("cloud-late").1);
                let mut states = leader.sync_state();
                states
                    .wait_for(|state| state.local_head.global >= number)
                    .await
                    .expect("the leader runs");
            }
        })
    })
}

#[test]
fn events_and_their_numbers() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await;
        let first = vec![a_note("n1"), a_note("n2"), a_note("n3")];
        assert_eq!(store.commit_at(first, None).await, Ok(vec![1, 2, 3]));
        let two = vec![a_note("n4"), a_note("n5")];
        assert_eq!(store.commit_at(two, None).await, Ok(vec![4, 5]));
        store.shut().await.unwrap();
        let again = notes(root.path(), &tasks).await;
        assert_eq!(
            log(&again)[3..],
            [(4, "n4".to_string()), (5, "n5".to_string())]
        );
        assert_eq!(ids(&again), ["n1", "n2", "n3", "n4", "n5"]);
        again.shut().await.unwrap();
    });
}

#[test]
fn many_events_while_others_are_written() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = Arc::new(notes(root.path(), &tasks).await);
        let others: Vec<_> = (0..10)
            .map(|n| {
                let store = store.clone();
                tokio::spawn(async move {
                    store
                        .commit_at(vec![a_note(&format!("other-{n}"))], None)
                        .await
                })
            })
            .collect();
        let many: Vec<String> = (0..25).map(|n| format!("many-{n}")).collect();
        let numbers = store
            .commit_at(many.iter().map(|id| a_note(id)).collect(), None)
            .await
            .unwrap();
        for other in others {
            other.await.unwrap().unwrap();
        }
        let first = numbers[0];
        assert_eq!(numbers, (first..first + 25).collect::<Vec<i64>>());
        let log = log(&store);
        assert_eq!(log.len(), 35);
        for (number, id) in numbers.into_iter().zip(many) {
            assert!(log.contains(&(number, id.clone())), "{id} at {number}");
        }
        store.shut().await.unwrap();
    });
}

#[test]
fn an_event_that_breaks_a_table() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await;
        store.commit_at(vec![a_note("n1")], None).await.unwrap();
        assert_eq!(
            store
                .commit_at(vec![a_note("n2"), a_note("n1")], None)
                .await,
            Err(CommitAtError::Untaken {
                at: 2,
                event: WRITTEN.to_string()
            })
        );
        // The try of the refused commit left nothing of `n2` behind.
        assert_eq!(store.commit_at(vec![a_note("n2")], None).await, Ok(vec![2]));
        assert_eq!(ids(&store), ["n1", "n2"]);
        store.shut().await.unwrap();
    });
}

#[test]
fn an_event_whose_materializer_panics() {
    use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, Table};
    let root = tempfile::tempdir().unwrap();
    let schema = Schema::builder()
        .table(
            Table::new("notes")
                .column(Column::text("id").primary_key())
                .column(Column::text("text")),
        )
        .materialize::<super::NoteWritten, _>(|note, _| {
            assert!(note.id != "panics", "the materializer panics");
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"insert into "notes" ("id", "text") values ('n', 'Milk.')"#,
                vec![],
            ))
        });
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes_with(root.path(), schema, &tasks).await;
        assert!(matches!(
            store.commit_at(vec![a_note("panics")], None).await,
            Err(CommitAtError::Untaken { at: 1, .. })
        ));
        assert_eq!(store.commit_at(vec![a_note("n1")], None).await, Ok(vec![1]));
        store.shut().await.unwrap();
    });
}

#[test]
fn the_store_has_not_moved() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await;
        let first = vec![a_note("n1"), a_note("n2"), a_note("n3")];
        store.commit_at(first, None).await.unwrap();
        assert_eq!(
            store.commit_at(vec![a_note("n4")], Some(3)).await,
            Ok(vec![4])
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn another_caller_came_first() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await;
        let first = vec![a_note("n1"), a_note("n2"), a_note("n3")];
        store.commit_at(first, None).await.unwrap();
        let (one, other) = tokio::join!(
            store.commit_at(vec![a_note("one")], Some(3)),
            store.commit_at(vec![a_note("other")], Some(3)),
        );
        let moved = Err(CommitAtError::Moved { last: 4 });
        assert!(
            (one == Ok(vec![4]) && other == moved) || (other == Ok(vec![4]) && one == moved),
            "{one:?}, {other:?}"
        );
        assert_eq!(log(&store).len(), 4);
        store.shut().await.unwrap();
    });
}

#[test]
fn an_empty_store() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await;
        assert_eq!(
            store.commit_at(vec![a_note("n1")], Some(0)).await,
            Ok(vec![1])
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn the_clouds_event_comes_as_a_commit_at_the_last_event_is_made() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (object, mut store) = synced(root.path(), 3, &tasks).await;
        store.after_try = Some(the_clouds_event_comes(object.clone()));
        assert_eq!(
            store.commit_at(vec![a_note("caller")], Some(3)).await,
            Err(CommitAtError::Moved { last: 4 })
        );
        // A later commit follows the cloud's event, and the refused one is
        // in neither log.
        assert_eq!(
            store.commit_at(vec![a_note("next")], Some(4)).await,
            Ok(vec![5])
        );
        within(STEP, || object.log().len() == 5, "the next event").await;
        let held: Vec<String> = log(&store).into_iter().map(|(_, id)| id).collect();
        assert_eq!(
            held,
            ["cloud-1", "cloud-2", "cloud-3", "cloud-late", "next"]
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn the_clouds_event_comes_as_a_commit_with_no_last_is_made() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (object, mut store) = synced(root.path(), 3, &tasks).await;
        store.after_try = Some(the_clouds_event_comes(object.clone()));
        assert_eq!(
            store.commit_at(vec![a_note("caller")], None).await,
            Ok(vec![5])
        );
        assert_eq!(
            log(&store)[3..],
            [(4, "cloud-late".to_string()), (5, "caller".to_string())]
        );
        store.shut().await.unwrap();
    });
}

/// Events that LiveStore numbered again are of a later generation, and the
/// leader's tables keep that generation once the object takes them. A
/// commit follows them in both.
#[test]
fn a_commit_after_events_were_numbered_again() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (object, store) = synced(root.path(), 0, &tasks).await;
        object.hold_pushes_of(TOKEN);
        assert_eq!(
            store.commit_at(vec![a_note("n1")], Some(0)).await,
            Ok(vec![1])
        );
        object.write(WRITTEN, a_note("cloud-1").1);
        within(STEP, || head(&store) == 2, "the event numbered again").await;
        assert_eq!(
            store.commit_at(vec![a_note("n2")], Some(2)).await,
            Ok(vec![3])
        );
        object.let_pushes_go(TOKEN);
        within(
            STEP,
            || super::health::cloud(&store).waiting == 0 && object.log().len() == 3,
            "the object's take of both",
        )
        .await;
        assert_eq!(
            store.commit_at(vec![a_note("n3")], Some(3)).await,
            Ok(vec![4])
        );
        assert_eq!(ids(&store), ["cloud-1", "n1", "n2", "n3"]);
        store.shut().await.unwrap();
    });
}

#[test]
fn the_tool_commits_right_after_a_caller() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await;
        let (caller, tool) = tokio::join!(
            store.commit_at(vec![a_note("caller")], None),
            store.commit(vec![note("tool", "Bread.").into()]),
        );
        assert_eq!(caller, Ok(vec![1]));
        tool.unwrap();
        store.shut().await.unwrap();
        let again = notes(root.path(), &tasks).await;
        assert_eq!(
            log(&again),
            [(1, "caller".to_string()), (2, "tool".to_string())]
        );
        again.shut().await.unwrap();
    });
}

/// The tool's own commit, too, returns only once the leader holds its
/// event, though the cloud's event took the number that it was first given.
#[test]
fn the_tool_commits_as_the_clouds_event_comes() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (object, store) = synced(root.path(), 1, &tasks).await;
        for n in 0..20 {
            object.write(WRITTEN, a_note(&format!("cloud-late-{n}")).1);
            let id = format!("tool-{n}");
            store
                .commit(vec![note(&id, "Bread.").into()])
                .await
                .unwrap();
            assert!(
                log(&store).iter().any(|(_, held)| *held == id),
                "the leader holds {id}"
            );
        }
        store.shut().await.unwrap();
    });
}

#[test]
fn the_tool_reads_a_callers_event() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await;
        for n in 0..20 {
            let id = format!("n{n}");
            store.commit_at(vec![a_note(&id)], None).await.unwrap();
            let held = notes_of(&store.store().unwrap());
            assert_eq!(held.last().map(|(id, _)| id.clone()), Some(id));
        }
        store.shut().await.unwrap();
    });
}

/// What holds the leader's database, until it is taken out and dropped.
pub(crate) type Held = Arc<Mutex<Option<mpsc::Sender<()>>>>;

/// A call that holds the leader's database from the first time it runs, on
/// a thread of its own, and where to let it go.
pub(crate) fn the_database_is_held() -> (AfterTry, Held) {
    let held = Held::default();
    let kept = held.clone();
    let call: AfterTry = Arc::new(move |leader| {
        let mut kept = kept.lock().unwrap();
        if kept.is_none() {
            *kept = Some(hold_database(leader));
        }
        Box::pin(std::future::ready(()))
    });
    (call, held)
}

#[test]
fn a_commit_in_time_a_leader_that_does_not_write() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let mut store = notes(root.path(), &tasks).await;
        let (call, held) = the_database_is_held();
        store.after_try = Some(call);
        store.answered_within = Duration::from_secs(2);
        let (first, second) = tokio::join!(
            store.commit_at(vec![a_note("first")], None),
            store.commit_at(vec![a_note("second")], None),
        );
        assert_eq!(first, Err(CommitAtError::Unheld));
        assert_eq!(second, Err(CommitAtError::Busy));
        drop(held.lock().unwrap().take());
        within(STEP, || head(&store) == 1, "the first caller's event").await;
        // One commit more is written right after the first's, so none of
        // the second's waits.
        store.after_try = None;
        assert_eq!(
            store.commit_at(vec![a_note("third")], None).await,
            Ok(vec![2])
        );
        assert_eq!(ids(&store), ["first", "third"]);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_commit_in_time_a_stopped_leader() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        // The try of the first commit is the materializer's first call,
        // and the leader's own the second, which fails and stops it.
        let store = notes_with(root.path(), failing_on_the_leader(), &tasks).await;
        for id in ["first", "second"] {
            assert_eq!(
                store.commit_at(vec![a_note(id)], None).await,
                Err(CommitAtError::Stopped),
                "{id}"
            );
        }
        store.shut().await.unwrap();
    });
}

#[test]
fn a_commit_to_a_shut_store() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await;
        store.shut().await.unwrap();
        assert_eq!(
            store.commit_at(vec![a_note("n1")], None).await,
            Err(CommitAtError::Shut)
        );
    });
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Any callers that commit at once, each any number of events in one
    /// commit after another, have every event in the log once, each
    /// caller's in its order, at numbers that follow one another
    /// (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn any_commits_at_once(
        callers in proptest::collection::vec(
            proptest::collection::vec(1usize..13, 1..4),
            1..6,
        )
    ) {
        let root = tempfile::tempdir().unwrap();
        let (log, answers) = runtime().block_on(async {
            let tasks = TaskTracker::new();
            let store = Arc::new(notes(root.path(), &tasks).await);
            let committing: Vec<_> = callers
                .iter()
                .cloned()
                .enumerate()
                .map(|(caller, commits)| {
                    let store = store.clone();
                    tokio::spawn(async move {
                        let mut answered = Vec::new();
                        for (commit, count) in commits.into_iter().enumerate() {
                            let ids: Vec<String> = (0..count)
                                .map(|n| format!("{caller}-{commit}-{n}"))
                                .collect();
                            let events = ids.iter().map(|id| a_note(id)).collect();
                            let numbers = store.commit_at(events, None).await.unwrap();
                            answered.extend(numbers.into_iter().zip(ids));
                        }
                        answered
                    })
                })
                .collect();
            let mut answers = Vec::new();
            for caller in committing {
                answers.push(caller.await.unwrap());
            }
            let log = log(&store);
            store.shut().await.unwrap();
            (log, answers)
        });
        let count: usize = callers.iter().flatten().sum();
        let numbers: Vec<i64> = log.iter().map(|(number, _)| *number).collect();
        prop_assert_eq!(numbers, (1..=i64::try_from(count).unwrap()).collect::<Vec<_>>());
        for answered in &answers {
            prop_assert!(answered.is_sorted_by_key(|(number, _)| *number));
        }
        let mut every: Vec<(i64, String)> = answers.into_iter().flatten().collect();
        every.sort();
        prop_assert_eq!(every, log);
    }
}
