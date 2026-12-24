//! A store's newest copy of a weir record is held to weir's one definition,
//! by its shape
//! (each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition).
//! Each copy is built from weir's own definitions.

use serde_json::{json, Value};

use super::{accepted, event, event_with, names, refused};
use crate::{check_schema, Form, Refusal, Tree};

const V4: &str = "v4/Delivery.schema.json";
const V5: &str = "v5/Delivery.schema.json";
const DELIVERY: &str = "weir-delivery/3";

/// weir's definition of `format`, with a permission: the plainest copy.
fn copy_of(format: &str) -> Value {
    let mut copy = weir_delivery::DEFINITIONS
        .iter()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .find(|definition| definition["properties"]["format"]["const"] == format)
        .unwrap();
    copy["x-permission"] = json!("note.write");
    copy
}

/// A copy of a delivery's definition but for what `change` does to it.
fn delivery_with(change: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut copy = copy_of(DELIVERY);
    change(&mut copy);
    bytes(&copy)
}

fn bytes(schema: &Value) -> Vec<u8> {
    serde_json::to_vec(schema).unwrap()
}

/// A copy of a delivery's definition that limits its message.
fn limited() -> Vec<u8> {
    delivery_with(|copy| copy["properties"]["message"]["maxLength"] = json!(12000))
}

/// A version's shared definitions.
fn shared(definitions: Value) -> Vec<u8> {
    bytes(&json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": definitions
    }))
}

/// Holds that `refusals` is the one at `pointer` of `file`, and that its
/// words hold each of `words`.
fn one(refusals: &[Refusal], file: &str, pointer: &str, words: &[&str]) {
    let [refusal] = refusals else {
        panic!("{refusals:#?}");
    };
    assert_eq!(
        (refusal.file.as_str(), refusal.pointer.as_str()),
        (file, pointer)
    );
    for word in words {
        assert!(refusal.reason.contains(word), "{word}: {refusal}");
    }
}

#[test]
fn a_copy_of_weirs_definition() {
    let weirs = copy_of(DELIVERY);
    let key = weirs["properties"]["key"].clone();
    let reader = weirs["properties"]["readers"]["items"].clone();
    let copy = delivery_with(|copy| {
        copy["properties"]["key"] = json!({"$ref": "shared.schema.json#/$defs/key"});
        copy["properties"]["readers"]["items"] =
            json!({"$ref": "shared.schema.json#/$defs/reader", "description": "Its reader."});
    });
    // The reader is read through a definition that refers to another.
    let definitions = json!({"key": key, "reader": {"$ref": "#/$defs/line"}, "line": reader});
    accepted(
        &Tree::new()
            .file(V4, copy)
            .file("v4/shared.schema.json", shared(definitions)),
    );
}

#[test]
fn a_copy_that_limits_the_message() {
    let refusals = refused(&Tree::new().file(V4, limited()));
    one(
        &refusals,
        V4,
        "/properties/message",
        &[DELIVERY, "`maxLength` 12000", "weir's gives none"],
    );
}

#[test]
fn a_copy_that_lacks_a_limit() {
    let copy = delivery_with(|copy| {
        copy["properties"]["key"] = json!({"$ref": "shared.schema.json#/$defs/key"});
    });
    let tree = Tree::new().file(V4, copy).file(
        "v4/shared.schema.json",
        shared(json!({"key": {"type": "string"}})),
    );
    one(
        &refused(&tree),
        V4,
        "/properties/key",
        &[DELIVERY, "`pattern`", "the copy gives none"],
    );
}

#[test]
fn a_limit_of_another_value() {
    let copy = delivery_with(|copy| copy["properties"]["readers"]["minItems"] = json!(2));
    one(
        &refused(&Tree::new().file(V4, copy)),
        V4,
        "/properties/readers",
        &[DELIVERY, "`minItems` 2", "weir's 1"],
    );
    let copy = delivery_with(|copy| copy["properties"]["readers"]["items"]["maxLength"] = json!(9));
    one(
        &refused(&Tree::new().file(V4, copy)),
        V4,
        "/properties/readers/items",
        &[DELIVERY, "`maxLength` 9"],
    );
}

#[test]
fn a_field_that_weirs_definition_lacks() {
    let copy = delivery_with(|copy| copy["properties"]["note"] = json!({"type": "string"}));
    one(
        &refused(&Tree::new().file(V4, copy)),
        V4,
        "/properties/note",
        &[DELIVERY, "`note`", "weir's does not"],
    );
}

#[test]
fn a_field_that_the_copy_lacks() {
    let copy = delivery_with(|copy| {
        copy["properties"].as_object_mut().unwrap().remove("key");
        copy["required"]
            .as_array_mut()
            .unwrap()
            .retain(|name| name != "key");
    });
    let refusals = refused(&Tree::new().file(V4, copy));
    assert_eq!(refusals.len(), 2, "{refusals:#?}");
    assert!(names(&refusals, V4, "/properties/key"), "{refusals:#?}");
    assert!(names(&refusals, V4, ""), "{refusals:#?}");
    assert!(refusals[0].reason.contains("`required`"), "{refusals:#?}");
}

#[test]
fn an_older_copy_that_a_later_version_replaces() {
    accepted(
        &Tree::new()
            .file(V4, limited())
            .file(V5, delivery_with(|_| {})),
    );
}

#[test]
fn a_newer_copy_that_differs() {
    let tree = Tree::new()
        .file(V4, delivery_with(|_| {}))
        .file(V5, limited());
    one(&refused(&tree), V5, "/properties/message", &[DELIVERY]);
}

#[test]
fn the_newest_version_is_the_highest_number() {
    let tree = Tree::new()
        .file("v9/Delivery.schema.json", limited())
        .file("v10/Delivery.schema.json", delivery_with(|_| {}));
    accepted(&tree);
}

#[test]
fn a_copy_that_no_later_version_replaces() {
    let tree = Tree::new()
        .file(V4, limited())
        .file("v5/NoteWritten.schema.json", event("note.write"));
    one(&refused(&tree), V4, "/properties/message", &[DELIVERY]);
}

#[test]
fn an_event_of_no_weir_format() {
    for format in [
        "notes-note/1",
        "weir-delivery",
        "weir-delivery/03",
        "weir-delivery/",
        "weir-/3",
        "weir-Delivery/3",
        "a weir-delivery/3",
    ] {
        let copy = event_with(|schema| {
            schema["properties"]["format"] = json!({"type": "string", "const": format});
        });
        accepted(&Tree::new().file("v1/NoteWritten.schema.json", copy));
    }
}

#[test]
fn a_body_of_a_schema_of_calls() {
    let mut body: Value = serde_json::from_slice(&limited()).unwrap();
    body.as_object_mut().unwrap().remove("x-permission");
    let tree = Tree::new().file(V4, bytes(&body));
    assert!(check_schema(&tree, Form::Calls).is_ok());
}

#[test]
fn the_stores_own_notes_and_permission() {
    let copy = delivery_with(|copy| {
        copy["title"] = json!("A delivery");
        copy["description"] = json!("The store's own words.");
        copy["examples"] = json!([{"format": DELIVERY}]);
        copy["x-permission"] = json!("note.write");
        copy["properties"]["message"]["$comment"] = json!("The store's own words.");
    });
    accepted(&Tree::new().file(V4, copy));
}

#[test]
fn the_stores_own_mark() {
    let copy = delivery_with(|copy| copy["x-skippable"] = json!(true));
    let schema = accepted(&Tree::new().file(V4, copy));
    assert!(schema.versions[0].events[0].skippable);
}

#[test]
fn a_definition_given_in_place() {
    let copy = delivery_with(|_| {});
    let given: Value = serde_json::from_slice(&copy).unwrap();
    assert_eq!(given["properties"]["key"].get("$ref"), None);
    accepted(&Tree::new().file(V4, copy));
}

#[test]
fn required_in_another_order() {
    let copy = delivery_with(|copy| copy["required"].as_array_mut().unwrap().reverse());
    accepted(&Tree::new().file(V4, copy));
}

#[test]
fn a_reference_beside_a_limit() {
    let message = copy_of(DELIVERY)["properties"]["message"].clone();
    let copy = delivery_with(|copy| {
        copy["properties"]["message"] =
            json!({"$ref": "shared.schema.json#/$defs/words", "maxLength": 12000});
    });
    let tree = Tree::new()
        .file(V4, copy)
        .file("v4/shared.schema.json", shared(json!({"words": message})));
    let refusals = refused(&tree);
    assert!(
        refusals.iter().all(|refusal| refusal.file == V4
            && refusal.pointer == "/properties/message"
            && refusal.reason.contains(DELIVERY)),
        "{refusals:#?}"
    );
    for keyword in ["`$ref`", "`maxLength`"] {
        assert!(
            refusals
                .iter()
                .any(|refusal| refusal.reason.contains(keyword)),
            "{keyword}: {refusals:#?}"
        );
    }
}

#[test]
fn a_major_that_weir_does_not_define() {
    let copy =
        delivery_with(|copy| copy["properties"]["format"]["const"] = json!("weir-delivery/9"));
    one(
        &refused(&Tree::new().file(V4, copy)),
        V4,
        "/properties/format",
        &["`weir-delivery/9`", "does not define"],
    );
}

#[test]
fn a_refusal_of_the_form_and_a_copy_that_differs() {
    let nameless = event_with(|schema| {
        schema.as_object_mut().unwrap().remove("x-permission");
    });
    let tree = Tree::new()
        .file("v1/NoteWritten.schema.json", nameless)
        .file("v2/Delivery.schema.json", limited());
    let refusals = refused(&tree);
    assert_eq!(refusals.len(), 2, "{refusals:#?}");
    assert!(
        names(&refusals, "v1/NoteWritten.schema.json", "/x-permission"),
        "{refusals:#?}"
    );
    assert!(
        names(&refusals, "v2/Delivery.schema.json", "/properties/message"),
        "{refusals:#?}"
    );
}

#[test]
fn a_copy_in_a_version_that_breaks_the_form() {
    let copy = delivery_with(|copy| {
        copy["properties"]["key"] = json!({"$ref": "shared.schema.json#/$defs/missing"});
        copy["properties"]["message"]["maxLength"] = json!(12000);
    });
    let tree = Tree::new().file(V4, copy).file(
        "v4/shared.schema.json",
        shared(json!({"key": {"type": "string"}})),
    );
    one(&refused(&tree), V4, "/properties/key/$ref", &["`missing`"]);
}

#[test]
fn a_store_can_hold_each_definition() {
    for (format, name) in [
        ("weir-delivery/3", "Delivery"),
        ("weir-handover/1", "Handover"),
        ("weir-confirmation/3", "Confirmation"),
        ("weir-known/1", "Known"),
    ] {
        let tree = Tree::new().file(&format!("v1/{name}.schema.json"), bytes(&copy_of(format)));
        let schema = accepted(&tree);
        assert_eq!(
            schema.versions[0].events[0].event_name(),
            format!("v1.{name}")
        );
    }
}
