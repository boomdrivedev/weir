//! The stable check: each version of a store's schema that the stable
//! release before carries, held to that release's folder, where it only
//! grows: each file it held stays the same JSON value or grows by
//! properties that no object of it requires, at its root or in any object
//! beneath it, and by shared definitions, and the version may gain an
//! event's file. Each description, example and comment of a schema is
//! taken out of both files before they are compared, so a change of a note
//! alone passes. An event's skippable mark is no note: a mark put on or
//! taken off is a change, whatever else the file grew by
//! (a-released-schema-version-only-grows,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use serde_json::{Map, Value};

use crate::check::{event_stem, version_number, NAMED_SCHEMAS, ONE_SCHEMA, SHARED, VARIANTS};
use crate::compare::Failure;
use crate::release::read_release;
use crate::tree::{read_schema, Entry, Tree};

/// The answer of the stable check: each version that the stable release
/// before carries, each way the schema's folder changed it other than by
/// growth, and each growth
/// (a-released-schema-version-only-grows,
/// weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stable {
    /// The number of each version that the stable release before carries,
    /// from the lowest: what the check held the schema's folder to.
    pub versions: Vec<u32>,
    /// Each difference, in the order of their versions' numbers, then of
    /// the names each gives its file: a version's shared definitions, then
    /// its events by name, then its other files by their paths. None means
    /// each carried version is as the stable release before held it, or
    /// only grew.
    pub changes: Vec<Change>,
    /// Each growth of a carried version, whether or not a change fails the
    /// check: in the order of their versions' numbers, then of their files
    /// as the changes are ordered, then of the definitions' names, then of
    /// the properties' paths.
    pub grown: Vec<Growth>,
}

/// One way a version that the stable release before carries changed since
/// that release other than by growth
/// (a-released-schema-version-only-grows).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The number of the version.
    pub version: u32,
    /// The stable release before, as the caller named it.
    pub release: String,
    /// The file, by its path in the version's folder, or none where the
    /// schema's folder no longer holds the version.
    pub file: Option<String>,
    /// How it changed.
    pub how: Changed,
}

/// How a file of a carried version changed since the stable release
/// before, other than by growth (a-released-schema-version-only-grows).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Changed {
    /// The schema's folder holds it, and the stable release did not: a file
    /// that is no event's, or shared definitions that hold no object of
    /// definitions.
    Added,
    /// The stable release held it, and the schema's folder does not; or,
    /// with no file, the schema's folder holds the version no longer.
    Removed,
    /// Both hold it, and it changed other than by growth.
    Differs,
}

/// One growth of a version that the stable release before carries
/// (a-released-schema-version-only-grows).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Growth {
    /// The number of the version.
    pub version: u32,
    /// What it grew by.
    pub grew: Grew,
}

/// What a carried version grew by, each name as its file and its JSON give
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Grew {
    /// An event's file that the stable release did not hold, by the event's
    /// name.
    Event(String),
    /// A property of an event that the object that holds it does not
    /// require, at the event's root or in an object beneath it.
    Property {
        /// The event, by its name.
        event: String,
        /// The property, by its path from the event's root: each property's
        /// name, with `.` between an object and a property it holds and
        /// `[]` after an array for its items, as `summary` at the root and
        /// `installations[].applied_by.machine` beneath it.
        property: String,
    },
    /// A definition of the version's shared definitions.
    Definition(String),
    /// A property of a shared definition that the object that holds it
    /// does not require, in the definition or in an object beneath it.
    DefinitionProperty {
        /// The definition, by its name.
        definition: String,
        /// The property, by its path from the definition, written as an
        /// event's property's path is.
        property: String,
    },
}

impl fmt::Display for Growth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let version = self.version;
        write!(f, "version {version} grew by ")?;
        match &self.grew {
            Grew::Event(event) => write!(f, "the event v{version}.{event}"),
            Grew::Property { event, property } => {
                write!(f, "the property `{property}` of v{version}.{event}")
            }
            Grew::Definition(definition) => write!(f, "the shared definition `{definition}`"),
            Grew::DefinitionProperty {
                definition,
                property,
            } => write!(
                f,
                "the property `{property}` of the shared definition `{definition}`"
            ),
        }
    }
}

/// What a file of a version is, in the schema's terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Role {
    /// `shared.schema.json`, the version's shared definitions.
    Shared,
    /// `<Name>.schema.json`, an event.
    Event,
    /// Any other file.
    Other,
}

fn role(file: &str) -> Role {
    if file == SHARED {
        Role::Shared
    } else if event_stem(file).is_some() {
        Role::Event
    } else {
        Role::Other
    }
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.say(f, "the stable release")
    }
}

impl Change {
    /// The change in one line, its release named as `of` followed by the
    /// release's name: "the stable release" for the stable check's, "the
    /// stable set" for the set compare's.
    pub(crate) fn say(&self, f: &mut fmt::Formatter<'_>, of: &str) -> fmt::Result {
        let (version, release) = (self.version, &self.release);
        let Some(file) = &self.file else {
            return write!(
                f,
                "version {version}: removed, though {of} {release} carries it"
            );
        };
        match role(file) {
            Role::Shared => write!(f, "the shared definitions of version {version}")?,
            Role::Event => write!(f, "v{version}.{}", event_stem(file).unwrap_or(file))?,
            Role::Other => write!(f, "v{version}/{file}")?,
        }
        match self.how {
            Changed::Added => write!(f, ": added to version {version} since {of} {release}"),
            Changed::Removed => write!(f, ": removed from version {version} since {of} {release}"),
            Changed::Differs => write!(f, ": changed since {of} {release}"),
        }
    }
}

/// The versions a folder holds that hold a file: each root folder `v<N>`,
/// with each file beneath it by its path in the version's folder.
fn versions(tree: &Tree) -> BTreeMap<u32, BTreeMap<&str, &[u8]>> {
    tree.children("")
        .into_iter()
        .filter_map(|(name, entry)| {
            let number = version_number(name)?;
            let files = tree.files_in(name);
            (matches!(entry, Entry::Folder) && !files.is_empty()).then_some((number, files))
        })
        .collect()
}

/// The keywords that only note a schema: a change of a description, an
/// example or a comment leaves the schema the same
/// (a-released-schema-version-only-grows).
const NOTES: [&str; 3] = ["description", "examples", "$comment"];

/// Takes each note out of `schema` and out of each schema beneath it, as
/// the schema's check walks them: each property's and definition's, the
/// values' and the items', and each variant's. A property or a definition
/// is never taken out by its name, and no other keyword's value is read.
fn unnote(schema: &mut Value) {
    let Value::Object(members) = schema else {
        return;
    };
    for note in NOTES {
        members.remove(note);
    }
    for keyword in NAMED_SCHEMAS {
        if let Some(Value::Object(named)) = members.get_mut(keyword) {
            named.values_mut().for_each(unnote);
        }
    }
    for keyword in ONE_SCHEMA {
        if let Some(subschema) = members.get_mut(keyword) {
            unnote(subschema);
        }
    }
    if let Some(Value::Array(variants)) = members.get_mut(VARIANTS) {
        variants.iter_mut().for_each(unnote);
    }
}

/// The JSON object a file holds, its notes taken out, or none where it
/// holds no JSON or a value that is no object.
fn object(bytes: &[u8]) -> Option<Map<String, Value>> {
    let mut value = serde_json::from_slice(bytes).ok()?;
    unnote(&mut value);
    match value {
        Value::Object(members) => Some(members),
        _ => None,
    }
}

/// The path of the property `name` of the object at `at`, a path as
/// this writes it or empty at the root: each property's name, with `.`
/// between an object and a property it holds, and `[]` after an array for
/// its items.
fn path(at: &str, name: &str) -> String {
    if at.is_empty() {
        name.to_string()
    } else {
        format!("{at}.{name}")
    }
}

/// Whether the schema `later` is `earlier` or grew from it, with the path
/// of each property it grew by pushed onto `grew`, the schema at `at` as
/// [`path`] writes it. A schema grows where both are JSON objects, each
/// member but `properties` and `items` is the same in both, the later's
/// `properties` holds each property of the earlier's, the same or grown,
/// and others that its `required`, an array or absent, does not name, and
/// its `items`, where both hold one, is the same or grown. `properties`
/// absent is none. Any other value grows only by being the same, so a
/// property removed or made required, a type changed and a bound tightened
/// are changes (a-released-schema-version-only-grows).
fn grown(earlier: Value, later: Value, at: &str, grew: &mut Vec<String>) -> bool {
    if earlier == later {
        return true;
    }
    let (Value::Object(mut earlier), Value::Object(mut later)) = (earlier, later) else {
        return false;
    };
    let properties = |members: &mut Map<String, Value>| match members.remove("properties") {
        Some(Value::Object(properties)) => Some(properties),
        None => Some(Map::new()),
        Some(_) => None,
    };
    let (Some(was), Some(mut is)) = (properties(&mut earlier), properties(&mut later)) else {
        return false;
    };
    let items = (earlier.remove("items"), later.remove("items"));
    if earlier != later {
        return false;
    }
    for (name, was) in was {
        let Some(is) = is.remove(&name) else {
            return false;
        };
        if !grown(was, is, &path(at, &name), grew) {
            return false;
        }
    }
    if !is.is_empty() {
        let required = match later.get("required") {
            Some(Value::Array(names)) => names.as_slice(),
            None => &[],
            Some(_) => return false,
        };
        if is
            .keys()
            .any(|name| required.iter().any(|held| held.as_str() == Some(name)))
        {
            return false;
        }
        grew.extend(is.keys().map(|name| path(at, name)));
    }
    match items {
        (Some(was), Some(is)) => grown(was, is, &format!("{at}[]"), grew),
        (None, None) => true,
        _ => false,
    }
}

/// The properties an event's file grew by since `earlier`, by their paths
/// in path order: each property it adds at its root or in an object
/// beneath it, through `properties` and `items`, that the object that
/// holds it does not require, as [`grown`] reads them; none where either
/// file holds no JSON object, or where it changed other than by growth
/// (a-released-schema-version-only-grows).
fn event_grown(earlier: &[u8], later: &[u8]) -> Option<Vec<String>> {
    let (earlier, later) = (object(earlier)?, object(later)?);
    let mut grew = Vec::new();
    grown(earlier.into(), later.into(), "", &mut grew).then(|| {
        grew.sort();
        grew
    })
}

/// What a version's shared definitions grew by since `earlier`: each
/// definition added to its `$defs`, and each property added in a
/// definition it held, as [`grown`] reads each definition, in the order of
/// the definitions' names, then of the properties' paths. With none
/// earlier, it is each definition of the `$defs` of `later`. It is none
/// where either file holds no JSON object or no object `$defs`, where a
/// member but `$defs` differs, or where a definition is removed or
/// changed other than by growth (a-released-schema-version-only-grows).
fn shared_grown(earlier: Option<&[u8]>, later: &[u8]) -> Option<Vec<Grew>> {
    let definitions = |members: &mut Map<String, Value>| match members.remove("$defs") {
        Some(Value::Object(definitions)) => Some(definitions),
        _ => None,
    };
    let mut later = object(later)?;
    let Some(earlier) = earlier else {
        let mut names: Vec<String> = definitions(&mut later)?.keys().cloned().collect();
        names.sort();
        return Some(names.into_iter().map(Grew::Definition).collect());
    };
    let mut earlier = object(earlier)?;
    if earlier == later {
        return Some(Vec::new());
    }
    let (was, mut is) = (definitions(&mut earlier)?, definitions(&mut later)?);
    if earlier != later {
        return None;
    }
    let mut grew: Vec<(String, Option<String>)> = Vec::new();
    for (definition, was) in was {
        let is = is.remove(&definition)?;
        let mut properties = Vec::new();
        if !grown(was, is, "", &mut properties) {
            return None;
        }
        grew.extend(
            properties
                .into_iter()
                .map(|property| (definition.clone(), Some(property))),
        );
    }
    grew.extend(is.into_iter().map(|(definition, _)| (definition, None)));
    grew.sort();
    Some(
        grew.into_iter()
            .map(|(definition, property)| match property {
                Some(property) => Grew::DefinitionProperty {
                    definition,
                    property,
                },
                None => Grew::Definition(definition),
            })
            .collect(),
    )
}

/// How a file of a carried version is held, by its role: an event's file
/// and the shared definitions are the same where they hold the same JSON
/// value once their notes are taken out, and grow as [`event_grown`] and
/// [`shared_grown`] give, at their roots and in each object beneath them;
/// an event's file added grows by the event; any other file is held byte
/// for byte.
/// The growths, or how it changed.
fn held(file: &str, before: Option<&[u8]>, after: Option<&[u8]>) -> Result<Vec<Grew>, Changed> {
    let (role, stem) = (role(file), event_stem(file).unwrap_or(file));
    match (before, after) {
        (Some(was), Some(is)) if was == is => Ok(Vec::new()),
        (Some(_), None) => Err(Changed::Removed),
        (None, None) => Ok(Vec::new()),
        (was, Some(is)) => match (role, was) {
            (Role::Event, None) => Ok(vec![Grew::Event(stem.to_string())]),
            (Role::Event, Some(was)) => {
                let added = event_grown(was, is).ok_or(Changed::Differs)?;
                Ok(added
                    .into_iter()
                    .map(|property| Grew::Property {
                        event: stem.to_string(),
                        property,
                    })
                    .collect())
            }
            (Role::Shared, was) => match shared_grown(was, is) {
                Some(grew) => Ok(grew),
                None if was.is_none() => Err(Changed::Added),
                None => Err(Changed::Differs),
            },
            (Role::Other, None) => Err(Changed::Added),
            (Role::Other, Some(_)) => Err(Changed::Differs),
        },
    }
}

/// Holds `now`, the schema's folder, to `carried`, the schema's folder at
/// the stable release before, named `release` as its caller gave it. Each
/// version of `carried` that holds a file is compared, file for file, and
/// passes where it only grew: each file it held is the same or grew, and
/// each file added is an event's or shared definitions. No other version
/// is compared, and no entry that is no version
/// (a-released-schema-version-only-grows,
/// weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
pub(crate) fn hold(now: &Tree, carried: &Tree, release: &str) -> Stable {
    let held_versions = versions(carried);
    let mut stable = Stable {
        versions: held_versions.keys().copied().collect(),
        ..Stable::default()
    };
    for (number, before) in held_versions {
        let folder = format!("v{number}");
        let holds = now
            .children("")
            .into_iter()
            .any(|(name, entry)| name == folder && matches!(entry, Entry::Folder));
        if !holds {
            stable.changes.push(Change {
                version: number,
                release: release.to_string(),
                file: None,
                how: Changed::Removed,
            });
            continue;
        }
        let after = now.files_in(&folder);
        let mut files: Vec<&str> = before.keys().chain(after.keys()).copied().collect();
        files.sort_by_key(|file| (role(file), *file));
        files.dedup();
        for file in files {
            match held(file, before.get(file).copied(), after.get(file).copied()) {
                Ok(grew) => stable.grown.extend(grew.into_iter().map(|grew| Growth {
                    version: number,
                    grew,
                })),
                Err(how) => stable.changes.push(Change {
                    version: number,
                    release: release.to_string(),
                    file: Some(file.to_string()),
                    how,
                }),
            }
        }
    }
    stable
}

/// Holds the schema's folder at `schema_dir`, the release that is
/// promoted, to the stable release before it, which `release` names as a
/// revision of the git repository that holds the folder: a tag, a branch
/// or a commit's id. Each version that the stable release carries at the
/// folder's path in that repository only grows there, as [`Stable`] gives
/// each change and each growth; no other version is compared. It reads
/// only that local repository, and writes nothing
/// (a-released-schema-version-only-grows,
/// weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
///
/// A folder that cannot be read is [`Failure::Read`]. Where the folder lies
/// in no git repository, git cannot be run, `release` names no commit, or
/// its tree cannot be read, it is [`Failure::Repository`], with no change.
pub fn stable(schema_dir: &Path, release: &str) -> Result<Stable, Failure> {
    let now = read_schema(schema_dir).map_err(Failure::Read)?;
    let carried = read_release(schema_dir, release).map_err(|why| Failure::Repository {
        folder: schema_dir.to_path_buf(),
        revision: release.to_string(),
        why,
    })?;
    Ok(hold(&now, &carried, release))
}
