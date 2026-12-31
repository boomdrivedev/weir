//! The names of the Rust types that a version's inline shapes take. typify
//! names an inline shape by the shape that holds it and its property, and
//! leaves out the case of a union that it stands in. Where a name is taken
//! already, typify gives the type that took it, whatever its words are. So
//! each inline shape whose name another shape takes too is titled here by
//! its place, with its case, before typify reads it, and typify names it by
//! that title. A shape whose name is its own is left as it is.

use std::collections::BTreeMap;

use heck::{ToPascalCase, ToSnakeCase};
use serde_json::{Map, Value};

use crate::check::{escape, tag};

/// One shape that typify writes as a named type.
#[derive(Clone)]
struct Place {
    /// The definition that holds it, by its index.
    definition: usize,
    /// The JSON Pointer of it in the definition.
    pointer: String,
    /// The name typify gives its type.
    name: String,
    /// The name its place gives it, each case on the way to it named.
    full: String,
}

/// How typify names a shape before it reads the shape's own title.
#[derive(Clone)]
struct Given {
    /// The name, which a title replaces unless it is a definition's own.
    name: String,
    /// The name by the shape's place, each case on the way to it named.
    full: String,
    /// Whether it is a definition's own name.
    own: bool,
}

impl Given {
    /// The name of a shape beneath this one.
    fn beneath(name: String, full: String) -> Self {
        Self {
            name,
            full,
            own: false,
        }
    }
}

/// Titles each inline shape of `definitions` whose name another shape takes
/// too by its place, with its case. Two shapes that differ and that no case
/// tells apart are refused, and both are named.
pub(crate) fn by_case(definitions: &mut [(String, Value)]) -> Result<(), String> {
    loop {
        let mut taken: BTreeMap<String, Vec<Place>> = BTreeMap::new();
        for place in places(definitions) {
            taken.entry(place.name.clone()).or_default().push(place);
        }
        taken.retain(|_, places| places.len() > 1);
        // A shape that holds others is titled first, since its title names
        // them too.
        let next = taken
            .values()
            .flatten()
            .filter(|place| place.name != place.full)
            .min_by_key(|place| place.pointer.matches('/').count())
            .map(|place| place.name.clone());
        let Some(name) = next else {
            return taken
                .values()
                .try_for_each(|places| alike(definitions, places));
        };
        for place in &taken[&name] {
            if place.name == place.full {
                continue;
            }
            if let Some(Value::Object(schema)) =
                definitions[place.definition].1.pointer_mut(&place.pointer)
            {
                schema.insert("title".into(), Value::String(place.full.clone()));
            }
        }
    }
}

/// Refuses shapes of one name that differ in more than their notes.
fn alike(definitions: &[(String, Value)], places: &[Place]) -> Result<(), String> {
    let shape = |place: &Place| {
        let mut shape = definitions[place.definition]
            .1
            .pointer(&place.pointer)
            .cloned()
            .unwrap_or_default();
        bare(&mut shape);
        shape
    };
    let words = |place: &Place| {
        let name = &definitions[place.definition].0;
        match place.pointer.as_str() {
            "" => format!("`{name}`"),
            pointer => format!("`{name}` at {pointer}"),
        }
    };
    let first = &places[0];
    match places[1..]
        .iter()
        .find(|other| shape(other) != shape(first))
    {
        Some(other) => Err(format!(
            "{} and {} differ, and the Rust would name both `{}`",
            words(first),
            words(other),
            first.name
        )),
        None => Ok(()),
    }
}

/// Takes the notes out of a schema and the schemas beneath it.
fn bare(schema: &mut Value) {
    let Value::Object(members) = schema else {
        return;
    };
    members.remove("title");
    members.remove("description");
    for (keyword, member) in members.iter_mut() {
        match (keyword.as_str(), member) {
            ("properties", Value::Object(children)) => children.values_mut().for_each(bare),
            ("additionalProperties" | "items", child) => bare(child),
            ("oneOf", Value::Array(children)) => children.iter_mut().for_each(bare),
            _ => {}
        }
    }
}

/// Each shape of `definitions` that typify writes as a named type.
fn places(definitions: &[(String, Value)]) -> Vec<Place> {
    let mut found = Vec::new();
    for (definition, (name, schema)) in definitions.iter().enumerate() {
        let own = Given {
            name: name.clone(),
            full: name.clone(),
            own: true,
        };
        let mut walk = Walk {
            definition,
            found: &mut found,
        };
        walk.place("", &own, &own.name);
        walk.shape(schema, "", &own, false);
    }
    found
}

/// The walk of one definition, in the steps by which typify names what is
/// beneath it.
struct Walk<'a> {
    definition: usize,
    found: &'a mut Vec<Place>,
}

impl Walk<'_> {
    fn place(&mut self, pointer: &str, given: &Given, name: &str) {
        self.found.push(Place {
            definition: self.definition,
            pointer: pointer.to_string(),
            name: code(name),
            full: code(&given.full),
        });
    }

    /// Walks `schema`, which typify calls `given`. `held` says that a case
    /// holds the fields of the object itself, so the object has no type.
    fn shape(&mut self, schema: &Value, pointer: &str, given: &Given, held: bool) {
        let Some(object) = schema.as_object() else {
            return;
        };
        if object.contains_key("$ref") {
            return;
        }
        // A definition that can be null is a type that holds an option, and
        // what the option holds has a name of its own.
        let nullable = object.get("type").is_some_and(Value::is_array);
        let inner = Given::beneath(
            format!("{}Inner", given.name),
            format!("{}Inner", given.full),
        );
        let given = if given.own && nullable { &inner } else { given };
        let name = match object.get("title") {
            Some(Value::String(title)) if !given.own => title.as_str(),
            _ => given.name.as_str(),
        };
        let union = object.get("oneOf").and_then(Value::as_array);
        let properties = object.get("properties").and_then(Value::as_object);
        let values = object
            .get("additionalProperties")
            .filter(|values| values.is_object());
        let closed = object.get("additionalProperties") == Some(&Value::Bool(false));
        let fields = properties.is_some() || closed;
        let texts = object.contains_key("enum") || object.contains_key("const");
        // The place of a definition's own name is found already.
        if !given.own && (texts || union.is_some() || (fields && !held)) {
            self.place(pointer, given, name);
        }
        if let Some(cases) = union {
            self.union(cases, pointer, given);
        } else if let Some(properties) = properties {
            self.fields(properties, None, pointer, &code(name), &given.full);
        } else if let Some(values) = values {
            let beneath = Given::beneath(
                format!("{}Value", given.name),
                format!("{}Value", given.full),
            );
            let pointer = format!("{pointer}/additionalProperties");
            self.shape(values, &pointer, &beneath, false);
        } else if let Some(items) = object.get("items") {
            let beneath =
                Given::beneath(format!("{}Item", code(name)), format!("{}Item", given.full));
            self.shape(items, &format!("{pointer}/items"), &beneath, false);
        }
    }

    /// Walks each property of an object but its union's tag, `but`. typify
    /// calls the object `base`.
    fn fields(
        &mut self,
        properties: &Map<String, Value>,
        but: Option<&str>,
        pointer: &str,
        base: &str,
        full: &str,
    ) {
        for (name, schema) in properties {
            if Some(name.as_str()) == but {
                continue;
            }
            let snake = name.to_snake_case();
            let given = Given::beneath(format!("{base}_{snake}"), format!("{full}_{snake}"));
            let pointer = format!("{pointer}/properties/{}", escape(name));
            self.shape(schema, &pointer, &given, false);
        }
    }

    /// Walks each case of a union.
    fn union(&mut self, cases: &[Value], pointer: &str, given: &Given) {
        let objects: Vec<&Map<String, Value>> = cases.iter().filter_map(Value::as_object).collect();
        let Some(tag) = tag(&objects) else {
            return;
        };
        let content = content(&objects, &tag);
        for (index, case) in objects.iter().enumerate() {
            let Some(properties) = case.get("properties").and_then(Value::as_object) else {
                continue;
            };
            let value = properties[&tag]["const"].as_str().unwrap_or_default();
            let full = format!("{}_{value}", given.full);
            let pointer = format!("{pointer}/oneOf/{index}");
            let Some(content) = &content else {
                let base = match case.get("title") {
                    Some(Value::String(title)) if !given.own => title,
                    _ => &given.name,
                };
                self.fields(properties, Some(&tag), &pointer, &code(base), &full);
                continue;
            };
            if let Some(schema) = properties.get(content) {
                let last = if given.own { content } else { value };
                let beneath = Given::beneath(
                    format!("{}_{last}", given.name),
                    format!("{full}_{content}"),
                );
                let pointer = format!("{pointer}/properties/{}", escape(content));
                self.shape(schema, &pointer, &beneath, true);
            }
        }
    }
}

/// The one property beside the tag of a union whose objects hold at most
/// that one, required, and the same in each: typify tags such a union by
/// the tag and that property, and names what the property holds otherwise.
fn content(objects: &[&Map<String, Value>], tag: &str) -> Option<String> {
    let mut found: Option<&String> = None;
    for object in objects {
        let properties = object.get("properties")?.as_object()?;
        let required = object.get("required")?.as_array()?;
        if properties.len() != required.len() {
            return None;
        }
        for name in properties.keys().filter(|name| *name != tag) {
            if found.is_some_and(|found| found != name) {
                return None;
            }
            found = Some(name);
        }
    }
    let found = found?;
    // Where each object fixes the property by `const` too, typify finds two
    // tags and takes neither with a content.
    let fixed = objects.iter().all(|object| {
        object["properties"]
            .get(found)
            .is_some_and(|schema| schema.get("const").is_some())
    });
    (!fixed).then(|| found.clone())
}

/// A name as typify writes it in the Rust.
fn code(name: &str) -> String {
    name.replace('\'', "")
        .replace(|c: char| c != '_' && !c.is_alphanumeric(), "-")
        .to_pascal_case()
}
