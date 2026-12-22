//! A store whose object gives an event with a property that the tool's
//! schema lacks: the store takes the event, writes its tables from the rest
//! and keeps the event in its log as it came
//! (a-reader-ignores-properties-its-pinned-set-lacks). A new build of the
//! tool, whose schema holds the property, builds the tables again from that
//! log (a-copy-names-its-build-by-the-default-of-an-empty-build-table), so
//! they hold it (tool-stores).

use std::path::Path;
use std::time::Duration;

use livestore_schema::{
    Column, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{build, folders, runtime, test_store, test_store_spoken};
use crate::health::CaughtUp;
use crate::kit::cloud::TOKEN;
use crate::kit::Cloud;
use crate::store::{open, Build, OpenStore, Opening};

/// How long a test waits for the copy to hold the fake cloud's events.
const STEP: Duration = Duration::from_secs(10);

/// The test store's `v1.NoteWritten` as a newer set holds it, with a
/// property `mood` that no event requires.
#[derive(livestore_schema::Event, Serialize, Deserialize, Clone, Debug)]
#[event(name = "v1.NoteWritten")]
struct NoteWritten {
    id: String,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mood: Option<String>,
}

/// The schema of the newer set, not yet built: a table `notes` that keeps
/// each note's `mood`.
fn with_mood() -> SchemaBuilder {
    Schema::builder()
        .table(
            Table::new("notes")
                .column(Column::text("id").primary_key())
                .column(Column::text("text"))
                .column(Column::text("mood").nullable()),
        )
        .materialize::<NoteWritten, _>(|note, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"insert into "notes" ("id", "text", "mood") values (?, ?, ?)"#,
                vec![
                    SqlValue::Text(note.id),
                    SqlValue::Text(note.text),
                    note.mood.map_or(SqlValue::Null, SqlValue::Text),
                ],
            ))
        })
}

/// The first note's arguments, with a property that the test store's
/// schema lacks.
fn moody() -> Value {
    json!({"id": "note-0a1b2c3d", "text": "Milk.", "mood": "calm"})
}

/// The second note's arguments, which hold no such property.
fn plain() -> Value {
    json!({"id": "note-1a1b2c3d", "text": "Eggs."})
}

/// A fake cloud whose log holds [`moody`] and then [`plain`].
async fn object() -> Cloud {
    let object = Cloud::serve().await;
    object.write("v1.NoteWritten", moody());
    object.write("v1.NoteWritten", plain());
    object
}

/// Opens the copy `ledger_acct-1` with the folders of `root`, synced with
/// `object`, with `schema` and `build`.
async fn copy(
    root: &Path,
    object: &Cloud,
    schema: SchemaBuilder,
    build: Build,
    tasks: &TaskTracker,
) -> OpenStore {
    let mut opening = Opening::ledger(&folders(root), "acct-1", schema, test_store_spoken(), build);
    opening.attached = Some(object.attached(root, "acct-1"));
    open(opening, tasks, CancellationToken::new())
        .await
        .expect("the copy opens")
}

/// Waits for `copy` to hold each event of its object.
async fn caught_up(copy: &OpenStore) {
    let caught_up = copy.caught_up(STEP).await;
    assert!(matches!(caught_up, Ok(CaughtUp::At(_))), "{caught_up:?}");
}

/// The rows that `query` reads of `copy`'s tables.
fn rows(copy: &OpenStore, query: &str) -> Value {
    let live = copy.store().expect("the copy is open");
    serde_json::to_value(live.query_raw(query, &[]).expect("the tables read")).unwrap()
}

/// The arguments of each note of `copy`'s log.
fn logged(copy: &OpenStore) -> Vec<Value> {
    copy.events(&["v1.NoteWritten"])
        .expect("the log reads")
        .into_iter()
        .map(|event| event.args)
        .collect()
}

#[test]
fn a_property_that_the_tools_schema_lacks() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let object = object().await;
        let tasks = TaskTracker::new();
        let copy = copy(root.path(), &object, test_store(), build(), &tasks).await;
        caught_up(&copy).await;
        assert_eq!(
            rows(&copy, r#"select "id", "text" from "notes" order by "id""#),
            json!([
                {"id": "note-0a1b2c3d", "text": "Milk."},
                {"id": "note-1a1b2c3d", "text": "Eggs."},
            ])
        );
        assert_eq!(logged(&copy), [moody(), plain()]);
        copy.shut().await.unwrap();
    });
}

#[test]
fn a_set_that_gains_a_property() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let object = object().await;
        let tasks = TaskTracker::new();
        let older = copy(root.path(), &object, test_store(), build(), &tasks).await;
        caught_up(&older).await;
        older.shut().await.unwrap();
        // The object answers no pull of the second opening, so what the
        // tables hold comes from the copy's own log.
        object.hold_pulls_of(TOKEN);
        let newer = copy(
            root.path(),
            &object,
            with_mood(),
            Build::new("a2", "b1"),
            &tasks,
        )
        .await;
        assert_eq!(
            rows(
                &newer,
                r#"select "id", "text", "mood" from "notes" order by "id""#
            ),
            json!([
                {"id": "note-0a1b2c3d", "text": "Milk.", "mood": "calm"},
                {"id": "note-1a1b2c3d", "text": "Eggs.", "mood": null},
            ])
        );
        newer.shut().await.unwrap();
    });
}
