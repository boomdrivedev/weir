//! A subscriber gets each event as it enters the store, once and in the
//! log's order, learns which events were numbered again, and holds nothing
//! up where it does not read (store-serving).

use std::time::Duration;

use serde_json::{json, Value};
use tokio::time::Instant;

use super::super::ahead::within;
use super::super::commit::failing_on_the_leader;
use super::super::{note, runtime, schema, spoken};
use super::{
    a_note, about, after, code_of, commit_of, event_of, numbered, put, Resident, Talk, STEP, TOKEN,
    WRITTEN,
};
use crate::kit::{self, Cloud, Setup};
use crate::serve::{Connection, Serving, TAKEN_WITHIN};

/// A subscription to `store` after `after`, or from now on.
fn subscribe(store: &str, after: Option<u64>) -> Value {
    match after {
        Some(after) => json!({"op": "subscribe", "store": store, "after": after}),
        None => json!({"op": "subscribe", "store": store}),
    }
}

/// The line of the last and the settled number.
fn at(last: u64, settled: u64) -> Value {
    json!({"at": {"last": last, "settled": settled}})
}

#[test]
fn each_way_that_an_event_enters() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let object = Cloud::serve().await;
        let store = resident.synced(&object, 0).await;
        let mut subscriber = resident.caller().await;
        assert_eq!(subscriber.ask(subscribe(store.id(), None)).await, at(0, 0));

        let mut caller = resident.caller().await;
        let mut commit = commit_of("caller");
        commit["store"] = json!(store.id());
        assert_eq!(caller.ask(commit).await, json!({"committed": [1]}));
        store
            .commit(vec![note("tool", "Bread.").into()])
            .await
            .unwrap();
        within(STEP, || object.log().len() == 2, "both at the object").await;
        object.write(WRITTEN, a_note("cloud").1);

        let mut events = Vec::new();
        while events.len() < 3 {
            let line = subscriber.hear().await.unwrap();
            if line.get("at").is_none() {
                events.push(event_of(&line));
            }
        }
        assert_eq!(events, numbered(1, &["caller", "tool", "cloud"]));
        resident.end().await;
    });
}

#[test]
fn a_subscription_from_a_number() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1", "n2", "n3"]).await;
        let mut from = resident.caller().await;
        from.say(subscribe("notes_local", Some(1))).await;
        assert_eq!(from.events().await, (numbered(2, &["n2", "n3"]), (3, 3)));
        // The scenario "A subscription that names no number".
        let mut now = resident.caller().await;
        assert_eq!(now.ask(subscribe("notes_local", None)).await, at(3, 3));
        put(&notes, &["n4"]).await;
        for subscriber in [&mut from, &mut now] {
            assert_eq!(subscriber.events().await, (numbered(4, &["n4"]), (4, 4)));
        }
        resident.end().await;
    });
}

#[test]
fn a_subscription_past_the_last_event() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1", "n2", "n3"]).await;
        let mut caller = resident.caller().await;
        let refusal = caller.ask(subscribe("notes_local", Some(7))).await;
        assert_eq!(code_of(&refusal), "past_end");
        assert_eq!(refusal["refused"]["last"], 3);
        caller.say(after("notes_local", 2)).await;
        assert_eq!(caller.events().await.0, numbered(3, &["n3"]));
        resident.end().await;
    });
}

#[test]
fn waiting_events_that_the_object_takes() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let object = Cloud::serve().await;
        object.hold_pushes_of(TOKEN);
        let store = resident.synced(&object, 1).await;
        put(&store, &["own"]).await;
        let mut subscriber = resident.caller().await;
        subscriber.say(subscribe(store.id(), Some(0))).await;
        assert_eq!(
            subscriber.events().await,
            (numbered(1, &["cloud-1", "own"]), (2, 1))
        );
        object.let_pushes_go(TOKEN);
        assert_eq!(subscriber.hear().await, Some(at(2, 2)));
        put(&store, &["next"]).await;
        assert_eq!(
            event_of(&subscriber.hear().await.unwrap()),
            (3, "next".to_string())
        );
        resident.end().await;
    });
}

#[test]
fn two_subscribers() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        let mut subscribers = [resident.caller().await, resident.caller().await];
        for subscriber in &mut subscribers {
            assert_eq!(
                subscriber.ask(subscribe("notes_local", None)).await,
                at(0, 0)
            );
        }
        let ids: Vec<String> = (1..=150).map(|n| format!("n{n}")).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        // In commits of one and of many, so that a look finds each.
        put(&notes, &ids[..1]).await;
        put(&notes, &ids[1..120]).await;
        for id in &ids[120..] {
            put(&notes, &[id]).await;
        }
        for subscriber in &mut subscribers {
            let mut events = Vec::new();
            let mut ends = (0, 0);
            while ends != (150, 150) {
                let (more, at) = subscriber.events().await;
                events.extend(more);
                ends = at;
            }
            assert_eq!(events, numbered(1, &ids));
        }
        resident.end().await;
    });
}

#[test]
fn an_event_of_another_host_at_a_waiting_events_number() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let object = Cloud::serve().await;
        object.hold_pushes_of(TOKEN);
        let store = resident.synced(&object, 3).await;
        put(&store, &["own"]).await;
        let mut subscriber = resident.caller().await;
        subscriber.say(subscribe(store.id(), Some(3))).await;
        assert_eq!(subscriber.events().await, (numbered(4, &["own"]), (4, 3)));
        object.write(WRITTEN, a_note("other").1);
        assert_eq!(subscriber.hear().await, Some(json!({"renumbered": 3})));
        assert_eq!(
            subscriber.events().await,
            (numbered(4, &["other", "own"]), (5, 4))
        );
        resident.end().await;
    });
}

#[test]
fn a_subscriber_of_a_stopped_leader() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let store = resident
            .opened("notes", failing_on_the_leader(), spoken())
            .await;
        let store = resident.serve(store);
        let mut subscriber = resident.caller().await;
        assert_eq!(
            subscriber.ask(subscribe("notes_local", None)).await,
            at(0, 0)
        );
        let mut caller = resident.caller().await;
        assert_eq!(code_of(&caller.ask(commit_of("n1")).await), "stopped");
        let refusal = subscriber.hear().await.unwrap();
        assert_eq!(code_of(&refusal), "stopped");
        store.closes().await;
        let refusal = subscriber.ask(after("notes_local", 0)).await;
        assert_eq!(code_of(&refusal), "stopped");
        resident.end().await;
    });
}

#[test]
fn a_subscriber_that_goes() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let _store = resident.store("notes").await;
        let before = resident.tasks.tracker().len();
        let mut subscriber = resident.caller().await;
        assert_eq!(
            subscriber.ask(subscribe("notes_local", None)).await,
            at(0, 0)
        );
        assert!(resident.tasks.tracker().len() > before);
        drop(subscriber);
        within(
            STEP,
            || resident.tasks.tracker().len() == before,
            "the end of the connection's task",
        )
        .await;
        resident.end().await;
    });
}

#[test]
fn a_subscriber_that_stops_reading() {
    kit::run(Setup::default(), |kit| async move {
        let store = std::sync::Arc::new(kit.store(schema(), spoken()).await);
        let serving = Serving::new(about(), kit.tasks());
        serving.store(&store);
        let connect = || {
            let (own, other) = tokio::io::duplex(1024);
            let serving = serving.clone();
            let ends = kit.tasks().spawn(|stop| async move {
                serving.converse(Connection::over(own, None), &stop).await;
                Instant::now()
            });
            (Talk::over(other), ends)
        };
        let (mut slow, ends) = connect();
        slow.greet().await;
        assert_eq!(slow.ask(subscribe("kit_local", None)).await, at(0, 0));

        let (mut caller, _ends) = connect();
        caller.greet().await;
        let mut commit = commit_of("n0");
        commit["store"] = json!("kit_local");
        let mut written = Vec::new();
        for n in 1..=40 {
            commit["event"]["args"]["id"] = json!(format!("n{n}"));
            assert_eq!(caller.ask(commit.clone()).await, json!({"committed": [n]}));
            written.push(format!("n{n}"));
        }
        let stuck = Instant::now();
        let ids: Vec<&str> = written.iter().map(String::as_str).collect();
        caller.say(after("kit_local", 0)).await;
        assert_eq!(caller.events().await, (numbered(1, &ids), (40, 40)));
        assert!(!ends.is_finished(), "the subscriber has time to read");

        let ended = ends.await.unwrap();
        let waited = ended - stuck;
        assert!(
            waited <= TAKEN_WITHIN && waited > TAKEN_WITHIN - Duration::from_secs(5),
            "{waited:?}"
        );
        // The caller still is answered.
        caller.say(after("kit_local", 39)).await;
        assert_eq!(caller.events().await.0, numbered(40, &["n40"]));
    });
}
