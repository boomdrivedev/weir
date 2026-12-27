//! The walk of a value beside its file's schema that finds each property
//! that the file lacks, for a reader, which leaves them out, and for a
//! writer, which is refused for them.

use serde_json::{Map, Value};

use crate::check::{checker, Checker, Refused, Version};

/// Reads `value` as the file that `name`, `v<N>.<Name>`, names among
/// `versions`: leaves out each property that the file's closed object of
/// that place does not name, at any depth, and gives the rest only where
/// [`check`](crate::check) takes it. It refuses what the check refuses of
/// the rest, as the check refuses it
/// (a-reader-ignores-properties-its-pinned-set-lacks).
///
/// A reader of what a store gave calls this. A writer calls [`write`], which
/// loses nothing that the writer meant. It builds a checker for this one
/// value; a reader of many values of a name holds its [`Checker`].
pub fn read(versions: &[Version<'_>], name: &str, value: Value) -> Result<Value, Refused> {
    checker(versions, name)?.read(value)
}

/// Holds what a writer means to write to the file that `name`,
/// `v<N>.<Name>`, names among `versions`. It refuses a value that holds a
/// property that the file's closed object of that place does not name, at any
/// depth, with the place of each ([`Refused::Lacking`]), and then what
/// [`check`](crate::check) refuses, as the check refuses it. It writes
/// nothing. It builds a checker for this one value; a writer of many values
/// of a name holds its [`Checker`].
pub fn write(versions: &[Version<'_>], name: &str, value: &Value) -> Result<(), Refused> {
    checker(versions, name)?.write(value)
}

impl Checker {
    /// Reads `value` as the file gives it, as [`read`](crate::read) does:
    /// without each property that the file lacks, and only where the file
    /// takes the rest (a-reader-ignores-properties-its-pinned-set-lacks).
    pub fn read(&self, mut value: Value) -> Result<Value, Refused> {
        self.leave_out(&mut value, &mut Lacking::default());
        self.check(&value)?;
        Ok(value)
    }

    /// Holds what a writer means to write to the file, as
    /// [`write`](crate::write) does: it refuses each property that the file
    /// lacks, and then what the check refuses.
    pub fn write(&self, value: &Value) -> Result<(), Refused> {
        let mut lacking = Lacking::default();
        self.leave_out(&mut value.clone(), &mut lacking);
        let mut fields = lacking.found;
        if fields.is_empty() {
            return self.check(value);
        }
        fields.sort();
        fields.dedup();
        Err(Refused::Lacking {
            name: self.name.clone(),
            fields,
        })
    }

    /// Leaves out of `value` each property that the file lacks, and gives
    /// the place of each to `lacking`.
    fn leave_out(&self, value: &mut Value, lacking: &mut Lacking) {
        leave_out(&self.schema, self.shared.as_ref(), value, lacking);
    }
}

/// The properties that a walk left out, each by its JSON Pointer.
#[derive(Default)]
struct Lacking {
    /// Where the walk stands.
    at: String,
    /// Whether it stands inside a name that no refusal repeats, so that the
    /// object that holds the name stands for all within it.
    hidden: bool,
    /// The pointer of each property that it left out.
    found: Vec<String>,
}

impl Lacking {
    /// Walks on at `name`, a property or a place of a list. A name that holds
    /// a secret or a path of the computer stays out of the pointer, and so
    /// does all that is within it.
    fn within(&mut self, name: &str, walk: impl FnOnce(&mut Lacking)) {
        let (back, hidden) = (self.at.len(), self.hidden);
        self.hidden |= weir_words::find(name).is_some();
        if !self.hidden {
            self.at.push('/');
            self.at
                .push_str(&name.replace('~', "~0").replace('/', "~1"));
        }
        walk(self);
        self.at.truncate(back);
        self.hidden = hidden;
    }
}

/// Leaves out of `value` each property that `schema` lacks, over the forms
/// that a store's schema may use, and gives the place of each to `lacking`. A
/// place of another form, or a value of another kind than its schema's, stays
/// as it is, for the check to judge. The walk ends, since weir's generator
/// refuses a shared definition that refers to itself.
fn leave_out(schema: &Value, shared: Option<&Value>, value: &mut Value, lacking: &mut Lacking) {
    let Value::Object(keywords) = schema else {
        return;
    };
    if let Some(definition) = keywords
        .get("$ref")
        .and_then(|reference| defined(reference, shared))
    {
        leave_out(definition, shared, value, lacking);
    }
    if let Some(member) = keywords
        .get("oneOf")
        .and_then(|members| member_of(members, value))
    {
        leave_out(member, shared, value, lacking);
    }
    match value {
        Value::Object(members) => members_left(keywords, shared, members, lacking),
        Value::Array(items) => {
            if let Some(schema) = keywords.get("items") {
                for (at, item) in items.iter_mut().enumerate() {
                    lacking.within(&at.to_string(), |lacking| {
                        leave_out(schema, shared, item, lacking);
                    });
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
    lacking: &mut Lacking,
) {
    let properties = keywords.get("properties").and_then(Value::as_object);
    match (properties, keywords.get("additionalProperties")) {
        (properties, Some(Value::Bool(false))) => {
            members.retain(|name, _| {
                let named = properties.is_some_and(|named| named.contains_key(name));
                if !named {
                    lacking.within(name, |lacking| lacking.found.push(lacking.at.clone()));
                }
                named
            });
            for (name, schema) in properties.into_iter().flatten() {
                if let Some(member) = members.get_mut(name) {
                    lacking.within(name, |lacking| leave_out(schema, shared, member, lacking));
                }
            }
        }
        (None, Some(schema)) => {
            for (name, member) in members.iter_mut() {
                lacking.within(name, |lacking| leave_out(schema, shared, member, lacking));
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
