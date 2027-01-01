//! Each inline shape of a version has a type of its own in the Rust, named
//! by its case where another shape would take its name
//! (each-stores-events-have-one-schema-and-one-generator).

use serde_json::{json, Value};

use crate::{rust, Tree};

/// The generated `v1.rs` of a store whose one event `Answered` holds
/// `answer`, by a shared definition `answer`, among `definitions`.
fn module(definitions: &Value) -> Result<syn::File, String> {
    let event = super::event_with(|schema| {
        schema["required"] = json!(["answer"]);
        schema["properties"] = json!({"answer": {"$ref": "shared.schema.json#/$defs/answer"}});
    });
    let shared = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": definitions
    });
    let tree = Tree::new().file("v1/Answered.schema.json", event).file(
        "v1/shared.schema.json",
        serde_json::to_vec(&shared).unwrap(),
    );
    match rust(&super::accepted(&tree)) {
        Ok(files) => Ok(syn::parse_file(&files["v1.rs"]).unwrap()),
        Err(error) => Err(error.to_string()),
    }
}

/// A closed object that requires each of its `properties`.
fn object(properties: &Value) -> Value {
    let required: Vec<&String> = properties.as_object().unwrap().keys().collect();
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": required,
        "properties": properties
    })
}

/// A case of a union: its tag `answer`, which holds `case`, and its `reason`.
fn case(case: &str, reason: &Value) -> Value {
    object(&json!({"answer": {"const": case}, "reason": reason}))
}

/// A list of fixed `words`.
fn list(words: &[&str]) -> Value {
    json!({"type": "string", "enum": words})
}

/// The enum `name` of `file`, or none.
fn found<'a>(file: &'a syn::File, name: &str) -> Option<&'a syn::ItemEnum> {
    file.items.iter().find_map(|item| match item {
        syn::Item::Enum(item) if item.ident == name => Some(item),
        _ => None,
    })
}

/// The variants of the enum `name`.
fn variants(file: &syn::File, name: &str) -> Vec<String> {
    found(file, name)
        .unwrap_or_else(|| panic!("the Rust has no enum `{name}`"))
        .variants
        .iter()
        .map(|variant| variant.ident.to_string())
        .collect()
}

/// The type of the field `reason` of the variant `case` of `Answer`, or
/// of what the variant holds.
fn reason(file: &syn::File, case: &str) -> String {
    let answer = found(file, "Answer").expect("the Rust has the enum `Answer`");
    let variant = answer
        .variants
        .iter()
        .find(|variant| variant.ident == case)
        .unwrap_or_else(|| panic!("`Answer` has no variant `{case}`"));
    let field = match &variant.fields {
        syn::Fields::Named(fields) => fields
            .named
            .iter()
            .find(|field| field.ident.as_ref().is_some_and(|ident| ident == "reason"))
            .expect("the variant holds a field `reason`"),
        syn::Fields::Unnamed(fields) => &fields.unnamed[0],
        syn::Fields::Unit => panic!("`{case}` holds nothing"),
    };
    let ty = &field.ty;
    quote::quote!(#ty).to_string()
}

/// A union of three cases, the first with a field of its own, so that
/// typify tags it by its tag alone.
fn answer(refused: &Value, not_kept: &Value) -> Value {
    json!({"oneOf": [
        object(&json!({"answer": {"const": "kept"}, "queued": {"type": "boolean"}})),
        case("refused", refused),
        case("not_kept", not_kept)
    ]})
}

#[test]
fn two_lists_of_one_field_in_two_cases() {
    let file = module(&json!({
        "answer": answer(&list(&["landed", "ended"]), &list(&["no_agent", "other"]))
    }))
    .unwrap();
    assert_eq!(reason(&file, "Refused"), "AnswerRefusedReason");
    assert_eq!(reason(&file, "NotKept"), "AnswerNotKeptReason");
    assert_eq!(variants(&file, "AnswerRefusedReason"), ["Landed", "Ended"]);
    assert_eq!(variants(&file, "AnswerNotKeptReason"), ["NoAgent", "Other"]);
    assert!(found(&file, "AnswerReason").is_none());
}

/// typify tags a union whose cases hold the tag and one same property by
/// both, and names what the property holds in another way.
#[test]
fn two_lists_of_the_one_field_beside_the_tag() {
    let file = module(&json!({
        "answer": {"oneOf": [
            case("refused", &list(&["landed", "ended"])),
            case("not_kept", &list(&["no_agent", "other"]))
        ]}
    }))
    .unwrap();
    assert_eq!(reason(&file, "Refused"), "AnswerRefusedReason");
    assert_eq!(reason(&file, "NotKept"), "AnswerNotKeptReason");
    assert_eq!(variants(&file, "AnswerRefusedReason"), ["Landed", "Ended"]);
    assert_eq!(variants(&file, "AnswerNotKeptReason"), ["NoAgent", "Other"]);
}

#[test]
fn two_lists_of_the_same_words() {
    let words = list(&["landed", "ended"]);
    let file = module(&json!({"answer": answer(&words, &words)})).unwrap();
    assert_eq!(reason(&file, "Refused"), "AnswerRefusedReason");
    assert_eq!(reason(&file, "NotKept"), "AnswerNotKeptReason");
}

#[test]
fn one_list_that_two_cases_refer_to() {
    let words = json!({"$ref": "#/$defs/why"});
    let file = module(&json!({
        "answer": answer(&words, &words),
        "why": list(&["landed", "ended"])
    }))
    .unwrap();
    assert_eq!(reason(&file, "Refused"), "Why");
    assert_eq!(reason(&file, "NotKept"), "Why");
}

#[test]
fn a_list_in_one_case_alone() {
    let file = module(&json!({
        "answer": answer(&list(&["landed", "ended"]), &json!({"type": "string"}))
    }))
    .unwrap();
    assert_eq!(reason(&file, "Refused"), "AnswerReason");
    assert_eq!(variants(&file, "AnswerReason"), ["Landed", "Ended"]);
}

/// The title of an object names each shape beneath it, too.
#[test]
fn two_lists_beneath_the_field_of_two_cases() {
    let each = |words: &[&str]| object(&json!({"each": {"type": "array", "items": list(words)}}));
    let file = module(&json!({
        "answer": answer(&each(&["landed"]), &each(&["no_agent"]))
    }))
    .unwrap();
    assert_eq!(reason(&file, "Refused"), "AnswerRefusedReason");
    assert_eq!(reason(&file, "NotKept"), "AnswerNotKeptReason");
    assert_eq!(variants(&file, "AnswerRefusedReasonEachItem"), ["Landed"]);
    assert_eq!(variants(&file, "AnswerNotKeptReasonEachItem"), ["NoAgent"]);
}

/// The name that a definition has stays the definition's, and a list of a
/// case that would take it is named by its case.
#[test]
fn a_definition_that_has_the_name_already() {
    let file = module(&json!({
        "answer": answer(&list(&["landed", "ended"]), &json!({"type": "string"})),
        "answer_reason": list(&["no_agent", "other"])
    }))
    .unwrap();
    assert_eq!(reason(&file, "Refused"), "AnswerRefusedReason");
    assert_eq!(variants(&file, "AnswerRefusedReason"), ["Landed", "Ended"]);
    assert_eq!(variants(&file, "AnswerReason"), ["NoAgent", "Other"]);
}

#[test]
fn two_lists_that_no_case_tells_apart() {
    let refused = module(&json!({
        "answer": object(&json!({"reason": list(&["landed", "ended"])})),
        "answer_reason": list(&["no_agent", "other"])
    }))
    .err()
    .expect("the generator refuses the version");
    for named in [
        "v1",
        "`answer` at /properties/reason",
        "`answer_reason`",
        "`AnswerReason`",
    ] {
        assert!(refused.contains(named), "{refused} does not name {named}");
    }
}
