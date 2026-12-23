//! A caller says hello, and reads the events of each served store after a
//! number (store-serving, "A connection begins with a hello", "A resident
//! serves its open stores by their ids", "A caller reads a store's events
//! after a number", "A number past the store's last event is refused",
//! "Each answer gives the number up to which numbers are final", "A store
//! that cannot answer says so").

use serde_json::json;

use super::super::runtime;
use super::{about, after, code_of, numbered, put, Resident, Talk, TOKEN};
use crate::kit::Cloud;
use crate::serve::Serving;
use crate::tasks::Tasks;

#[test]
fn a_hello_and_its_answer() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let hello = resident.stranger().await.greet().await;
        assert_eq!(
            hello,
            json!({"hello": {"version": "1.3.0", "revision": "revision-1", "build": "a test",
                "protocol": 4, "stores": 1, "pid": std::process::id()}})
        );
        resident.end().await;
    });
}

#[test]
fn an_ask_before_the_hello() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let _store = resident.store("notes").await;
        let mut caller = resident.stranger().await;
        assert_eq!(
            code_of(&caller.ask(after("notes_local", 0)).await),
            "unread"
        );
        assert_eq!(caller.hear().await, None);
        resident.end().await;
    });
}

#[test]
fn two_stores_on_one_socket() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        let files = resident.store("files").await;
        put(&notes, &["n1"]).await;
        put(&files, &["f1", "f2"]).await;
        let mut caller = resident.caller().await;
        caller.say(after("notes_local", 0)).await;
        caller.say(after("files_local", 0)).await;
        assert_eq!(caller.events().await, (numbered(1, &["n1"]), (1, 1)));
        assert_eq!(caller.events().await, (numbered(1, &["f1", "f2"]), (2, 2)));
        resident.end().await;
    });
}

#[test]
fn a_store_that_is_not_served() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1"]).await;
        let mut caller = resident.caller().await;
        let refusal = caller.ask(after("other_local", 0)).await;
        assert_eq!(code_of(&refusal), "unserved");
        assert_eq!(refusal["refused"]["store"], "other_local");
        caller.say(after("notes_local", 0)).await;
        assert_eq!(caller.events().await.0, numbered(1, &["n1"]));
        resident.end().await;
    });
}

#[test]
fn a_store_shut_and_opened_again() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1"]).await;
        let mut caller = resident.caller().await;
        notes.shut().await.unwrap();
        let refusal = caller.ask(after("notes_local", 0)).await;
        assert_eq!(code_of(&refusal), "unserved");
        let _again = resident.store("notes").await;
        caller.say(after("notes_local", 0)).await;
        assert_eq!(caller.events().await.0, numbered(1, &["n1"]));
        resident.end().await;
    });
}

#[test]
fn the_events_after_a_number() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1", "n2", "n3"]).await;
        let mut caller = resident.caller().await;
        let first = caller.ask(after("notes_local", 1)).await;
        for (line, number) in [(first, 2), (caller.hear().await.unwrap(), 3)] {
            assert_eq!(
                line,
                json!({"event": {
                    "number": number,
                    "parent": number - 1,
                    "name": "v1.NoteWritten",
                    "args": {"id": format!("n{number}"), "text": "Milk."},
                    "client": notes.client_id(),
                    "session": "resident",
                }})
            );
        }
        assert_eq!(
            caller.hear().await.unwrap(),
            json!({"at": {"last": 3, "settled": 3}})
        );
        // No event after the number.
        assert_eq!(
            caller.ask(after("notes_local", 3)).await,
            json!({"at": {"last": 3, "settled": 3}})
        );
        resident.end().await;
    });
}

#[test]
fn a_long_log() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        let ids: Vec<String> = (1..=250).map(|n| format!("n{n}")).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        put(&notes, &ids).await;
        let mut caller = resident.caller().await;
        // From 50 the answer ends at the end of a page of the log.
        for from in [0, 50] {
            caller.say(after("notes_local", from)).await;
            assert_eq!(
                caller.events().await,
                (numbered(from + 1, &ids[from as usize..]), (250, 250))
            );
        }
        resident.end().await;
    });
}

#[test]
fn a_position_from_another_history() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1", "n2", "n3"]).await;
        let mut caller = resident.caller().await;
        let refusal = caller.ask(after("notes_local", 7)).await;
        assert_eq!(code_of(&refusal), "past_end");
        assert_eq!(refusal["refused"]["last"], 3);
        assert_eq!(refusal["refused"]["store"], "notes_local");
        resident.end().await;
    });
}

#[test]
fn an_event_that_waits_to_go() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let object = Cloud::serve().await;
        object.hold_pushes_of(TOKEN);
        let store = resident.synced(&object, 2).await;
        put(&store, &["own"]).await;
        let mut caller = resident.caller().await;
        caller.say(after(store.id(), 0)).await;
        assert_eq!(
            caller.events().await,
            (numbered(1, &["cloud-1", "cloud-2", "own"]), (3, 2))
        );
        resident.end().await;
    });
}

#[test]
fn a_log_that_does_not_read() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        let files = resident.store("files").await;
        put(&notes, &["n1"]).await;
        put(&files, &["f1"]).await;
        let leader = notes.leader().unwrap();
        leader
            .db()
            .lock()
            .unwrap()
            .eventlog_conn()
            .execute_batch("drop table eventlog")
            .unwrap();
        drop(leader);
        let mut caller = resident.caller().await;
        let refusal = caller.ask(after("notes_local", 0)).await;
        assert_eq!(code_of(&refusal), "unreadable");
        assert_eq!(refusal["refused"]["store"], "notes_local");
        caller.say(after("files_local", 0)).await;
        assert_eq!(caller.events().await.0, numbered(1, &["f1"]));
        resident.end().await;
    });
}

#[test]
fn a_listening_socket_that_the_tool_gives() {
    runtime().block_on(async {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("given.sock");
        let tasks = Tasks::new();
        let serving = Serving::new(about(), &tasks);
        serving.on(tokio::net::UnixListener::bind(&path).unwrap());
        let stream = tokio::net::UnixStream::connect(&path).await.unwrap();
        let mut caller = Talk::over(stream);
        assert_eq!(caller.greet().await["hello"]["version"], "1.3.0");
        assert_eq!(
            code_of(&caller.ask(after("notes_local", 0)).await),
            "unserved"
        );
        tasks.stop(super::STEP).await.unwrap();
    });
}
