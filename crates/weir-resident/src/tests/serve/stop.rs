//! A stop of the resident ends each connection once the commit that is
//! being written is answered, and a store that shuts alone ends only the
//! subscriptions to it (store-serving, "A resident's stop ends each
//! connection").

use std::sync::Arc;

use serde_json::{json, Value};
use tokio::net::UnixStream;

use super::super::ahead::within;
use super::super::commit_at::the_database_is_held;
use super::super::{runtime, schema, spoken};
use super::{after, code_of, commit_of, numbered, put, Resident, STEP};
use crate::serve::{Answering, Asks, Caller, Writer};

/// The subscription to `notes_local` from now on.
fn subscribe() -> Value {
    json!({"op": "subscribe", "store": "notes_local"})
}

#[test]
fn a_stop_with_a_subscriber() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let _store = resident.store("notes").await;
        let mut subscriber = resident.caller().await;
        assert!(subscriber.ask(subscribe()).await.get("at").is_some());
        // One that waits between two asks, and one that has sent no hello.
        let mut idle = resident.caller().await;
        let mut stranger = resident.stranger().await;
        let path = resident.path();
        resident.tasks.stop(STEP).await.expect("no task is left");
        assert_eq!(resident.tasks.tracker().len(), 0);
        for caller in [&mut subscriber, &mut idle, &mut stranger] {
            assert_eq!(caller.hear().await, None);
        }
        assert!(UnixStream::connect(&path).await.is_err());
    });
}

#[test]
fn a_stop_as_a_commit_is_written() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let mut store = resident.opened("notes", schema(), spoken()).await;
        let (call, held) = the_database_is_held();
        store.after_try = Some(call);
        let _store = resident.serve(store);
        let mut caller = resident.caller().await;
        caller.say(commit_of("n1")).await;
        within(
            STEP,
            || held.lock().unwrap().is_some(),
            "the leader's hold as the commit is pushed",
        )
        .await;
        let stopping = tokio::spawn({
            let tasks = resident.tasks.clone();
            async move { tasks.stop(STEP).await }
        });
        resident.tasks.token().cancelled().await;
        drop(held.lock().unwrap().take());
        assert_eq!(caller.hear().await, Some(json!({"committed": [1]})));
        assert_eq!(caller.hear().await, None);
        stopping.await.unwrap().expect("no task is left");
    });
}

#[test]
fn a_store_that_shuts_under_a_subscriber() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        let files = resident.store("files").await;
        put(&notes, &["n1"]).await;
        put(&files, &["f1"]).await;
        let mut subscriber = resident.caller().await;
        assert!(subscriber.ask(subscribe()).await.get("at").is_some());
        // An ask that comes meanwhile is answered after the subscription.
        subscriber.say(after("files_local", 0)).await;
        notes.shut().await.unwrap();
        let refusal = subscriber.hear().await.unwrap();
        assert_eq!(code_of(&refusal), "unserved");
        assert_eq!(refusal["refused"]["store"], "notes_local");
        assert_eq!(subscriber.events().await.0, numbered(1, &["f1"]));

        // The store's locks are free, so it opens again.
        let _again = resident.store("notes").await;
        subscriber.say(after("notes_local", 0)).await;
        assert_eq!(subscriber.events().await.0, numbered(1, &["n1"]));
        resident.end().await;
    });
}

#[test]
fn a_store_that_is_dropped_under_a_subscriber() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        let mut subscriber = resident.caller().await;
        assert!(subscriber.ask(subscribe()).await.get("at").is_some());
        assert_eq!(Arc::strong_count(&notes), 1, "a wait keeps no store open");
        drop(notes);
        assert_eq!(code_of(&subscriber.hear().await.unwrap()), "unserved");
        resident.end().await;
    });
}

/// A tool whose answer never ends.
struct Endless;

impl Asks for Endless {
    fn answer<'a>(&'a self, _: &'a Value, _: &'a Caller, mut lines: Writer<'a>) -> Answering<'a> {
        Box::pin(async move {
            lines.write(&json!({"well": true})).await?;
            std::future::pending().await
        })
    }
}

#[test]
fn a_stop_as_a_tools_ask_runs_on() {
    runtime().block_on(async {
        let resident = Resident::made(|serving| serving.asks(Endless)).await;
        let mut caller = resident.caller().await;
        caller.ask(json!({"ask": "all"})).await;
        resident.end().await;
        assert_eq!(caller.hear().await, None);
    });
}
