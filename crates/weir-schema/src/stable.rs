//! The stable check: each version of a store's schema that the stable
//! release before carries, held to that release's folder, where it only
//! grows: each file it held stays the same JSON value or grows by
//! properties that no event requires and by shared definitions, and the
//! version may gain an event's file. Each description, example and
//! comment of a schema is taken out of both files before they are
//! compared, so a change of a note alone passes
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
    /// as the changes are ordered, then of the properties' or the
    /// definitions' names.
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
    /// A property of an event that the event does not require.
    Property {
        /// The event, by its name.
        event: String,
        /// The property, by its name.
        property: String,
    },
    /// A definition of the version's shared definitions.
    Definition(String),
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

/// The names that `later`'s member `key` adds to `earlier`'s, in name
/// order, where both files hold JSON objects, each other member is the
/// same value in both, and the member is an object in both that holds each
/// entry of the earlier, the same; or none where the later changed other
/// than by growth. A member that `absent_is_empty` reads as none where a
/// file lacks it; otherwise a file that lacks it does not grow.
fn grown_by(earlier: &[u8], later: &[u8], key: &str, absent_is_empty: bool) -> Option<Vec<String>> {
    let (mut earlier, mut later) = (object(earlier)?, object(later)?);
    let entries = |members: &mut Map<String, Value>| match members.remove(key) {
        Some(Value::Object(entries)) => Some(entries),
        None if absent_is_empty => Some(Map::new()),
        _ => None,
    };
    let (was, is) = (entries(&mut earlier)?, entries(&mut later)?);
    if earlier != later || was.iter().any(|(name, value)| is.get(name) != Some(value)) {
        return None;
    }
    let mut added: Vec<String> = is
        .keys()
        .filter(|name| !was.contains_key(*name))
        .cloned()
        .collect();
    added.sort();
    Some(added)
}

/// The properties an event's file grew by since `earlier`: each property it
/// adds at its root that its `required`, an array or absent, does not name;
/// none where it changed other than by growth
/// (a-released-schema-version-only-grows).
fn event_grown(earlier: &[u8], later: &[u8]) -> Option<Vec<String>> {
    let added = grown_by(earlier, later, "properties", true)?;
    if added.is_empty() {
        return Some(added);
    }
    let required = match object(later)?.remove("required") {
        Some(Value::Array(names)) => names,
        None => Vec::new(),
        Some(_) => return None,
    };
    let named = |property: &String| required.iter().any(|name| name.as_str() == Some(property));
    (!added.iter().any(named)).then_some(added)
}

/// The definitions a version's shared definitions grew by since
/// `earlier`, or, with none earlier, each definition of the `$defs` of
/// `later`; none where they changed other than by growth, or where a file
/// added holds no object `$defs`.
fn shared_grown(earlier: Option<&[u8]>, later: &[u8]) -> Option<Vec<String>> {
    match earlier {
        Some(earlier) => grown_by(earlier, later, "$defs", false),
        None => match object(later)?.remove("$defs") {
            Some(Value::Object(definitions)) => {
                let mut names: Vec<String> = definitions.keys().cloned().collect();
                names.sort();
                Some(names)
            }
            _ => None,
        },
    }
}

/// How a file of a carried version is held, by its role: an event's file
/// and the shared definitions are the same where they hold the same JSON
/// value once their notes are taken out, and grow as [`event_grown`] and
/// [`shared_grown`] give; an event's
/// file added grows by the event; any other file is held byte for byte.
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
                Some(added) => Ok(added.into_iter().map(Grew::Definition).collect()),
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
