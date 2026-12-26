//! A caller's commit over the wire: its numbers, and each refusal with its
//! code and no value of an argument (store-serving, "A caller's commit is
//! checked as the cloud checks a push", "A store that cannot answer says
//! so", "A refusal holds no argument's value"). How the store writes it is
//! in `commit_at.rs`.

use std::time::Duration;

use serde_json::{json, Value};

use super::super::commit::failing_on_the_leader;
use super::super::commit_at::the_database_is_held;
use super::super::restored::with_refused_copy;
use super::super::{runtime, schema, spoken, spoken_with_maker, test_store, test_store_spoken};
use super::{after, code_of, commit_of, numbered, put, Resident};
use crate::kit::Cloud;

/// A text that no line of an answer may hold.
const SECRET: &str = "bds1.secret";

/// The commit of `events` to `store`, each a note's arguments.
fn commit(store: &str, events: &[Value]) -> Value {
    let events: Vec<Value> = events
        .iter()
        .map(|args| json!({"name": "v1.NoteWritten", "args": args}))
        .collect();
    json!({"op": "commit", "store": store, "events": events})
}

#[test]
fn the_numbers_of_a_commit_of_two() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1", "n2", "n3"]).await;
        let mut caller = resident.caller().await;
        let events = [
            json!({"id": "n4", "text": "Milk."}),
            json!({"id": "n5", "text": "Milk."}),
        ];
        assert_eq!(
            caller.ask(commit("notes_local", &events)).await,
            json!({"committed": [4, 5]})
        );
        let mut one = commit_of("n6");
        one["last"] = json!(5);
        assert_eq!(caller.ask(one).await, json!({"committed": [6]}));
        caller.say(after("notes_local", 3)).await;
        assert_eq!(
            caller.events().await,
            (numbered(4, &["n4", "n5", "n6"]), (6, 6))
        );
        resident.end().await;
    });
}

#[test]
fn an_event_that_does_not_fit() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let store = resident
            .opened("notes", test_store(), test_store_spoken())
            .await;
        let _store = resident.serve(store);
        let mut caller = resident.caller().await;

        // The scenario "The second of two does not fit".
        let fits = json!({"id": "note-0a1b2c3d", "text": "Milk."});
        let events = [fits.clone(), json!({"id": SECRET, "text": "Milk."})];
        let refusal = caller.ask(commit("notes_local", &events)).await;
        assert_eq!(code_of(&refusal), "unfit");
        assert_eq!(refusal["refused"]["at"], 2);
        assert_eq!(refusal["refused"]["event"], "v1.NoteWritten");
        let why = refusal["refused"]["why"].as_str().unwrap();
        assert!(why.contains("/id"), "{why}");
        assert!(!refusal.to_string().contains("secret"), "{refusal}");

        // The scenario "A property that the version lacks".
        let mut more = fits;
        more["mood"] = json!(SECRET);
        let refusal = caller.ask(commit("notes_local", &[more])).await;
        assert_eq!(code_of(&refusal), "unfit");
        assert_eq!(refusal["refused"]["at"], 1);
        assert!(!refusal.to_string().contains("secret"), "{refusal}");

        caller.say(after("notes_local", 0)).await;
        assert_eq!(caller.events().await, (vec![], (0, 0)));
        resident.end().await;
    });
}

#[test]
fn a_callers_commit_on_the_socket() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        let mut caller = resident.caller().await;
        let token = ["ghp_", "0a1B2c3D4e5F6g7H8i9J0k1L"].concat();
        let events = [json!({"id": "n1", "text": format!("use {token}")})];
        let refusal = caller.ask(commit("notes_local", &events)).await;
        assert_eq!(code_of(&refusal), "unfit");
        assert_eq!(refusal["refused"]["at"], 1);
        assert_eq!(refusal["refused"]["event"], "v1.NoteWritten");
        let why = refusal["refused"]["why"].as_str().unwrap();
        assert!(why.contains("a secret in its field `/text`"), "{why}");
        assert!(!refusal.to_string().contains(&token), "{refusal}");
        assert_eq!(notes.head().unwrap().size, 0);
        resident.end().await;
    });
}

#[test]
fn an_event_made_by_another() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let object = Cloud::serve().await;
        let store = resident.client(&object, spoken_with_maker()).await;
        let store = resident.serve(store);
        let mut caller = resident.caller().await;
        let events = [json!({"id": "n1", "text": SECRET})];
        let refusal = caller.ask(commit(store.id(), &events)).await;
        assert_eq!(code_of(&refusal), "unfit");
        let why = refusal["refused"]["why"].as_str().unwrap();
        assert!(why.contains("`text`"), "{why}");
        assert!(!refusal.to_string().contains("secret"), "{refusal}");
        resident.end().await;
    });
}

#[test]
fn a_token_in_a_refused_event() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1", "n2"]).await;
        let mut caller = resident.caller().await;

        let events = [
            json!({"id": "n3", "text": SECRET}),
            json!({"id": "n1", "text": SECRET}),
        ];
        let refusal = caller.ask(commit("notes_local", &events)).await;
        assert_eq!(code_of(&refusal), "untaken");
        assert_eq!(refusal["refused"]["at"], 2);
        assert_eq!(refusal["refused"]["event"], "v1.NoteWritten");
        assert!(!refusal.to_string().contains("secret"), "{refusal}");

        for last in [1, u64::MAX] {
            let mut late = commit("notes_local", &events[..1]);
            late["last"] = json!(last);
            let refusal = caller.ask(late).await;
            assert_eq!(code_of(&refusal), "moved");
            assert_eq!(refusal["refused"]["last"], 2);
            assert!(!refusal.to_string().contains("secret"), "{refusal}");
        }

        let mut misspelled = commit("notes_local", &events[..1]);
        misspelled["lats"] = json!(SECRET);
        let refusal = caller.ask(misspelled).await;
        assert_eq!(code_of(&refusal), "unread");
        assert!(refusal.to_string().contains("`lats`"), "{refusal}");
        assert!(!refusal.to_string().contains("secret"), "{refusal}");

        caller.say(after("notes_local", 0)).await;
        assert_eq!(caller.events().await.1, (2, 2));
        resident.end().await;
    });
}

#[test]
fn a_commit_to_a_refused_restore() {
    runtime().block_on(with_refused_copy(async |copy| {
        let resident = Resident::new().await;
        resident.serving.store(&copy);
        let mut caller = resident.caller().await;
        let events = [json!({"id": "own", "text": SECRET})];
        let refusal = caller.ask(commit(copy.id(), &events)).await;
        assert_eq!(code_of(&refusal), "restore");
        assert_eq!(refusal["refused"]["store"], copy.id());
        assert!(!refusal.to_string().contains("secret"), "{refusal}");
        caller.say(after(copy.id(), 0)).await;
        assert_eq!(
            caller.events().await.0,
            numbered(1, &["note-1", "note-2", "note-3"])
        );
        resident.end().await;
    }));
}

#[test]
fn a_leader_that_does_not_write() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let mut store = resident.opened("notes", schema(), spoken()).await;
        let (call, held) = the_database_is_held();
        store.after_try = Some(call);
        store.answered_within = Duration::from_secs(1);
        let _store = resident.serve(store);
        let (mut first, mut second) = (resident.caller().await, resident.caller().await);
        let one = first.ask(commit_of("first")).await;
        assert_eq!(code_of(&one), "unheld");
        assert!(one["refused"]["why"]
            .as_str()
            .unwrap()
            .contains("may still"));
        let other = second.ask(commit_of("second")).await;
        assert_eq!(code_of(&other), "busy");
        drop(held.lock().unwrap().take());
        resident.end().await;
    });
}

#[test]
fn a_stopped_leader() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let store = resident
            .opened("notes", failing_on_the_leader(), spoken())
            .await;
        let store = resident.serve(store);
        let mut caller = resident.caller().await;
        for id in ["n1", "n2"] {
            let refusal = caller.ask(commit_of(id)).await;
            assert_eq!(code_of(&refusal), "stopped");
            assert_eq!(refusal["refused"]["store"], "notes_local");
            assert!(!refusal.to_string().contains("materializer"), "{refusal}");
        }
        // Also once weir has shut the store for it.
        store.closes().await;
        store.shut().await.unwrap();
        assert_eq!(code_of(&caller.ask(commit_of("n3")).await), "stopped");
        resident.end().await;
    });
}
