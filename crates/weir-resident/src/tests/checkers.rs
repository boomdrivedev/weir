//! An open store checks its events by weir's checkers (tool-stores), and
//! the time of one large commit, which no gate runs. The store's schema is
//! the generator's own test schema of three event kinds.

use std::path::Path;
use std::time::Instant;

use livestore_schema::{Event as Defined, EventInput, MaterializeError, Schema, SchemaBuilder};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{build, folders, runtime};
use crate::check::Spoken;
use crate::store::{open, OpenStore, Opening};

// The generated Rust as weir-schema wrote it, which that crate's tests hold
// byte for byte, so the crate's format task leaves it as prettyplease laid
// it out.
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "../../../weir-schema/tests/fixtures/notes/rust/mod.rs"]
mod notes;

use notes::{v1, v2};

/// How many events the timed commit holds.
const MANY: usize = 10_000;

/// The store's schema, not yet built: its three event kinds, each with a
/// materializer that writes no row.
fn schema() -> SchemaBuilder {
    let builder = nothing::<v1::NoteArchived>(Schema::builder());
    let builder = nothing::<v1::NoteWritten>(builder);
    nothing::<v2::NoteWritten>(builder)
}

/// `builder` with the event `E` and a materializer that writes no row.
fn nothing<E: Defined>(builder: SchemaBuilder) -> SchemaBuilder {
    builder.materialize::<E, _>(|_, _| Ok::<(), MaterializeError>(()))
}

/// The store as the cloud speaks it, by the generated Rust.
fn spoken() -> Spoken {
    Spoken {
        names: notes::NAMES,
        check: notes::check,
        makers: &[],
    }
}

/// Opens `<name>_local` with the folders of `root`.
async fn opened(root: &Path, name: &str, spoken: Spoken, tasks: &TaskTracker) -> OpenStore {
    open(
        Opening::new(&folders(root), name, "local", schema(), spoken, build()),
        tasks,
        CancellationToken::new(),
    )
    .await
    .expect("the store opens")
}

/// The event `at` of a commit, of each of the three kinds in turn: its name
/// and its arguments.
fn nth(at: usize) -> (&'static str, Value) {
    let id = format!("note-{at:08x}");
    match at % 3 {
        0 => ("v1.NoteArchived", json!({"id": id, "reason": "done"})),
        1 => (
            "v1.NoteWritten",
            json!({
                "id": id,
                "title": "Groceries",
                "body": {"kind": "plain", "text": "Milk, bread and eggs."},
                "tags": ["urgent"],
                "labels": {"list": "home"},
                "words": 4,
                "weight": 0.25,
                "pinned": true,
                "author": {"name": "Ada"},
                "written_at": "2026-11-30T09:15:00Z",
            }),
        ),
        _ => (
            "v2.NoteWritten",
            json!({
                "id": id,
                "revision": 2,
                "text": "Milk, bread, eggs and tea.",
                "links": {"shop": {"url": "https://example.com/shop"}},
                "priority": "high",
            }),
        ),
    }
}

/// LiveStore's input of the event `name` with `args`, unchecked.
fn input(name: &str, args: Value) -> EventInput {
    fn typed<E: Defined + serde::de::DeserializeOwned>(args: Value) -> EventInput
    where
        EventInput: From<E>,
    {
        EventInput::from(serde_json::from_value::<E>(args).expect("the type reads the arguments"))
    }
    match name {
        "v1.NoteArchived" => typed::<v1::NoteArchived>(args),
        "v1.NoteWritten" => typed::<v1::NoteWritten>(args),
        "v2.NoteWritten" => typed::<v2::NoteWritten>(args),
        other => panic!("the schema holds no {other}"),
    }
}

/// The first `count` events, as one commit takes them.
fn inputs(count: usize) -> Vec<EventInput> {
    (0..count)
        .map(|at| {
            let (name, args) = nth(at);
            input(name, args)
        })
        .collect()
}

#[test]
#[ignore = "it measures a time, which no gate holds"]
fn the_time_of_ten_thousand_events() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = opened(state.path(), "notes", spoken(), &tasks).await;
        let events = inputs(MANY);
        let began = Instant::now();
        store.commit(events).await.unwrap();
        println!(
            "one commit of {MANY} events: {} ms",
            began.elapsed().as_millis()
        );
        store.shut().await.unwrap();
    });
}
