//! The stable check: each version of a store's schema that the stable
//! release before carries, held to that release's folder byte for byte
//! (a-released-schema-version-never-changes,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use crate::check::{event_stem, version_number, SHARED};
use crate::compare::Failure;
use crate::release::read_release;
use crate::tree::{read_schema, Entry, Tree};

/// The answer of the stable check: each version that the stable release
/// before carries, and each way the schema's folder differs from it
/// (weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stable {
    /// The number of each version that the stable release before carries,
    /// from the lowest: what the check held the schema's folder to.
    pub versions: Vec<u32>,
    /// Each difference, in the order of their versions' numbers, then of
    /// the names each gives its file: a version's shared definitions, then
    /// its events by name, then its other files by their paths. None means
    /// each carried version is as the stable release before held it.
    pub changes: Vec<Change>,
}

/// One way a version that the stable release before carries differs from
/// that release's folder.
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

/// How a file of a carried version changed since the stable release before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Changed {
    /// The schema's folder holds it, and the stable release did not.
    Added,
    /// The stable release held it, and the schema's folder does not; or,
    /// with no file, the schema's folder holds the version no longer.
    Removed,
    /// Both hold it, with other bytes.
    Differs,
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

/// Holds `now`, the schema's folder, to `carried`, the schema's folder at
/// the stable release before, named `release` as its caller gave it. Each
/// version of `carried` that holds a file is compared, file for file and
/// byte for byte; no other version, and no entry that is no version
/// (weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
pub(crate) fn hold(now: &Tree, carried: &Tree, release: &str) -> Stable {
    let held = versions(carried);
    let mut stable = Stable {
        versions: held.keys().copied().collect(),
        changes: Vec::new(),
    };
    for (number, before) in held {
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
            let how = match (before.get(file), after.get(file)) {
                (Some(was), Some(is)) if was == is => continue,
                (Some(_), Some(_)) => Changed::Differs,
                (Some(_), None) => Changed::Removed,
                (None, _) => Changed::Added,
            };
            stable.changes.push(Change {
                version: number,
                release: release.to_string(),
                file: Some(file.to_string()),
                how,
            });
        }
    }
    stable
}

/// Holds the schema's folder at `schema_dir`, the release that is
/// promoted, to the stable release before it, which `release` names as a
/// revision of the git repository that holds the folder: a tag, a branch
/// or a commit's id. Each version that the stable release carries at the
/// folder's path in that repository keeps its folder there, file for file
/// and byte for byte; no other version is compared. It reads only that
/// local repository, and writes nothing
/// (a-released-schema-version-never-changes,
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
