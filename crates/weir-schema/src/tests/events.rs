//! Each event is one file of its version
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

use super::{accepted, event, names, refused};
use crate::Tree;

#[test]
fn an_events_name() {
    let tree = Tree::new().file("v1/NoteWritten.schema.json", event("note.write"));
    let schema = accepted(&tree);
    let events: Vec<String> = schema.versions[0]
        .events
        .iter()
        .map(|event| event.event_name())
        .collect();
    assert_eq!(events, ["v1.NoteWritten"]);
}

#[test]
fn a_file_named_for_no_event() {
    let tree = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v1/noteWritten.schema.json", event("note.write"));
    let refusals = refused(&tree);
    assert!(
        names(&refusals, "v1/noteWritten.schema.json", ""),
        "{refusals:#?}"
    );
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
}

#[test]
fn a_name_of_letters_and_digits_alone() {
    for file in [
        "Note-Written.schema.json",
        "Note.json",
        "NoteWritten.schema.yaml",
    ] {
        let tree = Tree::new()
            .file("v1/NoteWritten.schema.json", event("note.write"))
            .file(&format!("v1/{file}"), event("note.write"));
        assert!(names(&refused(&tree), &format!("v1/{file}"), ""), "{file}");
    }
}

#[test]
fn a_folder_in_a_version() {
    let tree = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v1/more/NoteArchived.schema.json", event("note.archive"));
    assert!(names(&refused(&tree), "v1/more", ""));
}

#[test]
fn a_version_with_shared_definitions_alone() {
    let tree = Tree::new()
        .file("v1/NoteWritten.schema.json", event("note.write"))
        .file("v2/shared.schema.json", "{}");
    let refusals = refused(&tree);
    assert!(names(&refusals, "v2", ""), "{refusals:#?}");
    assert!(
        refusals
            .iter()
            .any(|refusal| refusal.reason.contains("holds no event")),
        "{refusals:#?}"
    );
}

#[test]
fn an_event_named_as_an_import() {
    for file in ["Events.schema.json", "Schema.schema.json"] {
        let tree = Tree::new()
            .file("v1/NoteWritten.schema.json", event("note.write"))
            .file(&format!("v1/{file}"), event("note.write"));
        assert!(names(&refused(&tree), &format!("v1/{file}"), ""), "{file}");
    }
}
