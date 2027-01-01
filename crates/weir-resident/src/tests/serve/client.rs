//! weir's client reads and commits at the resident that weir serves
//! (resident-client, "A commit whose resident ended is looked for by its
//! events' ids").

use std::time::Duration;

use serde_json::Value;

use super::super::runtime;
use super::{a_note, put, Resident, STEP};
use crate::client::{Client, Commit, Unanswered};
use crate::serve::wire::{CallerHello, Code, NewEvent};

/// The event that writes the note `id`.
fn note(id: &str) -> NewEvent {
    let (name, args) = a_note(id);
    NewEvent { name, args }
}

/// The id of a note's event.
fn id_of(_: &str, args: &Value) -> Option<String> {
    args.get("id")?.as_str().map(str::to_string)
}

#[test]
fn a_client_commits_and_finds_its_events_by_their_ids() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let store = resident.store("notes").await;
        put(&store, &["n1"]).await;
        let client = Client {
            path: resident.path(),
            hello: CallerHello {
                client: "notes".to_string(),
                version: "1.2.0".to_string(),
            },
            within: STEP,
            next: STEP,
        };
        let asked = tokio::task::spawn_blocking(move || {
            let commit = Commit {
                store: "notes_local",
                events: &[note("n2"), note("n3")],
                last: None,
                since: 1,
                id: &id_of,
            };
            assert_eq!(client.taken(&commit).unwrap(), None);
            assert_eq!(client.commit(&commit).unwrap(), [2, 3]);
            assert_eq!(client.taken(&commit).unwrap(), Some(vec![2, 3]));
            let (events, at) = client.after("notes_local", 1).unwrap();
            let numbers: Vec<u64> = events.iter().map(|event| event.number).collect();
            assert_eq!((numbers, at.last), (vec![2, 3], 3));
            // The wait for a resident that serves the store.
            let client = Client {
                next: Duration::from_millis(50),
                ..client
            };
            match client.after("other_local", 0) {
                Err(Unanswered::Refused(refusal)) => assert_eq!(refusal.code, Code::Unserved),
                other => panic!("{other:?}"),
            }
        });
        asked.await.unwrap();
        resident.end().await;
    });
}
