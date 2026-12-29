//! The Rust holds one module for each version
//! (each-stores-events-have-one-schema-and-one-generator), a version's
//! mark changes none of it
//! (weir-schema-reads-a-published-schemas-marks-and-writes-nothing-from-them),
//! and it lists the events marked skippable
//! (each-event-is-critical-unless-its-schema-marks-it-skippable).

use super::notes::notes;
use crate::rust;

#[test]
fn rust_holds_one_module_for_each_version() {
    let files = rust(&notes()).unwrap();
    let names: Vec<&String> = files.keys().collect();
    assert_eq!(names, ["mod.rs", "v1.rs", "v2.rs"]);
    let declared: Vec<&str> = files["mod.rs"]
        .lines()
        .filter(|line| line.starts_with("pub mod "))
        .collect();
    assert_eq!(declared, ["pub mod v1;", "pub mod v2;"]);
}

#[test]
fn the_rust_is_the_committed_one() {
    let folder = super::notes::fixtures().join("rust");
    for (name, written) in rust(&notes()).unwrap() {
        super::notes::committed(&folder.join(name), &written);
    }
}

#[test]
fn each_rust_file_begins_with_its_comment() {
    let files = rust(&notes()).unwrap();
    assert!(files["v1.rs"].starts_with(
        "// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.\n"
    ));
    assert!(files["mod.rs"].starts_with(
        "// Written by `weir schema gen` from versions 1 and 2 of the store's schema. Do not edit it by hand.\n"
    ));
}

/// Each file of the committed Rust that the check names, and how it
/// differs, once `from` is written as `to` in the test schema's
/// `v1/NoteWritten.schema.json`.
fn named_once_changed(from: &str, to: &str) -> Vec<(String, crate::How)> {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    super::notes::copy(&super::notes::fixtures().join("schema"), &schema);
    let file = schema.join("v1/NoteWritten.schema.json");
    let text = std::fs::read_to_string(&file).unwrap();
    let changed = text.replace(from, to);
    assert_ne!(changed, text, "the test schema holds no {from}");
    std::fs::write(&file, changed).unwrap();
    let rust = super::notes::fixtures().join("rust");
    let outputs = crate::Outputs {
        form: crate::Form::Store,
        rust: Some(&rust),
        typescript: None,
    };
    crate::check(&schema, &outputs)
        .unwrap()
        .iter()
        .map(|difference| {
            let name = difference.path.file_name().unwrap().to_string_lossy();
            (name.into_owned(), difference.how)
        })
        .collect()
}

#[test]
fn a_limit_changed_alone() {
    let named = named_once_changed(
        r#""title": { "type": ["string", "null"], "maxLength": 200 }"#,
        r#""title": { "type": ["string", "null"], "maxLength": 300 }"#,
    );
    assert_eq!(named, [("v1.rs".to_string(), crate::How::Differs)]);
}

#[test]
fn a_mark_put_on_alone() {
    let named = named_once_changed(
        r#""x-permission": "note.write","#,
        r#""x-permission": "note.write", "x-skippable": true,"#,
    );
    assert_eq!(
        named,
        [
            ("mod.rs".to_string(), crate::How::Differs),
            ("v1.rs".to_string(), crate::How::Differs)
        ]
    );
}

#[test]
fn no_event_marked() {
    let tree = crate::Tree::new().file("v1/NoteWritten.schema.json", super::event("note.write"));
    let files = rust(&super::accepted(&tree)).unwrap();
    assert!(
        files["mod.rs"].contains("pub const SKIPPABLE: &[&str] = &[];"),
        "{}",
        files["mod.rs"]
    );
}

#[test]
fn a_version_added() {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    super::notes::copy(&super::notes::fixtures().join("schema"), &schema);
    super::notes::copy(&schema.join("v2"), &schema.join("v3"));
    let tree = crate::read_schema(&schema).unwrap();
    let schema = crate::check_schema(&tree, crate::Form::Store).unwrap();
    let files = rust(&schema).unwrap();
    let file = syn::parse_file(&files["mod.rs"]).unwrap();
    let variants: Vec<String> = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Enum(item) if item.ident == "Event" => Some(item),
            _ => None,
        })
        .expect("mod.rs declares Event")
        .variants
        .iter()
        .map(|variant| variant.ident.to_string())
        .collect();
    assert_eq!(
        variants,
        [
            "NoteArchived",
            "NoteWritten",
            "V2NoteWritten",
            "V3NoteWritten"
        ]
    );
}

#[test]
fn one_schema_three_sets_of_marks() {
    let scratch = tempfile::tempdir().unwrap();
    let marks = [
        None,
        Some(r#"[{"version": 1, "mark": "beta"}, {"version": 2, "mark": "beta"}]"#),
        Some(r#"[{"version": 1, "mark": "stable"}, {"version": 2, "mark": "stable"}]"#),
    ];
    let written: Vec<(crate::Files, String)> = marks
        .iter()
        .enumerate()
        .map(|(index, marks)| {
            let schema = scratch.path().join(index.to_string());
            super::notes::copy(&super::notes::fixtures().join("schema"), &schema);
            if let Some(marks) = marks {
                std::fs::write(schema.join("marks.json"), marks).unwrap();
            }
            let tree = crate::read_schema(&schema).unwrap();
            let schema = crate::check_schema(&tree, crate::Form::Store).unwrap();
            (rust(&schema).unwrap(), crate::documents(&schema))
        })
        .collect();
    assert_eq!(written[1], written[0], "each version marked beta");
    assert_eq!(written[2], written[0], "each version marked stable");
}

#[test]
fn no_static_in_the_generated_rust() {
    for schema in [notes(), super::greetings::greetings()] {
        for (name, text) in rust(&schema).unwrap() {
            // The words of the Rust, with each lifetime `'static` and each
            // text left out.
            let mut words = Vec::new();
            idents(text.parse().unwrap(), &mut words);
            assert!(!words.is_empty(), "{name} holds no word");
            for keeps in ["static", "OnceLock", "LazyLock", "thread_local"] {
                assert!(
                    !words.iter().any(|word| word == keeps),
                    "{name} holds `{keeps}`"
                );
            }
        }
    }
}

/// Puts each word of `tokens` into `words`, but those of a lifetime.
fn idents(tokens: proc_macro2::TokenStream, words: &mut Vec<String>) {
    let mut lifetime = false;
    for token in tokens {
        match &token {
            proc_macro2::TokenTree::Ident(word) if !lifetime => words.push(word.to_string()),
            proc_macro2::TokenTree::Group(group) => idents(group.stream(), words),
            _ => {}
        }
        lifetime =
            matches!(&token, proc_macro2::TokenTree::Punct(punct) if punct.as_char() == '\'');
    }
}

#[test]
fn only_a_stores_rust_builds_a_checker() {
    let store = &rust(&notes()).unwrap()["mod.rs"];
    let calls = &rust(&super::greetings::greetings()).unwrap()["mod.rs"];
    for call in [
        "pub fn checker(",
        "pub fn read_by(",
        "pub fn write_by(",
        "pub fn check_by(",
        "pub fn input_by(",
    ] {
        assert!(store.contains(call), "a store's Rust has no `{call}`");
        assert!(!calls.contains(call), "the Rust of calls has `{call}`");
    }
}

/// The generated `v1.rs`, its spaces and its commas taken out, of a store
/// whose one event `Written` holds `by`, a union of `objects`.
fn with_union(objects: &serde_json::Value) -> String {
    let event = super::event_with(|schema| {
        schema["required"] = serde_json::json!(["by"]);
        schema["properties"] = serde_json::json!({"by": {"oneOf": objects}});
    });
    let tree = crate::Tree::new().file("v1/Written.schema.json", event);
    rust(&super::accepted(&tree)).unwrap()["v1.rs"]
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ',')
        .collect()
}

/// An object of a union: its tag `is`, which holds `kind`, and each of
/// `fields`, a text.
fn kind(kind: &str, fields: &[&str]) -> serde_json::Value {
    let mut properties = serde_json::json!({"is": {"const": kind}});
    let mut required = vec!["is"];
    for field in fields {
        properties[*field] = serde_json::json!({"type": "string"});
        required.push(field);
    }
    serde_json::json!({
        "type": "object",
        "additionalProperties": false,
        "required": required,
        "properties": properties
    })
}

/// typify writes the first union tagged by its tag and its one other
/// property, and the second by its tag alone.
#[test]
fn an_object_of_a_union_that_holds_its_tag_alone() {
    let text = "<::std::string::Stringas::livestore_schema::SchemaType>::schema()";
    let tag = |kind: &str| format!(r#"("is"::livestore_schema::value_schema::literal("{kind}"))"#);
    let object = |held: &str| format!("::livestore_schema::value_schema::struct_([{held}])");
    let cloud = object(&tag("cloud"));

    let one = with_union(&serde_json::json!([
        kind("cloud", &[]),
        kind("host", &["host"])
    ]));
    let host = object(&format!(r#"{}("host"{text})"#, tag("host")));
    assert!(one.contains(&format!("union([{cloud}{host}])")), "{one}");

    let two = with_union(&serde_json::json!([
        kind("cloud", &[]),
        kind("host", &["host", "name"])
    ]));
    let host = object(&format!(r#"{}("host"{text})("name"{text})"#, tag("host")));
    assert!(two.contains(&format!("union([{cloud}{host}])")), "{two}");
}
