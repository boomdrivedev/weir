//! Each version as one document: its events as roots by name, its shared
//! definitions under `$defs`, and its permissions (design 3), or, for a
//! schema of calls, its bodies as roots by name and its shared definitions
//! (design 9).

use serde_json::{Map, Value};

use crate::check::{Form, Schema, Version};
use crate::json;

/// The reference an event's file makes to a shared definition, before its
/// name.
const SHARED_REF: &str = "shared.schema.json#/$defs/";

/// The documents of each version of `schema`, in its order, as JSON with
/// every object's keys in sorted order: what the TypeScript half reads.
///
/// Each document holds `version`, its number; `events`, each event's JSON
/// Schema by its name in the version, its `$schema` and `x-permission`
/// taken out; `$defs`, the shared definitions; and `permissions`, each
/// event's permission by the event's name. Each reference to a shared
/// definition, `shared.schema.json#/$defs/<name>`, is written
/// `#/$defs/<name>`, and each schema's `examples`, the schema's own test
/// data and no part of an event's shape, are taken out.
///
/// A schema of calls' document holds `form`, `"calls"`, and `bodies` in
/// place of `events`, each body's JSON Schema by its name, and no
/// `permissions`.
pub fn documents(schema: &Schema) -> String {
    let documents = schema
        .versions
        .iter()
        .map(|version| document(schema.form, version))
        .collect();
    json::write(&Value::Array(documents))
}

/// The key of a document that holds its roots by name: `events`, or
/// `bodies` for a schema of calls.
pub(crate) fn roots_key(form: Form) -> &'static str {
    match form {
        Form::Store => "events",
        Form::Calls => "bodies",
    }
}

/// The document of one version of a schema of `form`.
pub(crate) fn document(form: Form, version: &Version) -> Value {
    let mut events = Map::new();
    let mut permissions = Map::new();
    for event in &version.events {
        let mut root = event.schema.clone();
        if let Some(root) = root.as_object_mut() {
            root.remove("$schema");
            root.remove("x-permission");
        }
        local(&mut root);
        events.insert(event.name.clone(), root);
        if let Some(permission) = &event.permission {
            permissions.insert(event.event_name(), Value::String(permission.clone()));
        }
    }
    let mut definitions = version
        .shared
        .as_ref()
        .and_then(|shared| shared.get("$defs"))
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    if let Value::Object(members) = &mut definitions {
        members.values_mut().for_each(local);
    }
    let mut document = Map::new();
    document.insert("$defs".into(), definitions);
    document.insert(roots_key(form).into(), Value::Object(events));
    match form {
        Form::Store => {
            document.insert("permissions".into(), Value::Object(permissions));
        }
        Form::Calls => {
            document.insert("form".into(), Value::String("calls".into()));
        }
    }
    document.insert("version".into(), Value::from(version.number));
    Value::Object(document)
}

/// Writes each reference to a shared definition as one to the document's
/// own `$defs`, and takes out each schema's `examples`.
fn local(value: &mut Value) {
    match value {
        Value::Object(members) => {
            members.remove("examples");
            if let Some(Value::String(reference)) = members.get_mut("$ref") {
                if let Some(name) = reference.strip_prefix(SHARED_REF) {
                    *reference = format!("#/$defs/{name}");
                }
            }
            for (key, member) in members.iter_mut() {
                if key != "enum" && key != "const" {
                    local(member);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(local),
        _ => {}
    }
}
