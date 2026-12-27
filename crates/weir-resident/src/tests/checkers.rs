//! An open store builds the checker of each event kind once, for its commits
//! and its tool's reads (tool-stores, "An open store builds each event kind's
//! checker once"), and the time of one large commit, which no gate runs. The
//! store's schema is the generator's own test schema of three event kinds.
//! Each test that counts gives a builder that adds one to the test's own
//! counter.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::time::Instant;

use livestore_schema::{Event as Defined, EventInput, MaterializeError, Schema, SchemaBuilder};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_instance::{Checker, Checkers, Refused};

use super::{build, folders, runtime};
use crate::check::{HeldCheckers, Spoken, Unfit};
use crate::store::{open, CommitError, OpenStore, Opening};

// The generated Rust as weir-schema wrote it, which that crate's tests hold
// byte for byte, so the crate's format task leaves it as prettyplease laid
// it out.
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "../../../weir-schema/tests/fixtures/notes/rust/mod.rs"]
mod notes;

use notes::{v1, v2, Event};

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

/// The store as the cloud speaks it, whose checkers `checker` builds.
fn spoken(checker: fn(&str) -> Result<Checker, Refused>) -> Spoken {
    Spoken {
        names: notes::NAMES,
        checker,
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
fn a_thousand_events_build_three_checkers() {
    static BUILT: AtomicUsize = AtomicUsize::new(0);
    fn counted(name: &str) -> Result<Checker, Refused> {
        BUILT.fetch_add(1, Ordering::SeqCst);
        notes::checker(name)
    }
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = opened(state.path(), "notes", spoken(counted), &tasks).await;
        store.commit(inputs(1000)).await.unwrap();
        for _ in 0..2 {
            let logged = store.events(notes::NAMES).unwrap();
            assert_eq!(logged.len(), 1000);
            for (at, logged) in logged.into_iter().enumerate() {
                let read = Event::read_by(&logged.name, logged.args, store.checkers()).unwrap();
                assert_eq!((read.name(), read.args()), nth(at));
            }
        }
        assert_eq!(BUILT.load(Ordering::SeqCst), 3);
        store.shut().await.unwrap();
    });
}

#[test]
fn two_open_stores() {
    static BUILT: AtomicUsize = AtomicUsize::new(0);
    fn counted(name: &str) -> Result<Checker, Refused> {
        BUILT.fetch_add(1, Ordering::SeqCst);
        notes::checker(name)
    }
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        for (name, built) in [("notes", 1), ("others", 2)] {
            let store = opened(state.path(), name, spoken(counted), &tasks).await;
            for _ in 0..2 {
                store.commit(inputs(1)).await.unwrap();
            }
            assert_eq!(BUILT.load(Ordering::SeqCst), built, "{name}");
            store.shut().await.unwrap();
        }
    });
}

#[test]
fn a_first_use_by_many_threads() {
    static BUILT: AtomicUsize = AtomicUsize::new(0);
    fn counted(name: &str) -> Result<Checker, Refused> {
        BUILT.fetch_add(1, Ordering::SeqCst);
        notes::checker(name)
    }
    const THREADS: usize = 8;
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = opened(state.path(), "notes", spoken(counted), &tasks).await;
        let held = store.checkers();
        let together = Barrier::new(THREADS);
        let ask = || {
            together.wait();
            held.checker("v1.NoteWritten").unwrap()
        };
        let given: Vec<Arc<Checker>> = std::thread::scope(|threads| {
            let asked: Vec<_> = (0..THREADS).map(|_| threads.spawn(ask)).collect();
            asked
                .into_iter()
                .map(|asked| asked.join().unwrap())
                .collect()
        });
        assert_eq!(BUILT.load(Ordering::SeqCst), 1);
        assert_eq!(given.len(), THREADS);
        assert!(given.iter().all(|one| Arc::ptr_eq(one, &given[0])));
        store.shut().await.unwrap();
    });
}

#[test]
fn a_name_of_no_event() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = opened(state.path(), "notes", spoken(notes::checker), &tasks).await;
        let held: &HeldCheckers = store.checkers();
        held.checker("v1.NoteWritten").unwrap();
        let refused = held.checker("v9.NoteWritten").unwrap_err();
        assert_eq!(refused.to_string(), "the schema holds no `v9.NoteWritten`");
        assert_eq!(format!("{held:?}"), r#"HeldCheckers(["v1.NoteWritten"])"#);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_refusal_at_the_commit() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = opened(state.path(), "notes", spoken(notes::checker), &tasks).await;
        let (name, args) = (
            "v1.NoteArchived",
            json!({"id": "note-XYZ", "reason": "done"}),
        );
        let versions = [v1::SCHEMA, v2::SCHEMA];
        let of_one = weir_instance::check(&versions, name, &args).unwrap_err();
        for _ in 0..2 {
            let refused = store.commit(vec![input(name, args.clone())]).await;
            let refused = refused.expect_err("the schema refuses it");
            let words = refused.to_string();
            assert!(words.contains(&of_one.to_string()), "{words}");
            let CommitError::Unfit { why, .. } = refused else {
                panic!("{refused:?}");
            };
            assert_eq!(why, Unfit::Schema(of_one.clone()));
        }
        store.shut().await.unwrap();
    });
}

#[test]
#[ignore = "it measures a time, which no gate holds"]
fn the_time_of_ten_thousand_events() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = opened(state.path(), "notes", spoken(notes::checker), &tasks).await;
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
