//! A store whose object gives an event with a missing or a mistyped field:
//! the store stays open, writes no row for the event, keeps it in its log
//! and names it (tool-stores, no-event-stops-a-stores-tables).

use std::path::Path;
use std::time::Duration;

use livestore_schema::Event as _;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_instance::{Failure, Refused};

use super::test_store::v1;
use super::{build, folders, runtime, test_store, test_store_spoken};
use crate::health::CaughtUp;
use crate::kit::cloud::TOKEN;
use crate::kit::Cloud;
use crate::store::{open, Build, OpenStore, Opening, ReadError};

/// How long a test waits for the copy to hold the fake cloud's events.
const STEP: Duration = Duration::from_secs(10);

/// Opens the copy `ledger_acct-1` with the folders of `root`, synced with
/// `object`, with the test store's schema and `build`.
async fn copy(root: &Path, object: &Cloud, build: Build, tasks: &TaskTracker) -> OpenStore {
    let mut opening = Opening::ledger(
        &folders(root),
        "acct-1",
        test_store(),
        test_store_spoken(),
        build,
    );
    opening.attached = Some(object.attached(root, "acct-1"));
    open(opening, tasks, CancellationToken::new())
        .await
        .expect("the copy opens")
}

/// The arguments of three notes: one with no `text`, one whose `text` is a
/// number, and a good one with a property that its version lacks.
fn written() -> [Value; 3] {
    [
        json!({"id": "note-0a1b2c3d"}),
        json!({"id": "note-1a1b2c3d", "text": 7}),
        json!({"id": "note-2a1b2c3d", "text": "Eggs.", "mood": "calm"}),
    ]
}

/// The ids of the notes that `copy`'s tables hold.
fn ids(copy: &OpenStore) -> Value {
    let live = copy.store().expect("the copy is open");
    let rows = live.query_raw(r#"select "id" from "notes" order by "id""#, &[]);
    serde_json::to_value(rows.expect("the tables read")).unwrap()
}

/// The one failure of `v1.NoteWritten` at `at` of `keyword`.
fn failed(at: &str, keyword: &str) -> Refused {
    Refused::Failed {
        name: "v1.NoteWritten".to_string(),
        failures: vec![Failure {
            at: at.to_string(),
            keyword: keyword.to_string(),
        }],
    }
}

#[test]
fn events_that_their_type_does_not_read() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let object = Cloud::serve().await;
        for args in written() {
            object.write("v1.NoteWritten", args);
        }
        let tasks = TaskTracker::new();
        let good = json!([{"id": "note-2a1b2c3d"}]);

        let first = copy(root.path(), &object, build(), &tasks).await;
        let caught_up = first.caught_up(STEP).await;
        assert!(matches!(caught_up, Ok(CaughtUp::At(_))), "{caught_up:?}");
        assert!(first.closed().is_none(), "{:?}", first.closed());
        assert_eq!(ids(&first), good);
        let logged = first.events(&["v1.NoteWritten"]).unwrap();
        let args: Vec<_> = logged.into_iter().map(|event| event.args).collect();
        assert_eq!(args, written());

        let named: Vec<_> = first
            .not_taken()
            .unwrap()
            .into_iter()
            .map(|event| (event.number, event.name, event.why))
            .collect();
        let name = || "v1.NoteWritten".to_string();
        assert_eq!(
            named,
            [
                (1, name(), failed("", "required")),
                (2, name(), failed("/text", "type")),
            ]
        );
        first.shut().await.unwrap();
        assert_eq!(
            first.not_taken(),
            Err(ReadError::Shut {
                store: "ledger_acct-1".to_string()
            })
        );

        // The object answers no pull of the second opening, so a new build
        // makes its tables from the copy's own log.
        object.hold_pulls_of(TOKEN);
        let again = copy(root.path(), &object, Build::new("a2", "b1"), &tasks).await;
        assert_eq!(ids(&again), good);
        again.shut().await.unwrap();
    });
}

/// The event keeps the name and the schema's hash that LiveStore gives its
/// type, since each copy's log holds the hash beside the event.
#[test]
fn an_events_name_and_hash() {
    let schema = test_store().build();
    let note = schema.event("v1.NoteWritten").expect("the event is there");
    assert_eq!(note.schema_hash, v1::NoteWritten::def().schema_hash());
    assert!(!note.client_only);
}
