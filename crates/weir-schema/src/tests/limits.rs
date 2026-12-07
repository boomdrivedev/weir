//! A format is one that both ends check, and an integer has a maximum that
//! JavaScript holds exactly, so that each end reads an event alike
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version).

use serde_json::{json, Value};

use super::{accepted, event_with, refused};
use crate::{Refusal, Tree};

const FILE: &str = "v1/NoteWritten.schema.json";

/// A tree whose event gives `field` at `/properties/field`, required.
fn with_field(field: Value) -> Tree {
    Tree::new().file(
        FILE,
        event_with(|schema| {
            schema["properties"]["field"] = field;
            schema["required"] = json!(["text", "field"]);
        }),
    )
}

/// The one refusal of a tree, which must name `FILE` at `/properties/field`
/// and hold each of `words` in its reason.
fn refused_naming(tree: &Tree, words: &[&str]) -> Refusal {
    let refusals = refused(tree);
    let [refusal] = refusals.as_slice() else {
        panic!("not one refusal: {refusals:#?}");
    };
    assert_eq!(refusal.file, FILE, "{refusal:#?}");
    assert_eq!(refusal.pointer, "/properties/field", "{refusal:#?}");
    for word in words {
        assert!(refusal.reason.contains(word), "{refusal:#?}");
    }
    refusal.clone()
}

#[test]
fn a_format_neither_end_checks() {
    let tree = with_field(json!({"type": "string", "format": "email"}));
    refused_naming(&tree, &["`email`", "`date-time`"]);
}

#[test]
fn a_format_on_what_is_no_text() {
    let tree = with_field(json!({"type": "integer", "maximum": 9, "format": "date-time"}));
    refused_naming(&tree, &["`date-time`", "no text"]);
}

#[test]
fn a_date_time() {
    accepted(&with_field(
        json!({"type": "string", "format": "date-time"}),
    ));
    accepted(&with_field(
        json!({"type": ["string", "null"], "format": "date-time"}),
    ));
}

#[test]
fn an_integer_with_no_maximum() {
    for field in [
        json!({"type": "integer", "minimum": 0}),
        json!({"type": ["integer", "null"]}),
        json!({"type": "integer", "exclusiveMaximum": 10}),
    ] {
        refused_naming(&with_field(field), &["no maximum", "9007199254740991"]);
    }
}

#[test]
fn an_integer_past_what_javascript_holds() {
    for maximum in [json!(9_007_199_254_740_992_u64), json!(1e300)] {
        let tree = with_field(json!({"type": "integer", "maximum": maximum}));
        refused_naming(&tree, &["past 9007199254740991"]);
    }
}

#[test]
fn an_integer_javascript_holds() {
    for maximum in [json!(9_007_199_254_740_991_u64), json!(-1), json!(10.5)] {
        accepted(&with_field(json!({"type": "integer", "maximum": maximum})));
    }
    accepted(&with_field(
        json!({"type": ["integer", "null"], "maximum": 100}),
    ));
}

#[test]
fn an_integer_in_a_shared_definition() {
    let tree = Tree::new()
        .file(
            FILE,
            event_with(|schema| {
                schema["properties"]["size"] = json!({"$ref": "shared.schema.json#/$defs/size"});
            }),
        )
        .file(
            "v1/shared.schema.json",
            serde_json::to_vec(&json!({
                "$schema": "https://json-schema.org/draft/2020-12/schema",
                "$defs": {"size": {"type": "integer", "minimum": 0}}
            }))
            .unwrap(),
        );
    let refusals = refused(&tree);
    assert!(
        refusals
            .iter()
            .any(|refusal| refusal.file == "v1/shared.schema.json"
                && refusal.pointer == "/$defs/size"
                && refusal.reason.contains("no maximum")),
        "{refusals:#?}"
    );
}
