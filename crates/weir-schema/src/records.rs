//! weir's one definition of each of its records, and the hold of a store's
//! copies to it: for each event's name, the check holds the copy in the
//! newest version that holds the name, the one a host writes, and refuses
//! one that differs from weir's definition, or that names a weir format
//! that weir does not define
//! (each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition).
//! A copy and a definition compare by their shape: each reference read in
//! place, and each note, the event's permission and its skippable mark left
//! out.
//!
//! An older copy is not held. A released version only grows, so its copy
//! never changes (a-released-schema-version-only-grows), and a store fixes
//! it by a later version that replaces the event
//! (each-schema-version-holds-only-what-it-adds-replaces-or-drops). A body
//! of a schema of calls is not held either.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::check::{escape, Event, Refusal, Version, EVENT_FILE, ONE_SCHEMA, SHARED, VARIANTS};

/// The keywords that say something of a schema and change no value it
/// takes.
const NOTES: [&str; 4] = ["title", "description", "$comment", "examples"];

/// The keywords of an event's root that no definition of weir's shares: the
/// draft, which the check of the form holds, and the store's own
/// permission and skippable mark, since the store says whether a reader of
/// it may pass over its event
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
const ROOT_ALONE: [&str; 3] = ["$schema", "x-permission", "x-skippable"];

/// weir's definitions, each in its shape by the format it names. Each crate
/// of weir whose records a store holds gives its own.
fn definitions() -> BTreeMap<String, Value> {
    weir_delivery::DEFINITIONS
        .iter()
        .map(|text| {
            let schema: Value =
                serde_json::from_str(text).expect("each of weir's definitions is JSON");
            let shape = root_shape(&schema, None);
            let format = format_of(&shape)
                .expect("each of weir's definitions names its format")
                .to_string();
            (format, shape)
        })
        .collect()
}

/// Holds each event's copy of a weir record, in the newest of `versions`
/// that holds the event's name, to weir's definition of the format it
/// names, and refuses one that differs or that names a weir format that
/// weir does not define
/// (each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition).
/// `versions` stand from the lowest number. A copy in a version that a
/// refusal of `refusals` names already is held to nothing, since its
/// references may lead nowhere.
pub(crate) fn hold(versions: &[Version], refusals: &mut Vec<Refusal>) {
    let broken: BTreeSet<u32> = versions
        .iter()
        .map(|version| version.number)
        .filter(|number| {
            let folder = format!("v{number}");
            refusals
                .iter()
                .any(|refusal| refusal.file.split('/').next() == Some(folder.as_str()))
        })
        .collect();
    let mut newest: BTreeMap<&str, (&Event, Option<&Value>)> = BTreeMap::new();
    for version in versions {
        for event in &version.events {
            newest.insert(&event.name, (event, version.shared.as_ref()));
        }
    }
    let definitions = definitions();
    for (event, shared) in newest.into_values() {
        if broken.contains(&event.version) {
            continue;
        }
        let copy = root_shape(&event.schema, shared);
        let Some(format) = format_of(&copy).filter(|format| is_weir_format(format)) else {
            continue;
        };
        let file = format!("v{}/{}{EVENT_FILE}", event.version, event.name);
        let Some(definition) = definitions.get(format) else {
            refusals.push(Refusal::new(
                &file,
                "/properties/format",
                format!("names `{format}`, a weir format that weir does not define"),
            ));
            continue;
        };
        let mut found = Vec::new();
        differences("", &copy, definition, &mut found);
        refusals.extend(found.into_iter().map(|(at, how)| {
            Refusal::new(
                &file,
                &at,
                format!("differs from weir's definition of `{format}`: {how}"),
            )
        }));
    }
}

/// The text that a shape's `format` property fixes by `const`.
fn format_of(shape: &Value) -> Option<&str> {
    shape
        .get("properties")?
        .get("format")?
        .get("const")?
        .as_str()
}

/// Whether `format` is a weir record's, `weir-<record>/<major>`: words of
/// lowercase letters joined by hyphens, and a whole number from 1 with no
/// leading zero (every-record-names-its-format-and-major).
fn is_weir_format(format: &str) -> bool {
    let Some((record, major)) = format
        .strip_prefix("weir-")
        .and_then(|rest| rest.split_once('/'))
    else {
        return false;
    };
    let words = record
        .split('-')
        .all(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()));
    let number = !major.is_empty()
        && !major.starts_with('0')
        && major.bytes().all(|byte| byte.is_ascii_digit());
    words && number
}

/// The shape of a file's root: its schema's shape, without the draft, the
/// permission and the skippable mark that stand at a root alone.
fn root_shape(schema: &Value, shared: Option<&Value>) -> Value {
    let mut shape = shape(schema, shared);
    if let Value::Object(members) = &mut shape {
        members.retain(|keyword, _| !ROOT_ALONE.contains(&keyword.as_str()));
    }
    shape
}

/// What a schema says of a value, however it is written: each reference to
/// `shared` with only notes beside it read as the definition it names, each
/// note left out, and the names of each `required` in name order. A
/// reference beside another keyword stays as written. `shared` holds no
/// definition that refers to itself.
fn shape(schema: &Value, shared: Option<&Value>) -> Value {
    let Value::Object(members) = schema else {
        return schema.clone();
    };
    if let Some(definition) = referred(members, shared) {
        return shape(definition, shared);
    }
    let shaped = members
        .iter()
        .filter(|(keyword, _)| !NOTES.contains(&keyword.as_str()))
        .map(|(keyword, value)| {
            let value = match (keyword.as_str(), value) {
                ("properties", Value::Object(properties)) => properties
                    .iter()
                    .map(|(name, property)| (name.clone(), shape(property, shared)))
                    .collect(),
                (VARIANTS, Value::Array(variants)) => variants
                    .iter()
                    .map(|variant| shape(variant, shared))
                    .collect(),
                ("required", Value::Array(names)) => {
                    let mut names = names.clone();
                    names.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
                    Value::Array(names)
                }
                (keyword, value) if ONE_SCHEMA.contains(&keyword) => shape(value, shared),
                (_, value) => value.clone(),
            };
            (keyword.clone(), value)
        })
        .collect();
    Value::Object(shaped)
}

/// The definition of `shared` that a schema is, where it gives `$ref` and
/// only notes beside it.
fn referred<'a>(members: &Map<String, Value>, shared: Option<&'a Value>) -> Option<&'a Value> {
    let reference = members.get("$ref")?.as_str()?;
    let alone = members
        .keys()
        .all(|keyword| keyword == "$ref" || NOTES.contains(&keyword.as_str()));
    let name = reference
        .strip_prefix(SHARED)
        .unwrap_or(reference)
        .strip_prefix("#/$defs/")?;
    alone.then_some(shared?.get("$defs")?.get(name)?)
}

/// Each difference between the shape of a copy and the shape of weir's
/// definition at `at`, and beneath it: the JSON Pointer of its place, and
/// what each side gives there.
fn differences(at: &str, copy: &Value, weirs: &Value, found: &mut Vec<(String, String)>) {
    let (Value::Object(copy), Value::Object(weirs)) = (copy, weirs) else {
        if copy != weirs {
            let how = format!("the copy gives {copy}, and weir's {weirs}");
            found.push((at.to_string(), how));
        }
        return;
    };
    let keywords: BTreeSet<&String> = copy.keys().chain(weirs.keys()).collect();
    for keyword in keywords {
        let (is, was) = match (copy.get(keyword), weirs.get(keyword)) {
            (Some(is), Some(was)) => (is, was),
            (Some(is), None) => {
                let how = format!("the copy gives `{keyword}` {is}, and weir's gives none");
                found.push((at.to_string(), how));
                continue;
            }
            (None, None) => continue,
            (None, Some(was)) => {
                let how = format!("weir's gives `{keyword}` {was}, and the copy gives none");
                found.push((at.to_string(), how));
                continue;
            }
        };
        match (keyword.as_str(), is, was) {
            ("properties", Value::Object(is), Value::Object(was)) => {
                properties(at, is, was, found);
            }
            (VARIANTS, Value::Array(is), Value::Array(was)) if is.len() == was.len() => {
                for (index, (is, was)) in is.iter().zip(was).enumerate() {
                    differences(&format!("{at}/{VARIANTS}/{index}"), is, was, found);
                }
            }
            (VARIANTS, Value::Array(is), Value::Array(was)) => {
                let how = format!(
                    "the copy gives `{VARIANTS}` {} schemas, and weir's {}",
                    is.len(),
                    was.len()
                );
                found.push((format!("{at}/{VARIANTS}"), how));
            }
            (keyword, Value::Object(_), Value::Object(_)) if ONE_SCHEMA.contains(&keyword) => {
                differences(&format!("{at}/{keyword}"), is, was, found);
            }
            (keyword, is, was) if is != was => {
                let how = format!("the copy gives `{keyword}` {is}, and weir's {was}");
                found.push((at.to_string(), how));
            }
            _ => {}
        }
    }
}

/// Each difference between the `properties` of a copy and of weir's
/// definition in the object at `at`: each property that one alone names,
/// and each difference of one that both name.
fn properties(
    at: &str,
    copy: &Map<String, Value>,
    weirs: &Map<String, Value>,
    found: &mut Vec<(String, String)>,
) {
    let names: BTreeSet<&String> = copy.keys().chain(weirs.keys()).collect();
    for name in names {
        let at = format!("{at}/properties/{}", escape(name));
        match (copy.get(name), weirs.get(name)) {
            (Some(is), Some(was)) => differences(&at, is, was, found),
            (Some(_), None) => found.push((
                at,
                format!("the copy names the property `{name}`, and weir's does not"),
            )),
            (None, _) => found.push((
                at,
                format!("weir's names the property `{name}`, and the copy does not"),
            )),
        }
    }
}
