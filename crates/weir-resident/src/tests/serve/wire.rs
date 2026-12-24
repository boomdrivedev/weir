//! Each ask and each line reads back as it was written, and an ask out of
//! its form is refused naming what does not read and no value of it
//! (store-serving, "An ask that does not read does nothing", "A refusal
//! holds no argument's value").

use serde_json::{json, Value};

use crate::serve::wire::{
    Ask, At, CallerHello, Code, Event, Hello, Line, NewEvent, Refusal, STORES,
};

/// A text that no refusal may hold.
const SECRET: &str = "bds1.secret";

/// An event of an ask.
fn event() -> Value {
    json!({"name": "v1.NoteWritten", "args": {"id": "n1", "text": SECRET}})
}

#[test]
fn asks_out_of_their_form() {
    let commit = |fields: Value| {
        let mut ask = json!({"op": "commit", "store": "notes_local"});
        for (name, value) in fields.as_object().unwrap() {
            ask[name] = value.clone();
        }
        ask
    };
    let table = [
        // The scenario "Asks out of their form".
        (json!({"op": "after", "store": "notes_local"}), "`after`"),
        (
            json!({"op": "after", "store": "notes_local", "after": -1}),
            "`after`",
        ),
        (json!({"op": "subscribe", "after": 0}), "`store`"),
        (commit(json!({})), "neither `event` nor `events`"),
        (
            commit(json!({"event": event(), "events": [event()]})),
            "both `event` and `events`",
        ),
        (commit(json!({"events": []})), "`events`"),
        // The scenario "A field misspelled".
        (commit(json!({"event": event(), "lats": 3})), "`lats`"),
        // Each other field, missing, of the wrong shape or not of the ask.
        (json!({"op": SECRET, "store": "notes_local"}), "`op`"),
        (json!({"op": 3}), "`op`"),
        (json!([SECRET]), "`op`"),
        (
            json!({"op": "after", "store": 3, "after": 0}),
            "`store` of the ask `after`",
        ),
        (
            json!({"op": "after", "store": "notes_local", "after": SECRET}),
            "`after`",
        ),
        (
            json!({"op": "after", "store": "notes_local", "after": 1.5}),
            "`after`",
        ),
        (
            json!({"op": "after", "store": "notes_local", "after": 0, "last": 3}),
            "`last`",
        ),
        (
            json!({"op": "subscribe", "store": "notes_local", "after": null}),
            "`after`",
        ),
        (commit(json!({"event": event(), "last": SECRET})), "`last`"),
        (commit(json!({"events": event()})), "`events`"),
        (commit(json!({"event": SECRET})), "`event` is not an object"),
        (
            commit(json!({"event": {"args": {"text": SECRET}}})),
            "`name` of the field `event` is missing",
        ),
        (
            commit(json!({"event": {"name": {"text": SECRET}, "args": {}}})),
            "`name`",
        ),
        (
            commit(json!({"event": {"name": "v1.NoteWritten"}})),
            "`args`",
        ),
        (
            commit(json!({"event": {"name": "v1.NoteWritten", "args": SECRET}})),
            "`args`",
        ),
        (
            commit(
                json!({"events": [event(), {"name": "v1.NoteWritten", "args": {}, "arg": SECRET}]}),
            ),
            "the event 2 names no field `arg`",
        ),
    ];
    for (ask, names) in table {
        let refusal = Ask::read(&ask).expect_err(&ask.to_string());
        assert!(refusal.why.contains(names), "{ask}: {refusal}");
        assert!(!format!("{refusal:?}").contains("secret"), "{refusal:?}");
        let read = serde_json::from_value::<Ask>(ask.clone()).expect_err("serde refuses it too");
        assert_eq!(read.to_string(), refusal.why, "{ask}");
    }
}

#[test]
fn each_ask_reads_back() {
    let new = |id: &str| NewEvent {
        name: "v1.NoteWritten".to_string(),
        args: json!({"id": id}),
    };
    let store = || "notes_local".to_string();
    let event = |id: &str| json!({"name": "v1.NoteWritten", "args": {"id": id}});
    let table = [
        (
            Ask::After {
                store: store(),
                after: 3,
            },
            json!({"op": "after", "store": "notes_local", "after": 3}),
        ),
        (
            Ask::Subscribe {
                store: store(),
                after: Some(0),
            },
            json!({"op": "subscribe", "store": "notes_local", "after": 0}),
        ),
        (
            Ask::Subscribe {
                store: store(),
                after: None,
            },
            json!({"op": "subscribe", "store": "notes_local"}),
        ),
        (
            Ask::Commit {
                store: store(),
                events: vec![new("n1")],
                last: Some(3),
            },
            json!({"op": "commit", "store": "notes_local", "event": event("n1"), "last": 3}),
        ),
        (
            Ask::Commit {
                store: store(),
                events: vec![new("n1"), new("n2")],
                last: None,
            },
            json!({"op": "commit", "store": "notes_local", "events": [event("n1"), event("n2")]}),
        ),
    ];
    for (ask, line) in table {
        assert_eq!(serde_json::to_value(&ask).unwrap(), line);
        assert_eq!(serde_json::from_value::<Ask>(line).unwrap(), ask);
    }
}

#[test]
fn each_line_reads_back() {
    let refusal = |code| Refusal {
        code,
        why: "why".to_string(),
        store: None,
        at: None,
        event: None,
        last: None,
    };
    let mut table = vec![
        (
            Line::Hello(Hello {
                version: "1.3.0".to_string(),
                revision: "revision".to_string(),
                build: "build".to_string(),
                protocol: 4,
                stores: STORES,
                pid: 812,
            }),
            json!({"hello": {"version": "1.3.0", "revision": "revision", "build": "build",
                "protocol": 4, "stores": 1, "pid": 812}}),
        ),
        (
            Line::Event(Event {
                number: 4,
                parent: 3,
                name: "v1.NoteWritten".to_string(),
                args: json!({"id": "n1"}),
                client: "client".to_string(),
                session: "resident".to_string(),
            }),
            json!({"event": {"number": 4, "parent": 3, "name": "v1.NoteWritten",
                "args": {"id": "n1"}, "client": "client", "session": "resident"}}),
        ),
        (
            Line::At(At {
                last: 4,
                settled: 3,
            }),
            json!({"at": {"last": 4, "settled": 3}}),
        ),
        (Line::Renumbered(3), json!({"renumbered": 3})),
        (Line::Committed(vec![4, 5]), json!({"committed": [4, 5]})),
        (
            Line::Refused(Refusal {
                store: Some("notes_local".to_string()),
                at: Some(2),
                event: Some("v1.NoteWritten".to_string()),
                last: Some(4),
                ..refusal(Code::Moved)
            }),
            json!({"refused": {"code": "moved", "why": "why", "store": "notes_local",
                "at": 2, "event": "v1.NoteWritten", "last": 4}}),
        ),
    ];
    for (code, word) in [
        (Code::Unread, "unread"),
        (Code::Unserved, "unserved"),
        (Code::Unreadable, "unreadable"),
        (Code::PastEnd, "past_end"),
        (Code::Unfit, "unfit"),
        (Code::Untaken, "untaken"),
        (Code::Moved, "moved"),
        (Code::Busy, "busy"),
        (Code::Unheld, "unheld"),
        (Code::Stopped, "stopped"),
        (Code::Restore, "restore"),
    ] {
        table.push((
            Line::Refused(refusal(code)),
            json!({"refused": {"code": word, "why": "why"}}),
        ));
    }
    for (line, written) in table {
        assert_eq!(serde_json::to_value(&line).unwrap(), written);
        assert_eq!(serde_json::from_value::<Line>(written).unwrap(), line);
    }
}

#[test]
fn a_hello_reads_back() {
    let hello = CallerHello {
        client: "notes".to_string(),
        version: "1.2.0".to_string(),
    };
    let line = json!({"hello": "notes/1.2.0"});
    assert_eq!(serde_json::to_value(&hello).unwrap(), line);
    assert_eq!(serde_json::from_value::<CallerHello>(line).unwrap(), hello);
    for line in [
        json!({"hello": SECRET}),
        json!({"hello": "/1.2.0"}),
        json!({"hello": "notes/"}),
        json!({"hello": 3}),
        json!({"hello": "notes/1.2.0", "op": SECRET}),
        json!({"op": "after", "store": SECRET, "after": 0}),
        json!([SECRET]),
    ] {
        let refusal = CallerHello::read(&line).expect_err(&line.to_string());
        assert!(!refusal.why.contains("secret"), "{refusal}");
    }
}
