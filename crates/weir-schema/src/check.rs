//! A store's schema checked whole: its version folders, its events, their
//! permissions and the JSON Schema each file holds (design 1, 2).

use std::fmt;

use serde_json::Value;

use crate::tree::{Entry, Tree};

/// One way a schema breaks its form: the file, the JSON Pointer of the
/// place in it, and why.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Refusal {
    /// The file or folder, by its path in the schema's folder, or `.` for
    /// the schema's folder itself.
    pub file: String,
    /// The JSON Pointer of the place in the file, empty for the whole of
    /// it.
    pub pointer: String,
    /// Why it is refused.
    pub reason: String,
}

impl Refusal {
    fn new(file: &str, pointer: &str, reason: impl Into<String>) -> Self {
        Self {
            file: file.to_string(),
            pointer: pointer.to_string(),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.pointer.is_empty() {
            write!(f, "{}: {}", self.file, self.reason)
        } else {
            write!(f, "{} at {}: {}", self.file, self.pointer, self.reason)
        }
    }
}

/// A store's schema that keeps its form: its versions, in their order.
#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    /// Each version, from the lowest number.
    pub versions: Vec<Version>,
}

/// One version of a store's schema, the folder `v<N>`.
#[derive(Debug, Clone, PartialEq)]
pub struct Version {
    /// Its number, `N`.
    pub number: u32,
    /// Each event of the version, in name order.
    pub events: Vec<Event>,
    /// The JSON Schema of its `shared.schema.json`, as written, where it
    /// has one.
    pub shared: Option<Value>,
}

/// One event of a version, the file `v<N>/<Name>.schema.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// The number of its version.
    pub version: u32,
    /// Its name in its version, `<Name>`.
    pub name: String,
    /// The one permission it needs, its file's `x-permission`.
    pub permission: String,
    /// Its file's JSON Schema, as written.
    pub schema: Value,
}

impl Event {
    /// The event's name, `v<N>.<Name>`.
    pub fn event_name(&self) -> String {
        format!("v{}.{}", self.version, self.name)
    }
}

/// The file of the definitions a version's events share.
const SHARED: &str = "shared.schema.json";

/// The ending of an event's file.
const EVENT_FILE: &str = ".schema.json";

/// The meta-schema each file names in `$schema`.
const DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Checks a schema's tree whole: every file is read before it answers, and
/// a schema that breaks its form gives every refusal at once, in the order
/// of their files and their places.
pub fn check_schema(tree: &Tree) -> Result<Schema, Vec<Refusal>> {
    let mut refusals = Vec::new();
    let mut versions = Vec::new();
    for (name, entry) in tree.children("") {
        match (version_number(name), entry) {
            (Some(number), Entry::Folder) => {
                versions.push(version(tree, name, number, &mut refusals));
            }
            (Some(_), Entry::File(_)) => refusals.push(Refusal::new(
                name,
                "",
                "is a file, and a version is a folder",
            )),
            (None, _) => refusals.push(Refusal::new(
                name,
                "",
                "is no version: a schema's folder holds only the folders v1, v2 and on, with no leading zero",
            )),
        }
    }
    if versions.is_empty() && refusals.is_empty() {
        refusals.push(Refusal::new(".", "", "holds no version"));
    }
    versions.sort_by_key(|version| version.number);
    if refusals.is_empty() {
        Ok(Schema { versions })
    } else {
        refusals.sort();
        Err(refusals)
    }
}

/// Reads the version `number` from its folder `folder`: an event for each
/// file `<Name>.schema.json`, and at most the shared definitions.
fn version(tree: &Tree, folder: &str, number: u32, refusals: &mut Vec<Refusal>) -> Version {
    let mut events = Vec::new();
    let mut shared = None;
    for (name, entry) in tree.children(folder) {
        let file = format!("{folder}/{name}");
        match entry {
            Entry::File(bytes) if name == SHARED => {
                if let Some(schema) = json(&file, bytes, refusals) {
                    form(&file, &schema, Root::Shared, refusals);
                    shared = Some(schema);
                }
            }
            Entry::File(bytes) if event_stem(name).is_some() => {
                let Some(schema) = json(&file, bytes, refusals) else {
                    continue;
                };
                let permission = permission(&file, &schema, refusals);
                form(&file, &schema, Root::Event, refusals);
                events.push(Event {
                    version: number,
                    name: event_stem(name).unwrap_or_default().to_string(),
                    permission: permission.unwrap_or_default(),
                    schema,
                });
            }
            Entry::File(_) | Entry::Folder => refusals.push(Refusal::new(
                &file,
                "",
                "is named for no event: a version holds `<Name>.schema.json` for each event, \
                 `<Name>` a capital letter then letters and digits, and at most `shared.schema.json`",
            )),
        }
    }
    if events.is_empty() {
        refusals.push(Refusal::new(folder, "", "holds no event"));
    }
    Version {
        number,
        events,
        shared,
    }
}

/// Which file a root is: an event's, or the shared definitions'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Root {
    Event,
    Shared,
}

/// Holds a file to the draft 2020-12 meta-schema, then to the form: it
/// names the draft, an event's root is an object, and every object is
/// closed or a map. A file that fails the meta-schema is given its
/// meta-schema's refusals alone.
fn form(file: &str, schema: &Value, root: Root, refusals: &mut Vec<Refusal>) {
    match schema.get("$schema") {
        Some(Value::String(draft)) if draft.trim_end_matches('#') == DRAFT => {}
        Some(_) => refusals.push(Refusal::new(
            file,
            "/$schema",
            format!("names another draft: each file names draft 2020-12, `{DRAFT}`"),
        )),
        None => refusals.push(Refusal::new(
            file,
            "/$schema",
            format!("names no draft: each file names draft 2020-12, `{DRAFT}`"),
        )),
    }
    let meta = jsonschema::draft202012::meta::validator();
    let mut failed = false;
    for error in meta.iter_errors(schema) {
        failed = true;
        refusals.push(Refusal::new(
            file,
            error.instance_path().as_str(),
            format!("fails the draft 2020-12 meta-schema: {error}"),
        ));
    }
    if failed {
        return;
    }
    if root == Root::Event && schema.get("type") != Some(&Value::String("object".into())) {
        refusals.push(Refusal::new(
            file,
            "",
            "is no object: an event's root gives `type: \"object\"`",
        ));
    }
    walk(file, "", schema, refusals);
}

/// Holds the schema at `pointer`, and each schema beneath it, to the form.
fn walk(file: &str, pointer: &str, schema: &Value, refusals: &mut Vec<Refusal>) {
    let Some(object) = schema.as_object() else {
        return;
    };
    closed(file, pointer, object, refusals);
    for (at, subschema) in subschemas(object) {
        walk(file, &format!("{pointer}{at}"), subschema, refusals);
    }
}

/// Holds an object that a schema describes closed: it names its properties
/// and gives `additionalProperties: false`, or it names no properties and
/// gives `additionalProperties` the schema of each value, as a map.
fn closed(
    file: &str,
    pointer: &str,
    object: &serde_json::Map<String, Value>,
    refusals: &mut Vec<Refusal>,
) {
    let typed = match object.get("type") {
        Some(Value::String(kind)) => kind == "object",
        Some(Value::Array(kinds)) => kinds.iter().any(|kind| kind == "object"),
        _ => false,
    };
    let properties = object.contains_key("properties");
    let additional = object.get("additionalProperties");
    if !typed && !properties && additional.is_none() {
        return;
    }
    let closed = match additional {
        Some(Value::Bool(false)) => true,
        Some(Value::Object(_)) => !properties,
        _ => false,
    };
    if !closed {
        refusals.push(Refusal::new(
            file,
            pointer,
            "is an open object: an object names its properties and gives \
             `additionalProperties: false`, or names no properties and gives \
             `additionalProperties` the schema of each value, as a map",
        ));
    }
}

/// Each schema directly beneath a schema, by the JSON Pointer from it: its
/// properties', its values' and items', its union's and its definitions'.
fn subschemas(object: &serde_json::Map<String, Value>) -> Vec<(String, &Value)> {
    let mut found = Vec::new();
    for keyword in ["properties", "$defs"] {
        if let Some(Value::Object(members)) = object.get(keyword) {
            let mut names: Vec<&String> = members.keys().collect();
            names.sort();
            for name in names {
                found.push((
                    format!("/{}/{}", escape(keyword), escape(name)),
                    &members[name],
                ));
            }
        }
    }
    for keyword in ["additionalProperties", "items"] {
        if let Some(subschema @ Value::Object(_)) = object.get(keyword) {
            found.push((format!("/{keyword}"), subschema));
        }
    }
    if let Some(Value::Array(variants)) = object.get("oneOf") {
        for (index, variant) in variants.iter().enumerate() {
            found.push((format!("/oneOf/{index}"), variant));
        }
    }
    found
}

/// A name as one token of a JSON Pointer.
fn escape(name: &str) -> String {
    name.replace('~', "~0").replace('/', "~1")
}

/// A file's JSON, or its refusal.
fn json(file: &str, bytes: &[u8], refusals: &mut Vec<Refusal>) -> Option<Value> {
    match serde_json::from_slice(bytes) {
        Ok(value) => Some(value),
        Err(error) => {
            refusals.push(Refusal::new(file, "", format!("is not JSON: {error}")));
            None
        }
    }
}

/// The permission an event's file names in `x-permission` at its root:
/// words of lowercase letters, digits and hyphens, each starting with a
/// letter, joined by dots.
fn permission(file: &str, schema: &Value, refusals: &mut Vec<Refusal>) -> Option<String> {
    let root = schema.as_object()?;
    let refuse = |reason: &str| Refusal::new(file, "/x-permission", reason);
    match root.get("x-permission") {
        None => {
            refusals.push(refuse(
                "names no permission: an event's file names the one permission the event needs",
            ));
            None
        }
        Some(Value::String(permission)) if is_permission(permission) => Some(permission.clone()),
        Some(_) => {
            refusals.push(refuse(
                "is no permission: words of lowercase letters, digits and hyphens, each starting with a letter, joined by dots",
            ));
            None
        }
    }
}

fn is_permission(permission: &str) -> bool {
    permission.split('.').all(|word| {
        let mut chars = word.chars();
        chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    })
}

/// The name of the event whose file is `file`, `<Name>.schema.json`: a
/// capital letter, then letters and digits.
fn event_stem(file: &str) -> Option<&str> {
    let stem = file.strip_suffix(EVENT_FILE)?;
    let mut chars = stem.chars();
    (chars.next()?.is_ascii_uppercase() && chars.all(|c| c.is_ascii_alphanumeric())).then_some(stem)
}

/// The number of a version's folder, `v<N>`: a whole number from 1, with no
/// leading zero.
fn version_number(name: &str) -> Option<u32> {
    let digits = name.strip_prefix('v')?;
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}
