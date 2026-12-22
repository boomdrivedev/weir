//! Each event's leaf
//! (a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments).

use serde_json::{json, Value};

use super::event;
use crate::{leaf, leaf_data, rfc_8785, sha256_hex, Document, Event};

#[test]
fn leaf_of_the_claims_example() {
    // The example that
    // a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments
    // gives.
    let example = event(1, json!({"b": 2, "a": "x"}));
    assert_eq!(
        sha256_hex(&rfc_8785(&example.args)),
        "768ca668c0f84dd39bf269e25c9a3f0af4812e41026b6fead9a2666078ef16f6"
    );
    assert_eq!(
        leaf(&example).to_string(),
        "16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138"
    );
}

/// The example of
/// a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments:
/// each copy of a store, the cloud's among them, computes this leaf
/// from this event.
#[test]
fn the_claims_example_leaf() {
    let event = Event {
        number: 1,
        parent: 0,
        name: "v1.Example".into(),
        client: "c1".into(),
        session: "s1".into(),
        args: json!({"b": 2, "a": "x"}),
    };
    assert_eq!(
        String::from_utf8(leaf_data(&event)).unwrap(),
        r#"{"args":"768ca668c0f84dd39bf269e25c9a3f0af4812e41026b6fead9a2666078ef16f6","client":"c1","name":"v1.Example","number":1,"parent":0,"session":"s1"}"#
    );
    assert_eq!(
        leaf(&event).to_string(),
        "16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138"
    );
}

#[test]
fn leaf_of_no_arguments() {
    let none = event(1, Value::Null);
    assert_eq!(
        sha256_hex(&rfc_8785(&none.args)),
        "74234e98afe7498fb5daf1f36ac2d78acc339464f950703b8c019892f982b90b"
    );
    let object = json!({
        "args": "74234e98afe7498fb5daf1f36ac2d78acc339464f950703b8c019892f982b90b",
        "client": "c1",
        "name": "v1.Example",
        "number": 1,
        "parent": 0,
        "session": "s1",
    });
    assert_eq!(
        leaf(&none),
        tlog_tiles::record_hash(&rfc_8785(&object)).into()
    );
}

#[test]
fn leaf_of_arguments_in_another_order() {
    let one: Value = serde_json::from_str(r#"{"a":"x","b":{"d":1,"c":[2,3]}}"#).unwrap();
    let other: Value = serde_json::from_str(r#"{"b":{"c":[2,3],"d":1},"a":"x"}"#).unwrap();
    assert_eq!(leaf(&event(4, one)), leaf(&event(4, other)));
    let changed: Value = serde_json::from_str(r#"{"b":{"c":[3,2],"d":1},"a":"x"}"#).unwrap();
    assert_ne!(
        leaf(&event(4, json!({"a": "x", "b": {"d": 1, "c": [2, 3]}}))),
        leaf(&event(4, changed))
    );
}

#[test]
fn leaf_drops_a_field_more() {
    let bare = r#"{"store":"notes_d1","class":"NotesStore","heads":[],"events":[
        {"number":1,"parent":0,"name":"v1.Example","args":{"b":2,"a":"x"},"client":"c1","session":"s1"}]}"#;
    let timed = r#"{"store":"notes_d1","class":"NotesStore","heads":[],"events":[
        {"number":1,"parent":0,"name":"v1.Example","args":{"b":2,"a":"x"},"client":"c1","session":"s1",
         "createdAt":"2026-12-10T09:00:00Z"}]}"#;
    let bare = Document::read(bare.as_bytes()).unwrap();
    let timed = Document::read(timed.as_bytes()).unwrap();
    assert_eq!(bare, timed);
    assert_eq!(leaf(&timed.events[0]), leaf(&bare.events[0]));
    assert_eq!(
        leaf(&timed.events[0]).to_string(),
        "16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138"
    );
}
