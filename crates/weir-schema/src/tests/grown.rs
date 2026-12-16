//! A schema's folder generated from a model of what it holds, its edits,
//! and the oracle of growth over the models, which never reads the bytes:
//! a carried version only grew where no file of it is removed, each kept
//! file is the same or grew by properties that no event requires or by
//! shared definitions, each raw file kept its bytes, and each file added
//! is an event's or shared definitions
//! (a-released-schema-version-only-grows,
//! a-rule-over-every-input-is-one-property-test). The stable check's
//! property test and the set compare's both read it.

use std::collections::BTreeMap;

use proptest::prelude::*;
use proptest::sample::Index;
use serde_json::{json, Value};

use crate::{Grew, Growth, Tree};

/// The root folders a generated folder may hold, and the number of each
/// that is a version: `v01` and `examples` are none.
const FOLDERS: [(&str, Option<u32>); 5] = [
    ("v1", Some(1)),
    ("v2", Some(2)),
    ("v10", Some(10)),
    ("v01", None),
    ("examples", None),
];

/// What a file of a version is, by its path in the version's folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    /// The version's shared definitions.
    Shared,
    /// An event's file, by the event's name.
    Event(&'static str),
    /// Any other file.
    Other,
}

/// The files a generated folder's root folders may hold, by their paths in
/// the root folder, with what each is.
const FILES: [(&str, Kind); 5] = [
    ("NoteWritten.schema.json", Kind::Event("NoteWritten")),
    ("NoteArchived.schema.json", Kind::Event("NoteArchived")),
    ("shared.schema.json", Kind::Shared),
    ("notes.txt", Kind::Other),
    ("more/NoteWritten.schema.json", Kind::Other),
];

/// A file beside the version folders.
const BESIDE: &str = "marks.json";

/// The names an event's properties take.
const PROPERTIES: [&str; 4] = ["text", "summary", "labels", "at"];

/// The names the shared definitions take.
const DEFINITIONS: [&str; 3] = ["text", "tag", "peer"];

/// The values a property or a definition takes.
const VALUES: [&str; 3] = ["string", "integer", "boolean"];

/// The descriptions an event takes.
const DESCRIPTIONS: [&str; 2] = ["a note", "a note written"];

/// An event as its file's JSON holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Event {
    /// Each property's value, by its name.
    properties: BTreeMap<String, usize>,
    /// The names its `required` holds, in its order: names that properties
    /// take, whether or not the event holds them.
    required: Vec<String>,
    /// Its description.
    description: usize,
}

/// A file as generated.
#[derive(Clone, Debug)]
pub(super) enum File {
    /// An event's file, written spaced with its members in reverse order,
    /// or compact.
    Event { event: Event, spaced: bool },
    /// Shared definitions: each definition's value, by its name.
    Shared {
        definitions: BTreeMap<String, usize>,
        spaced: bool,
    },
    /// A few bytes below 3, which never read as JSON.
    Raw(Vec<u8>),
}

/// A schema's folder as generated: each file by its path in the folder.
pub(super) type Folder = BTreeMap<String, File>;

/// `value` as JSON text: compact, its members in name order, or spaced,
/// its members in reverse order.
fn text(value: &Value, spaced: bool, out: &mut String) {
    match value {
        Value::Object(members) => {
            let mut names: Vec<&String> = members.keys().collect();
            names.sort();
            if spaced {
                names.reverse();
            }
            out.push('{');
            for (index, name) in names.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                if spaced {
                    out.push_str("\n  ");
                }
                out.push_str(&json!(name).to_string());
                out.push_str(if spaced { " : " } else { ":" });
                text(&members[name], spaced, out);
            }
            if spaced {
                out.push('\n');
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(if spaced { ", " } else { "," });
                }
                text(item, spaced, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// Each value of `values` as a property's or a definition's JSON, by name.
fn entries(values: &BTreeMap<String, usize>) -> Value {
    values
        .iter()
        .map(|(name, value)| (name.clone(), json!({"type": VALUES[*value]})))
        .collect::<serde_json::Map<String, Value>>()
        .into()
}

impl File {
    /// The file's bytes.
    fn bytes(&self) -> Vec<u8> {
        let (value, spaced) = match self {
            File::Raw(bytes) => return bytes.clone(),
            File::Event { event, spaced } => (
                json!({
                    "description": DESCRIPTIONS[event.description],
                    "required": event.required,
                    "properties": entries(&event.properties),
                }),
                *spaced,
            ),
            File::Shared {
                definitions,
                spaced,
            } => (
                json!({
                    "$schema": "https://json-schema.org/draft/2020-12/schema",
                    "$defs": entries(definitions),
                }),
                *spaced,
            ),
        };
        let mut out = String::new();
        text(&value, spaced, &mut out);
        out.into_bytes()
    }
}

/// What the file at `path`, in a version's folder, is.
fn kind(path: &str) -> Kind {
    FILES
        .iter()
        .find(|(name, _)| *name == path)
        .map_or(Kind::Other, |(_, kind)| *kind)
}

/// A few bytes from a small set, so that two files often hold the same.
pub(super) fn raw() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(0..3u8, 0..3)
}

/// A few names from `names`, each with a value.
fn valued(names: &'static [&'static str]) -> impl Strategy<Value = BTreeMap<String, usize>> {
    prop::collection::btree_map(
        (0..names.len()).prop_map(move |name| names[name].to_string()),
        0..VALUES.len(),
        0..3,
    )
}

fn event() -> impl Strategy<Value = Event> {
    (
        valued(&PROPERTIES),
        prop::collection::vec(any::<bool>(), PROPERTIES.len()),
        0..DESCRIPTIONS.len(),
    )
        .prop_map(|(properties, required, description)| Event {
            required: PROPERTIES
                .iter()
                .zip(required)
                .filter(|&(_, required)| required)
                .map(|(name, _)| name.to_string())
                .collect(),
            properties,
            description,
        })
}

/// A file for the path `path` of a version: an event or shared
/// definitions where the path is theirs, now and then raw bytes over
/// them, and raw bytes for any other.
fn file(path: &str) -> BoxedStrategy<File> {
    let raw = raw().prop_map(File::Raw);
    match kind(path) {
        Kind::Event(_) => prop_oneof![
            4 => (event(), any::<bool>()).prop_map(|(event, spaced)| File::Event { event, spaced }),
            1 => raw,
        ]
        .boxed(),
        Kind::Shared => prop_oneof![
            4 => (valued(&DEFINITIONS), any::<bool>())
                .prop_map(|(definitions, spaced)| File::Shared { definitions, spaced }),
            1 => raw,
        ]
        .boxed(),
        Kind::Other => raw.boxed(),
    }
}

/// A path of a folder, and a file for it: a file of a root folder, or the
/// file beside them.
fn path_and_file() -> impl Strategy<Value = (String, File)> {
    prop_oneof![
        8 => (0..FOLDERS.len(), 0..FILES.len()).prop_flat_map(|(folder, name)| {
            let path = format!("{}/{}", FOLDERS[folder].0, FILES[name].0);
            file(FILES[name].0).prop_map(move |file| (path.clone(), file))
        }),
        1 => raw().prop_map(|bytes| (BESIDE.to_string(), File::Raw(bytes))),
    ]
}

/// A folder of some versions of some files, with or without a file beside
/// them.
pub(super) fn folder() -> impl Strategy<Value = Folder> {
    prop::collection::vec(path_and_file(), 0..8).prop_map(|files| files.into_iter().collect())
}

/// One edit of a folder. One aimed at a file of a kind that the file is
/// not leaves it as it is.
#[derive(Clone, Debug)]
pub(super) enum Edit {
    /// A file kept, written in other bytes.
    Rewrite(Index),
    /// A property added to an event, or its value set, required or not.
    AddProperty(Index, usize, usize, bool),
    /// A property of an event given another value.
    ChangeProperty(Index, Index),
    /// A name added to or taken from an event's `required`.
    ChangeRequired(Index, usize),
    /// An event's description changed.
    ChangeDescription(Index),
    /// A property of an event removed, its `required` as it was.
    RemoveProperty(Index, Index),
    /// A shared definition added, or its value set.
    AddDefinition(Index, usize, usize),
    /// A shared definition given another value.
    ChangeDefinition(Index, Index),
    /// A shared definition removed.
    RemoveDefinition(Index, Index),
    /// A file removed.
    RemoveFile(Index),
    /// A root folder removed whole.
    RemoveFolder(usize),
    /// Raw bytes written over a file.
    WriteRaw(Index, Vec<u8>),
    /// A file written at a path: an event's, shared definitions or another.
    AddFile(String, File),
}

pub(super) fn edit() -> impl Strategy<Value = Edit> {
    let at = any::<Index>;
    prop_oneof![
        2 => at().prop_map(Edit::Rewrite),
        4 => (at(), 0..PROPERTIES.len(), 0..VALUES.len(), any::<bool>())
            .prop_map(|(at, name, value, required)| Edit::AddProperty(at, name, value, required)),
        1 => (at(), at()).prop_map(|(at, which)| Edit::ChangeProperty(at, which)),
        1 => (at(), 0..PROPERTIES.len()).prop_map(|(at, name)| Edit::ChangeRequired(at, name)),
        1 => at().prop_map(Edit::ChangeDescription),
        1 => (at(), at()).prop_map(|(at, which)| Edit::RemoveProperty(at, which)),
        3 => (at(), 0..DEFINITIONS.len(), 0..VALUES.len())
            .prop_map(|(at, name, value)| Edit::AddDefinition(at, name, value)),
        1 => (at(), at()).prop_map(|(at, which)| Edit::ChangeDefinition(at, which)),
        1 => (at(), at()).prop_map(|(at, which)| Edit::RemoveDefinition(at, which)),
        1 => at().prop_map(Edit::RemoveFile),
        1 => (0..FOLDERS.len()).prop_map(Edit::RemoveFolder),
        1 => (at(), raw()).prop_map(|(at, bytes)| Edit::WriteRaw(at, bytes)),
        3 => path_and_file().prop_map(|(path, file)| Edit::AddFile(path, file)),
    ]
}

/// The next value after `value`, so that it changes.
fn next(value: &mut usize, of: usize) {
    *value = (*value + 1) % of;
}

/// The entry of `values` that `which` picks, where it holds one.
fn pick<'a>(values: &'a mut BTreeMap<String, usize>, which: &Index) -> Option<&'a mut usize> {
    let names: Vec<String> = values.keys().cloned().collect();
    (!names.is_empty())
        .then(|| which.get(&names).clone())
        .and_then(move |name| values.get_mut(&name))
}

impl Edit {
    /// Makes the edit in `folder`.
    pub(super) fn apply(&self, folder: &mut Folder) {
        let paths: Vec<String> = folder.keys().cloned().collect();
        let target = |at: &Index| (!paths.is_empty()).then(|| at.get(&paths).clone());
        match self {
            Edit::RemoveFolder(index) => {
                let prefix = format!("{}/", FOLDERS[*index].0);
                folder.retain(|path, _| !path.starts_with(&prefix));
            }
            Edit::AddFile(path, file) => {
                folder.insert(path.clone(), file.clone());
            }
            Edit::RemoveFile(at) => {
                if let Some(path) = target(at) {
                    folder.remove(&path);
                }
            }
            Edit::WriteRaw(at, bytes) => {
                if let Some(path) = target(at) {
                    folder.insert(path, File::Raw(bytes.clone()));
                }
            }
            edit => {
                let Some(file) = edit
                    .at()
                    .and_then(target)
                    .and_then(|path| folder.get_mut(&path))
                else {
                    return;
                };
                edit.change(file);
            }
        }
    }

    /// The file an edit of one file aims at.
    fn at(&self) -> Option<&Index> {
        match self {
            Edit::Rewrite(at)
            | Edit::AddProperty(at, ..)
            | Edit::ChangeProperty(at, _)
            | Edit::ChangeRequired(at, _)
            | Edit::ChangeDescription(at)
            | Edit::RemoveProperty(at, _)
            | Edit::AddDefinition(at, ..)
            | Edit::ChangeDefinition(at, _)
            | Edit::RemoveDefinition(at, _) => Some(at),
            Edit::RemoveFile(_)
            | Edit::RemoveFolder(_)
            | Edit::WriteRaw(..)
            | Edit::AddFile(..) => None,
        }
    }

    /// Makes an edit of one file in `file`.
    fn change(&self, file: &mut File) {
        match (self, file) {
            (Edit::Rewrite(_), File::Event { spaced, .. } | File::Shared { spaced, .. }) => {
                *spaced = !*spaced;
            }
            (Edit::AddProperty(_, name, value, required), File::Event { event, .. }) => {
                let name = PROPERTIES[*name].to_string();
                if *required && !event.required.contains(&name) {
                    event.required.push(name.clone());
                }
                event.properties.insert(name, *value);
            }
            (Edit::ChangeProperty(_, which), File::Event { event, .. }) => {
                if let Some(value) = pick(&mut event.properties, which) {
                    next(value, VALUES.len());
                }
            }
            (Edit::ChangeRequired(_, name), File::Event { event, .. }) => {
                let name = PROPERTIES[*name].to_string();
                match event.required.iter().position(|held| *held == name) {
                    Some(at) => {
                        event.required.remove(at);
                    }
                    None => event.required.push(name),
                }
            }
            (Edit::ChangeDescription(_), File::Event { event, .. }) => {
                next(&mut event.description, DESCRIPTIONS.len());
            }
            (Edit::RemoveProperty(_, which), File::Event { event, .. }) => {
                let names: Vec<String> = event.properties.keys().cloned().collect();
                if !names.is_empty() {
                    event.properties.remove(which.get(&names));
                }
            }
            (Edit::AddDefinition(_, name, value), File::Shared { definitions, .. }) => {
                definitions.insert(DEFINITIONS[*name].to_string(), *value);
            }
            (Edit::ChangeDefinition(_, which), File::Shared { definitions, .. }) => {
                if let Some(value) = pick(definitions, which) {
                    next(value, VALUES.len());
                }
            }
            (Edit::RemoveDefinition(_, which), File::Shared { definitions, .. }) => {
                let names: Vec<String> = definitions.keys().cloned().collect();
                if !names.is_empty() {
                    definitions.remove(which.get(&names));
                }
            }
            _ => {}
        }
    }
}

/// The stable release's folder and the schema's folder: one generated on
/// its own, or the release's folder with a few edits, none among them.
pub(super) fn folders() -> impl Strategy<Value = (Folder, Folder)> {
    prop_oneof![
        1 => (folder(), folder()),
        4 => (folder(), prop::collection::vec(edit(), 0..4)).prop_map(|(release, edits)| {
            let mut now = release.clone();
            for edit in &edits {
                edit.apply(&mut now);
            }
            (release, now)
        }),
    ]
}

/// `tree` with each file of `folder` written beneath `at`, a folder's path
/// with its `/`, or the root where it is empty.
pub(super) fn write(tree: Tree, at: &str, folder: &Folder) -> Tree {
    folder.iter().fold(tree, |tree, (path, file)| {
        tree.file(&format!("{at}{path}"), file.bytes())
    })
}

/// The files of the root folder `name`, by their paths in it.
fn files_of<'a>(folder: &'a Folder, name: &str) -> BTreeMap<&'a str, &'a File> {
    let prefix = format!("{name}/");
    folder
        .iter()
        .filter_map(|(path, file)| Some((path.strip_prefix(&prefix)?, file)))
        .collect()
}

/// The number of each version that `folder` holds a file of, from the
/// lowest.
pub(super) fn carried(folder: &Folder) -> Vec<u32> {
    let mut numbers: Vec<u32> = FOLDERS
        .iter()
        .filter_map(|(name, number)| Some((*name, (*number)?)))
        .filter(|(name, _)| !files_of(folder, name).is_empty())
        .map(|(_, number)| number)
        .collect();
    numbers.sort_unstable();
    numbers
}

/// The names `later` adds to `earlier`, where it holds each of the
/// earlier's with the same value; none otherwise.
fn added(
    earlier: &BTreeMap<String, usize>,
    later: &BTreeMap<String, usize>,
) -> Option<Vec<String>> {
    earlier
        .iter()
        .all(|(name, value)| later.get(name) == Some(value))
        .then(|| {
            later
                .keys()
                .filter(|name| !earlier.contains_key(*name))
                .cloned()
                .collect()
        })
}

/// What a file of a version grew by, or none where it changed other than
/// by growth.
fn file_grown(kind: Kind, was: Option<&File>, is: Option<&File>) -> Option<Vec<Grew>> {
    match (was, is) {
        (_, None) => was.is_none().then(Vec::new),
        (None, Some(is)) => match (kind, is) {
            (Kind::Event(name), _) => Some(vec![Grew::Event(name.to_string())]),
            (Kind::Shared, File::Shared { definitions, .. }) => {
                Some(definitions.keys().cloned().map(Grew::Definition).collect())
            }
            _ => None,
        },
        (Some(was), Some(is)) => match (kind, was, is) {
            (_, File::Raw(was), File::Raw(is)) => (was == is).then(Vec::new),
            (Kind::Event(name), File::Event { event: was, .. }, File::Event { event: is, .. }) => {
                if was.description != is.description || was.required != is.required {
                    return None;
                }
                let properties = added(&was.properties, &is.properties)?;
                if properties
                    .iter()
                    .any(|property| is.required.contains(property))
                {
                    return None;
                }
                Some(
                    properties
                        .into_iter()
                        .map(|property| Grew::Property {
                            event: name.to_string(),
                            property,
                        })
                        .collect(),
                )
            }
            (
                Kind::Shared,
                File::Shared {
                    definitions: was, ..
                },
                File::Shared {
                    definitions: is, ..
                },
            ) => Some(added(was, is)?.into_iter().map(Grew::Definition).collect()),
            _ => None,
        },
    }
}

/// The oracle over `release`, the stable release's folder, and `now`, the
/// schema's folder: whether each carried version only grew, and each
/// growth of each, in the order of the versions' numbers, then of their
/// files (shared definitions, then events by name, then other files),
/// then of the names they added.
pub(super) fn grown(release: &Folder, now: &Folder) -> (bool, Vec<Growth>) {
    let mut only = true;
    let mut growths = Vec::new();
    for number in carried(release) {
        let name = format!("v{number}");
        let (was, is) = (files_of(release, &name), files_of(now, &name));
        if is.is_empty() {
            only = false;
            continue;
        }
        let mut paths: Vec<&str> = was.keys().chain(is.keys()).copied().collect();
        paths.sort_by_key(|path| (kind(path), *path));
        paths.dedup();
        for path in paths {
            match file_grown(kind(path), was.get(path).copied(), is.get(path).copied()) {
                Some(grew) => growths.extend(grew.into_iter().map(|grew| Growth {
                    version: number,
                    grew,
                })),
                None => only = false,
            }
        }
    }
    (only, growths)
}
