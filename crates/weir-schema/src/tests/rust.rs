//! The Rust holds one module for each version
//! (each-stores-events-have-one-schema-and-one-generator), and a version's
//! mark changes none of it
//! (weir-schema-reads-a-published-schemas-marks-and-writes-nothing-from-them).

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

#[test]
fn a_limit_changed_alone() {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    super::notes::copy(&super::notes::fixtures().join("schema"), &schema);
    let file = schema.join("v1/NoteWritten.schema.json");
    let text = std::fs::read_to_string(&file).unwrap();
    let changed = text.replace(
        r#""title": { "type": ["string", "null"], "maxLength": 200 }"#,
        r#""title": { "type": ["string", "null"], "maxLength": 300 }"#,
    );
    assert_ne!(changed, text, "the test schema's title has another limit");
    std::fs::write(&file, changed).unwrap();
    let rust = super::notes::fixtures().join("rust");
    let outputs = crate::Outputs {
        form: crate::Form::Store,
        rust: Some(&rust),
        typescript: None,
    };
    let differences = crate::check(&schema, &outputs).unwrap();
    let named: Vec<(String, crate::How)> = differences
        .iter()
        .map(|difference| {
            let name = difference.path.file_name().unwrap().to_string_lossy();
            (name.into_owned(), difference.how)
        })
        .collect();
    assert_eq!(named, [("v1.rs".to_string(), crate::How::Differs)]);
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
