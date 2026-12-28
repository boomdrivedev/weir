//! A store's schema, or a schema of calls, checked whole: its version
//! folders, its events or bodies, an event's permission and its skippable
//! mark, and the JSON Schema each file holds.

use std::fmt;

use serde_json::Value;

use crate::marks::{marks, Mark, MARKS};
use crate::records;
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
    pub(crate) fn new(file: &str, pointer: &str, reason: impl Into<String>) -> Self {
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

/// Which schema a folder holds: a store's, whose files are events that each
/// name a permission and can be marked skippable, or a schema of calls,
/// whose files are the bodies of a tool's calls and hold neither. A schema
/// of calls is read by every rule of a store's schema but those two
/// (each-stores-events-have-one-schema-and-one-generator,
/// each-event-is-critical-unless-its-schema-marks-it-skippable).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Form {
    /// A store's schema: each file of a version is an event.
    #[default]
    Store,
    /// A schema of calls: each file of a version is a body.
    Calls,
}

impl Form {
    /// What one file of a version is, in words: an event or a body.
    pub(crate) fn noun(self) -> &'static str {
        match self {
            Form::Store => "event",
            Form::Calls => "body",
        }
    }
}

/// A schema that keeps its form: its versions, in their order.
#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    /// Which schema it is.
    pub form: Form,
    /// Each version, from the lowest number.
    pub versions: Vec<Version>,
}

/// One version of a schema, the folder `v<N>`.
#[derive(Debug, Clone, PartialEq)]
pub struct Version {
    /// Its number, `N`.
    pub number: u32,
    /// Each event of the version, or each body of a schema of calls, in
    /// name order.
    pub events: Vec<Event>,
    /// The JSON Schema of its `shared.schema.json`, as written, where it
    /// has one.
    pub shared: Option<Value>,
    /// The text of its `shared.schema.json`, as the folder holds it, where
    /// it has one: what the generated Rust's check reads.
    pub shared_text: Option<String>,
    /// Its mark, beta or stable, where the schema's folder holds
    /// `marks.json`: its entry's. None where the folder holds no marks. No
    /// output of the generator reads it.
    pub mark: Option<Mark>,
}

/// One event of a version, or one body of a schema of calls, the file
/// `v<N>/<Name>.schema.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// The number of its version.
    pub version: u32,
    /// Its name in its version, `<Name>`.
    pub name: String,
    /// The one permission an event needs, its file's `x-permission`, and
    /// none for a body.
    pub permission: Option<String>,
    /// Whether its file marks it skippable, by `x-skippable: true`: a
    /// reader that does not know the event may pass over it. An event with
    /// no mark is critical, and such a reader stops at it
    /// (each-event-is-critical-unless-its-schema-marks-it-skippable). A
    /// body holds no mark.
    pub skippable: bool,
    /// Its file's JSON Schema, as written.
    pub schema: Value,
    /// Its file's text, as the folder holds it: what the generated Rust's
    /// check reads.
    pub text: String,
}

impl Event {
    /// The event's name, `v<N>.<Name>`.
    pub fn event_name(&self) -> String {
        format!("v{}.{}", self.version, self.name)
    }
}

/// The file of the definitions a version's events share.
pub(crate) const SHARED: &str = "shared.schema.json";

/// The ending of an event's or a body's file.
pub(crate) const EVENT_FILE: &str = ".schema.json";

/// The names the generated TypeScript takes for its imports, `Events` and
/// `Schema`, which no event, body or definition takes.
const IMPORTED: [&str; 2] = ["Events", "Schema"];

/// The meta-schema each file names in `$schema`.
const DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";

/// The keywords both sides write: the structure, the limits and the notes.
const KEYWORDS: [&str; 24] = [
    "$schema",
    "$ref",
    "type",
    "properties",
    "required",
    "additionalProperties",
    "items",
    "enum",
    "const",
    "oneOf",
    "pattern",
    "format",
    "minLength",
    "maxLength",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "exclusiveMaximum",
    "minItems",
    "maxItems",
    "title",
    "description",
    "$comment",
    "examples",
];

/// The kinds of value a `type` names, beside `null`.
const KINDS: [&str; 6] = ["string", "integer", "number", "boolean", "object", "array"];

/// The formats both ends check: each end's check of an event against its
/// version, its formats checked, and the check the generated TypeScript
/// carries.
const FORMATS: [&str; 1] = ["date-time"];

/// The greatest integer JavaScript holds exactly, 2^53 − 1: the greatest
/// `maximum` an integer gives, so that both ends read each integer alike.
const GREATEST_INTEGER: u64 = 9_007_199_254_740_991;

/// Checks a schema's tree whole, as a schema of `form`: every file is read
/// before it answers, and a schema that breaks its form gives every refusal
/// at once, in the order of their files and their places.
///
/// It holds each event's newest copy of a weir record in a store's schema
/// to weir's one definition of the record, by its shape
/// (each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition).
/// It holds no older copy, which a released version keeps
/// (a-released-schema-version-only-grows) once a later one replaces the
/// event
/// (each-schema-version-holds-only-what-it-adds-replaces-or-drops), and no
/// body of a schema of calls.
pub fn check_schema(tree: &Tree, form: Form) -> Result<Schema, Vec<Refusal>> {
    let mut refusals = Vec::new();
    let mut versions = Vec::new();
    let mut marked = None;
    for (name, entry) in tree.children("") {
        match (version_number(name), entry) {
            (None, Entry::File(bytes)) if name == MARKS => marked = Some(bytes),
            (Some(number), Entry::Folder) => {
                versions.push(version(tree, form, name, number, &mut refusals));
            }
            (Some(_), Entry::File(_)) => refusals.push(Refusal::new(
                name,
                "",
                "is a file, and a version is a folder",
            )),
            (None, _) => refusals.push(Refusal::new(
                name,
                "",
                "is no version: a schema's folder holds only the folders v1, v2 and on, with no leading zero, and at most the file marks.json",
            )),
        }
    }
    if versions.is_empty() && refusals.is_empty() {
        refusals.push(Refusal::new(".", "", "holds no version"));
    }
    versions.sort_by_key(|version| version.number);
    if let Some(bytes) = marked {
        let folders: Vec<u32> = versions.iter().map(|version| version.number).collect();
        let marked = marks(bytes, &folders, &mut refusals);
        for version in &mut versions {
            version.mark = marked.get(&version.number).copied();
        }
    }
    if form == Form::Store {
        one_variant_each(&versions, &mut refusals);
        records::hold(&versions, &mut refusals);
    }
    if refusals.is_empty() {
        Ok(Schema { form, versions })
    } else {
        refusals.sort();
        Err(refusals)
    }
}

/// The variant of the generated `Event` that each event of `versions`
/// takes, in the order of versions and then of names: `<Name>` in the
/// lowest version that holds `<Name>`, and `V<N><Name>` in each later
/// version `<N>` that holds it, so a version added renames no variant
/// (a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant).
pub(crate) fn variants(versions: &[Version]) -> Vec<(&Event, String)> {
    let mut lowest: std::collections::BTreeMap<&str, u32> = Default::default();
    let mut found = Vec::new();
    for version in versions {
        for event in &version.events {
            let first = *lowest.entry(&event.name).or_insert(version.number);
            let variant = if first == version.number {
                event.name.clone()
            } else {
                format!("V{}{}", version.number, event.name)
            };
            found.push((event, variant));
        }
    }
    found
}

/// Refuses each event of a store's schema that takes the variant of an
/// event before it, by version and then by name, at the later event's
/// file and naming both, so the generator never writes an `Event` that
/// does not build.
fn one_variant_each(versions: &[Version], refusals: &mut Vec<Refusal>) {
    let mut taken: std::collections::BTreeMap<String, String> = Default::default();
    for (event, variant) in variants(versions) {
        let name = event.event_name();
        if let Some(first) = taken.get(&variant) {
            refusals.push(Refusal::new(
                &format!("v{}/{}{EVENT_FILE}", event.version, event.name),
                "",
                format!(
                    "{name} takes the variant `{variant}` of the generated `Event`, as {first} does: \
                     an event takes `<Name>` in the lowest version that holds `<Name>`, \
                     and `V<N><Name>` in each later version `<N>`"
                ),
            ));
        } else {
            taken.insert(variant, name);
        }
    }
}

/// Reads the version `number` from its folder `folder`: an event or a body
/// for each file `<Name>.schema.json`, and at most the shared definitions.
fn version(
    tree: &Tree,
    kind: Form,
    folder: &str,
    number: u32,
    refusals: &mut Vec<Refusal>,
) -> Version {
    let noun = kind.noun();
    let mut events = Vec::new();
    let mut shared = None;
    let mut shared_text = None;
    for (name, entry) in tree.children(folder) {
        let file = format!("{folder}/{name}");
        match entry {
            Entry::File(bytes) if name == SHARED => {
                if let Some(schema) = json(&file, bytes, refusals) {
                    form(&file, &schema, kind, Root::Shared, refusals);
                    shared = Some(schema);
                    shared_text = Some(String::from_utf8_lossy(bytes).into_owned());
                }
            }
            Entry::File(_) if event_stem(name).is_some_and(|stem| IMPORTED.contains(&stem)) => {
                refusals.push(Refusal::new(
                    &file,
                    "",
                    format!(
                        "is named for {} `Events` or `Schema`, the names the generated TypeScript takes for its imports",
                        article(noun)
                    ),
                ));
            }
            Entry::File(bytes) if event_stem(name).is_some() => {
                let Some(schema) = json(&file, bytes, refusals) else {
                    continue;
                };
                let permission = match kind {
                    Form::Store => permission(&file, &schema, refusals),
                    Form::Calls => None,
                };
                let skippable = match kind {
                    Form::Store => skippable(&file, &schema, refusals),
                    Form::Calls => false,
                };
                form(&file, &schema, kind, Root::Event, refusals);
                events.push(Event {
                    version: number,
                    name: event_stem(name).unwrap_or_default().to_string(),
                    permission,
                    skippable,
                    schema,
                    text: String::from_utf8_lossy(bytes).into_owned(),
                });
            }
            Entry::File(_) | Entry::Folder => refusals.push(Refusal::new(
                &file,
                "",
                format!(
                    "is named for no {noun}: a version holds `<Name>.schema.json` for each {noun}, \
                     `<Name>` a capital letter then letters and digits, and at most `shared.schema.json`"
                ),
            )),
        }
    }
    if events.is_empty() {
        refusals.push(Refusal::new(folder, "", format!("holds no {noun}")));
    }
    references(kind, folder, &events, shared.as_ref(), refusals);
    Version {
        number,
        events,
        shared,
        shared_text,
        mark: None,
    }
}

/// Holds each reference of a version in it: an event's or a body's file
/// refers only to a definition of its version's `shared.schema.json`, which
/// refers only to its own, each definition is there, and each is named apart
/// from the version's events or bodies and from the others, and refers to
/// itself through none.
fn references(
    kind: Form,
    folder: &str,
    events: &[Event],
    shared: Option<&Value>,
    refusals: &mut Vec<Refusal>,
) {
    let noun = kind.noun();
    let shared_file = format!("{folder}/{SHARED}");
    let definitions = shared
        .and_then(|shared| shared.get("$defs"))
        .and_then(Value::as_object);
    if let Some(shared) = shared.filter(|shared| shared.is_object()) {
        if definitions.is_none() {
            refusals.push(Refusal::new(
                &shared_file,
                "/$defs",
                "holds no definitions: shared.schema.json holds them in `$defs` at its root",
            ));
        }
        let mut names: Vec<&String> = definitions.map(|d| d.keys().collect()).unwrap_or_default();
        names.sort();
        let mut code_names: std::collections::BTreeMap<String, &str> = Default::default();
        for name in names {
            let at = format!("/$defs/{}", escape(name));
            if !is_definition_name(name) {
                refusals.push(Refusal::new(
                    &shared_file,
                    &at,
                    format!("`{name}` is no definition's name: lowercase letters, digits and underscores, starting with a letter"),
                ));
                continue;
            }
            let code = type_name(name);
            if IMPORTED.contains(&code.as_str()) {
                refusals.push(Refusal::new(
                    &shared_file,
                    &at,
                    format!(
                        "`{name}` is named `{code}` in the code, a name the generated TypeScript takes for its imports"
                    ),
                ));
            } else if let Some(event) = events.iter().find(|event| event.name == code) {
                refusals.push(Refusal::new(
                    &shared_file,
                    &at,
                    format!(
                        "`{name}` is named `{code}` in the code, the name of the {noun} {}",
                        event.event_name()
                    ),
                ));
            } else if let Some(other) = code_names.insert(code.clone(), name) {
                refusals.push(Refusal::new(
                    &shared_file,
                    &at,
                    format!("`{name}` is named `{code}` in the code, as `{other}` is"),
                ));
            }
        }
        let mut found = Vec::new();
        refs(shared, "", &mut found);
        for (at, reference) in &found {
            match reference.strip_prefix("#/$defs/") {
                Some(name) => there(&shared_file, at, name, definitions, refusals),
                None => refusals.push(Refusal::new(
                    &shared_file,
                    at,
                    format!("refers to `{reference}`: shared.schema.json refers only to its own definitions, as `#/$defs/<name>`"),
                )),
            }
        }
        if let Some(definitions) = definitions {
            recursion(&shared_file, definitions, refusals);
        }
    }
    for event in events {
        let file = format!("{folder}/{}{EVENT_FILE}", event.name);
        if event.schema.get("$defs").is_some() {
            refusals.push(Refusal::new(
                &file,
                "/$defs",
                format!("holds definitions: {}'s file refers to its version's shared.schema.json for them", article(noun)),
            ));
        }
        let mut found = Vec::new();
        refs(&event.schema, "", &mut found);
        for (at, reference) in &found {
            match reference.strip_prefix("shared.schema.json#/$defs/") {
                Some(name) => there(&file, at, name, definitions, refusals),
                None => refusals.push(Refusal::new(
                    &file,
                    at,
                    format!("refers to `{reference}`: {}'s file refers only to its version's shared definitions, as `shared.schema.json#/$defs/<name>`", article(noun)),
                )),
            }
        }
    }
}

/// Refuses a reference to `name` where the version's shared definitions
/// define no such name.
fn there(
    file: &str,
    at: &str,
    name: &str,
    definitions: Option<&serde_json::Map<String, Value>>,
    refusals: &mut Vec<Refusal>,
) {
    if !definitions.is_some_and(|definitions| definitions.contains_key(name)) {
        refusals.push(Refusal::new(
            file,
            at,
            format!("refers to `{name}`, which the version's shared.schema.json does not define"),
        ));
    }
}

/// Each `$ref` of a schema and beneath it, by the JSON Pointer of the
/// keyword.
fn refs(schema: &Value, pointer: &str, found: &mut Vec<(String, String)>) {
    let Some(object) = schema.as_object() else {
        return;
    };
    if let Some(Value::String(reference)) = object.get("$ref") {
        found.push((format!("{pointer}/$ref"), reference.clone()));
    }
    for (at, subschema) in subschemas(object) {
        refs(subschema, &format!("{pointer}{at}"), found);
    }
}

/// Refuses each shared definition that refers to itself, directly or
/// through others: no generated type is recursive.
fn recursion(
    file: &str,
    definitions: &serde_json::Map<String, Value>,
    refusals: &mut Vec<Refusal>,
) {
    let mut names: Vec<&String> = definitions.keys().collect();
    names.sort();
    let edges = |name: &str| -> Vec<String> {
        let mut found = Vec::new();
        refs(&definitions[name], "", &mut found);
        found
            .into_iter()
            .filter_map(|(_, reference)| Some(reference.strip_prefix("#/$defs/")?.to_string()))
            .filter(|target| definitions.contains_key(target))
            .collect()
    };
    for name in names {
        let mut seen = std::collections::BTreeSet::new();
        let mut next = edges(name);
        while let Some(target) = next.pop() {
            if target == *name {
                refusals.push(Refusal::new(
                    file,
                    &format!("/$defs/{}", escape(name)),
                    format!("`{name}` refers to itself: no definition is a recursive type"),
                ));
                break;
            }
            if seen.insert(target.clone()) {
                next.extend(edges(&target));
            }
        }
    }
}

/// Whether `name` is a definition's name: lowercase letters, digits and
/// underscores, starting with a letter.
fn is_definition_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// A definition's name in the generated code: each word between its
/// underscores, its first letter capital, as typify names it.
pub(crate) fn type_name(name: &str) -> String {
    name.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

/// Which file a root is: an event's, or the shared definitions'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Root {
    Event,
    Shared,
}

/// Holds a file to the draft 2020-12 meta-schema, then to the form: it
/// names the draft, an event's or a body's root is an object, and every
/// object is closed or a map. An event's root names its permission beside
/// the set, and can hold `x-skippable`, which says that a reader that does
/// not know the event may pass over it
/// (each-event-is-critical-unless-its-schema-marks-it-skippable). A body's
/// root holds neither. A file that fails the meta-schema is given its
/// meta-schema's refusals alone.
fn form(file: &str, schema: &Value, kind: Form, root: Root, refusals: &mut Vec<Refusal>) {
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
            format!(
                "is no object: {}'s root gives `type: \"object\"`",
                article(kind.noun())
            ),
        ));
    }
    let standing: &[&str] = match (root, kind) {
        (Root::Event, Form::Store) => &["x-permission", "x-skippable", "$defs"],
        (Root::Event, Form::Calls) | (Root::Shared, _) => &["$defs"],
    };
    walk(file, "", schema, standing, refusals);
}

/// Holds the schema at `pointer`, and each schema beneath it, to the form.
/// `standing` names the keywords beside the set that stand at this place.
fn walk(file: &str, pointer: &str, schema: &Value, standing: &[&str], refusals: &mut Vec<Refusal>) {
    let Some(object) = schema.as_object() else {
        return;
    };
    keywords(file, pointer, object, standing, refusals);
    closed(file, pointer, object, refusals);
    kinds(file, pointer, object, refusals);
    limits(file, pointer, object, refusals);
    texts(file, pointer, object, refusals);
    union(file, pointer, object, refusals);
    for (at, subschema) in subschemas(object) {
        walk(file, &format!("{pointer}{at}"), subschema, &[], refusals);
    }
}

/// Holds a schema to the keywords of the set, and those that stand at its
/// place.
fn keywords(
    file: &str,
    pointer: &str,
    object: &serde_json::Map<String, Value>,
    standing: &[&str],
    refusals: &mut Vec<Refusal>,
) {
    let mut outside: Vec<&String> = object
        .keys()
        .filter(|keyword| {
            !KEYWORDS.contains(&keyword.as_str()) && !standing.contains(&keyword.as_str())
        })
        .collect();
    outside.sort();
    for keyword in outside {
        refusals.push(Refusal::new(
            file,
            pointer,
            format!("uses `{keyword}`, a keyword outside the set both sides write"),
        ));
    }
}

/// Holds a `type` to one kind of value, or one kind and `null`, and an
/// object's `type` to `object`.
fn kinds(
    file: &str,
    pointer: &str,
    object: &serde_json::Map<String, Value>,
    refusals: &mut Vec<Refusal>,
) {
    let at = format!("{pointer}/type");
    let kinds: Vec<&str> = match object.get("type") {
        None => Vec::new(),
        Some(Value::String(kind)) => vec![kind.as_str()],
        Some(Value::Array(kinds)) => kinds.iter().filter_map(Value::as_str).collect(),
        Some(_) => return,
    };
    let named: Vec<&str> = kinds
        .iter()
        .copied()
        .filter(|kind| *kind != "null")
        .collect();
    let one = named.len() == 1
        && KINDS.contains(&named[0])
        && (kinds.len() == 1 || (kinds.len() == 2 && kinds.contains(&"null")));
    if !kinds.is_empty() && !one {
        refusals.push(Refusal::new(
            file,
            &at,
            "names no one kind of value: a type is one of string, integer, number, boolean, \
             object and array, or one of them and null",
        ));
        return;
    }
    let describes_object =
        object.contains_key("properties") || object.contains_key("additionalProperties");
    if describes_object && named.first() != Some(&"object") {
        refusals.push(Refusal::new(
            file,
            &at,
            "is no object, and the schema describes an object's properties: it gives `type: \"object\"`",
        ));
    }
    if let Some(Value::Array(required)) = object.get("required") {
        let properties = object.get("properties").and_then(Value::as_object);
        for name in required.iter().filter_map(Value::as_str) {
            if !properties.is_some_and(|properties| properties.contains_key(name)) {
                refusals.push(Refusal::new(
                    file,
                    &format!("{pointer}/required"),
                    format!("requires `{name}`, a property the object does not name"),
                ));
            }
        }
    }
}

/// Holds a `format` to one that both ends check, given on a text, and an
/// integer to a `maximum` that JavaScript holds exactly.
fn limits(
    file: &str,
    pointer: &str,
    object: &serde_json::Map<String, Value>,
    refusals: &mut Vec<Refusal>,
) {
    let kinds: Vec<&str> = match object.get("type") {
        Some(Value::String(kind)) => vec![kind.as_str()],
        Some(Value::Array(kinds)) => kinds.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    if let Some(Value::String(format)) = object.get("format") {
        if !FORMATS.contains(&format.as_str()) {
            refusals.push(Refusal::new(
                file,
                pointer,
                format!(
                    "uses the format `{format}`, which the ends do not both check: the one format of the set is `date-time`"
                ),
            ));
        } else if !kinds.contains(&"string") {
            refusals.push(Refusal::new(
                file,
                pointer,
                format!("gives the format `{format}` to what is no text: a format stands beside `type: \"string\"`"),
            ));
        }
    }
    if kinds.contains(&"integer") {
        match object.get("maximum").and_then(Value::as_number) {
            None => refusals.push(Refusal::new(
                file,
                pointer,
                format!(
                    "is an integer with no maximum: each integer gives `maximum` of at most \
                     {GREATEST_INTEGER} (2^53 − 1), the greatest integer JavaScript holds exactly"
                ),
            )),
            Some(maximum) if !holds(maximum) => refusals.push(Refusal::new(
                file,
                pointer,
                format!(
                    "is an integer whose maximum is past {GREATEST_INTEGER} (2^53 − 1), \
                     the greatest integer JavaScript holds exactly"
                ),
            )),
            Some(_) => {}
        }
    }
}

/// Whether `maximum` is at most the greatest integer JavaScript holds
/// exactly.
fn holds(maximum: &serde_json::Number) -> bool {
    match maximum.as_u64() {
        Some(whole) => whole <= GREATEST_INTEGER,
        None => maximum
            .as_f64()
            .is_some_and(|number| number <= 9_007_199_254_740_991.0),
    }
}

/// Holds an `enum` to text, each once, and a `const` to text.
fn texts(
    file: &str,
    pointer: &str,
    object: &serde_json::Map<String, Value>,
    refusals: &mut Vec<Refusal>,
) {
    if let Some(Value::Array(values)) = object.get("enum") {
        let at = format!("{pointer}/enum");
        if !values.iter().all(Value::is_string) {
            refusals.push(Refusal::new(
                file,
                &at,
                "lists a value that is no text: an enum lists text alone",
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for value in values.iter().filter_map(Value::as_str) {
            if !seen.insert(value) {
                refusals.push(Refusal::new(file, &at, format!("lists `{value}` twice")));
            }
        }
    }
    if object.get("const").is_some_and(|value| !value.is_string()) {
        refusals.push(Refusal::new(
            file,
            &format!("{pointer}/const"),
            "fixes a value that is no text: a const fixes text alone",
        ));
    }
}

/// Holds a `oneOf` to objects given in place, which each fix one same
/// property, required, the tag, to a different text by `const`.
fn union(
    file: &str,
    pointer: &str,
    object: &serde_json::Map<String, Value>,
    refusals: &mut Vec<Refusal>,
) {
    let Some(Value::Array(variants)) = object.get("oneOf") else {
        return;
    };
    let at = format!("{pointer}/oneOf");
    let mut objects = Vec::new();
    for (index, variant) in variants.iter().enumerate() {
        match variant.as_object() {
            Some(variant) if variant.get("type") == Some(&Value::String("object".into())) => {
                objects.push(variant);
            }
            _ => refusals.push(Refusal::new(
                file,
                &format!("{at}/{index}"),
                "is no object given in place: a union lists objects that each fix its tag by `const`",
            )),
        }
    }
    if objects.len() != variants.len() {
        return;
    }
    if tag(&objects).is_none() {
        refusals.push(Refusal::new(
            file,
            &at,
            "is a union with no tag: each of its objects fixes one same property, required, \
             to a different text by `const`",
        ));
    }
}

/// The tag of a union's objects: the first property, by name, that each
/// object requires and fixes to a text by `const`, a different text in each.
pub(crate) fn tag(objects: &[&serde_json::Map<String, Value>]) -> Option<String> {
    let fixed = |variant: &serde_json::Map<String, Value>, name: &str| -> Option<String> {
        let required = variant
            .get("required")
            .and_then(Value::as_array)
            .is_some_and(|required| required.iter().any(|r| r == name));
        let value = variant
            .get("properties")?
            .get(name)?
            .get("const")?
            .as_str()?;
        required.then(|| value.to_string())
    };
    let first = objects.first()?;
    let mut names: Vec<&String> = first.get("properties")?.as_object()?.keys().collect();
    names.sort();
    names.into_iter().find_map(|name| {
        let mut values = std::collections::BTreeSet::new();
        objects
            .iter()
            .all(|variant| fixed(variant, name).is_some_and(|value| values.insert(value)))
            .then(|| name.clone())
    })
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

/// The keywords whose value names a schema for each of its members: the
/// properties and the definitions.
pub(crate) const NAMED_SCHEMAS: [&str; 2] = ["properties", "$defs"];

/// The keywords whose value is one schema: of an object's values, and of
/// an array's items.
pub(crate) const ONE_SCHEMA: [&str; 2] = ["additionalProperties", "items"];

/// The keyword whose value is a list of schemas: a union's variants.
pub(crate) const VARIANTS: &str = "oneOf";

/// Each schema directly beneath a schema, by the JSON Pointer from it: its
/// properties', its values' and items', its union's and its definitions'.
fn subschemas(object: &serde_json::Map<String, Value>) -> Vec<(String, &Value)> {
    let mut found = Vec::new();
    for keyword in NAMED_SCHEMAS {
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
    for keyword in ONE_SCHEMA {
        if let Some(subschema @ Value::Object(_)) = object.get(keyword) {
            found.push((format!("/{keyword}"), subschema));
        }
    }
    if let Some(Value::Array(variants)) = object.get(VARIANTS) {
        for (index, variant) in variants.iter().enumerate() {
            found.push((format!("/{VARIANTS}/{index}"), variant));
        }
    }
    found
}

/// A noun with its indefinite article: `an event`, `a body`.
fn article(noun: &str) -> String {
    match noun.chars().next() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => format!("an {noun}"),
        _ => format!("a {noun}"),
    }
}

/// A name as one token of a JSON Pointer.
pub(crate) fn escape(name: &str) -> String {
    name.replace('~', "~0").replace('/', "~1")
}

/// A file's JSON, or its refusal.
pub(crate) fn json(file: &str, bytes: &[u8], refusals: &mut Vec<Refusal>) -> Option<Value> {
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

/// Whether an event's file marks the event skippable by `x-skippable` at
/// its root, whose one value is `true`. Any other value is refused, so a
/// critical event is written one way, with no mark
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
fn skippable(file: &str, schema: &Value, refusals: &mut Vec<Refusal>) -> bool {
    match schema.get("x-skippable") {
        None => false,
        Some(Value::Bool(true)) => true,
        Some(_) => {
            refusals.push(Refusal::new(
                file,
                "/x-skippable",
                "is no mark: `x-skippable` is `true`, and an event that is critical holds none",
            ));
            false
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
pub(crate) fn event_stem(file: &str) -> Option<&str> {
    let stem = file.strip_suffix(EVENT_FILE)?;
    let mut chars = stem.chars();
    (chars.next()?.is_ascii_uppercase() && chars.all(|c| c.is_ascii_alphanumeric())).then_some(stem)
}

/// The number of a version's folder, `v<N>`: a whole number from 1, with no
/// leading zero.
pub(crate) fn version_number(name: &str) -> Option<u32> {
    let digits = name.strip_prefix('v')?;
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}
