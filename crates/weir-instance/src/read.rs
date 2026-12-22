//! The read of a value past the properties that its file lacks: the walk
//! of the value beside the file's schema that leaves them out, and the
//! check of the rest.

use serde_json::{Map, Value};

use crate::check::{build, Refused, Version};

/// Reads `value` as the file that `name`, `v<N>.<Name>`, names among
/// `versions`: leaves out each property that the file's closed object of
/// that place does not name, at any depth, and gives the rest only where
/// [`check`](crate::check) takes it. It refuses what the check refuses of
/// the rest, as the check refuses it
/// (a-reader-ignores-properties-its-pinned-set-lacks).
///
/// The check stays closed: it refuses a value that holds such a property.
/// So a reader of what a store gave calls this, and a writer calls the
/// check, which loses nothing that the writer meant.
pub fn read(versions: &[Version<'_>], name: &str, mut value: Value) -> Result<Value, Refused> {
    let built = build(versions, name)?;
    leave_out(&built.schema, built.shared.as_ref(), &mut value);
    built.hold(name, &value)?;
    Ok(value)
}

/// Leaves out of `value` each property that `schema` lacks, over the forms
/// that a store's schema may use. A place of another form, or a value of
/// another kind than its schema's, stays as it is, for the check to judge.
/// The walk ends, since weir's generator refuses a shared definition that
/// refers to itself.
fn leave_out(schema: &Value, shared: Option<&Value>, value: &mut Value) {
    let Value::Object(keywords) = schema else {
        return;
    };
    if let Some(definition) = keywords
        .get("$ref")
        .and_then(|reference| defined(reference, shared))
    {
        leave_out(definition, shared, value);
    }
    if let Some(member) = keywords
        .get("oneOf")
        .and_then(|members| member_of(members, value))
    {
        leave_out(member, shared, value);
    }
    match value {
        Value::Object(members) => members_left(keywords, shared, members),
        Value::Array(items) => {
            if let Some(schema) = keywords.get("items") {
                for item in items {
                    leave_out(schema, shared, item);
                }
            }
        }
        _ => {}
    }
}

/// Leaves out of the object `members` each property that a closed object's
/// `keywords` do not name, and walks what remains. A map keeps each key.
fn members_left(
    keywords: &Map<String, Value>,
    shared: Option<&Value>,
    members: &mut Map<String, Value>,
) {
    let properties = keywords.get("properties").and_then(Value::as_object);
    match (properties, keywords.get("additionalProperties")) {
        (properties, Some(Value::Bool(false))) => {
            members.retain(|name, _| properties.is_some_and(|named| named.contains_key(name)));
            for (name, schema) in properties.into_iter().flatten() {
                if let Some(member) = members.get_mut(name) {
                    leave_out(schema, shared, member);
                }
            }
        }
        (None, Some(schema)) => {
            for member in members.values_mut() {
                leave_out(schema, shared, member);
            }
        }
        _ => {}
    }
}

/// The definition of the version's `shared.schema.json` that `reference`
/// names, `shared.schema.json#/$defs/<name>` from an event's file and
/// `#/$defs/<name>` from the shared file itself.
fn defined<'a>(reference: &Value, shared: Option<&'a Value>) -> Option<&'a Value> {
    let (_, pointer) = reference.as_str()?.split_once('#')?;
    shared?.pointer(pointer)
}

/// The object of the union `members` whose every fixed text `value` holds.
fn member_of<'a>(members: &'a Value, value: &Value) -> Option<&'a Value> {
    members.as_array()?.iter().find(|member| {
        let Some(properties) = member.get("properties").and_then(Value::as_object) else {
            return false;
        };
        let mut fixed = properties
            .iter()
            .filter_map(|(name, schema)| Some((name, schema.get("const")?)))
            .peekable();
        fixed.peek().is_some() && fixed.all(|(name, text)| value.get(name) == Some(text))
    })
}
