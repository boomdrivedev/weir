//! A store's document read whole, and its heads' origin under its
//! caller's domain.

use super::DOMAIN;
use crate::Document;

#[test]
fn document_with_only_a_whole_log() {
    let text = r#"{"store":"timber_d1","class":"TimberStore",
        "events":[
          {"number":1,"parent":0,"name":"v1.Declared","args":null,"client":"c1","session":"s1"},
          {"number":2,"parent":1,"name":"v1.Declared","args":{"a":1},"client":"c1","session":"s1"}],
        "heads":["example.dev/TimberStore/timber_d1\n2\nAAAA\n\n— x AAAA\n"]}"#;
    let document = Document::read(text.as_bytes()).unwrap();
    assert_eq!(document.store, "timber_d1");
    assert_eq!(document.class, "TimberStore");
    assert_eq!(document.origin(DOMAIN), "example.dev/TimberStore/timber_d1");
    assert_eq!(document.events.len(), 2);
    assert_eq!(document.heads.len(), 1);
    assert!(document.before.is_empty());
    assert!(document.consistency.is_empty());
    assert!(document.included.is_empty());
    let written = serde_json::to_value(&document).unwrap();
    assert!(written.get("before").is_none(), "{written}");
}

#[test]
fn document_with_a_member_of_no_form() {
    let text = r#"{"store":"timber_d1","class":"TimberStore","events":[],"heads":[],
        "tree":[]}"#;
    let why = Document::read(text.as_bytes()).unwrap_err();
    assert!(why.contains("`tree`"), "{why}");
    for lacking in [
        r#"{"class":"TimberStore","events":[],"heads":[]}"#,
        r#"{"store":"timber_d1","events":[],"heads":[]}"#,
        r#"{"store":"timber_d1","class":"TimberStore","heads":[]}"#,
        "no JSON",
    ] {
        assert!(Document::read(lacking.as_bytes()).is_err(), "{lacking}");
    }
    let short = r#"{"store":"timber_d1","class":"TimberStore","events":[],"heads":[],
        "before":["AB"]}"#;
    let why = Document::read(short.as_bytes()).unwrap_err();
    assert!(why.contains("`AB`"), "{why}");
}
