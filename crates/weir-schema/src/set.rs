//! A schema set: the schemas of one version of their publisher, each a
//! folder of the set that holds version folders `v<N>`, read from a folder
//! (schema-set, weir-checks-and-publishes-each-schema-set).

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use crate::check::version_number;
use crate::stable::{hold, Change};
use crate::tree::{read_schema, Entry, ReadError, Tree};

/// A schema set as read: every file of it, and each schema it holds, by
/// its path in the set, in path order. A schema is a folder of the set,
/// outside a version's folder, that directly holds a folder `v<N>` with a
/// file beneath it; each such folder is one of its versions. The set's
/// own folder is none of its schemas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Set {
    tree: Tree,
    schemas: Vec<String>,
}

impl Set {
    /// The set that `tree` holds, its schemas found by walking it from its
    /// root into every folder but a version's.
    pub fn new(tree: Tree) -> Set {
        let mut schemas = Vec::new();
        for (name, entry) in tree.children("") {
            if matches!(entry, Entry::Folder) {
                walk(&tree, name, &mut schemas);
            }
        }
        schemas.sort();
        Set { tree, schemas }
    }

    /// Every file and folder of the set.
    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// The path of each schema of the set, in path order.
    pub fn schemas(&self) -> &[String] {
        &self.schemas
    }

    /// The number of each version of the schema at `schema`, from the
    /// lowest: none where the set holds no such schema.
    pub fn versions(&self, schema: &str) -> Vec<u32> {
        if !self.schemas.iter().any(|path| path == schema) {
            return Vec::new();
        }
        versions_in(&self.tree, schema)
    }

    /// Each file of version `version` of the schema at `schema`, by its
    /// path in the version's folder, in path order.
    pub fn files(&self, schema: &str, version: u32) -> BTreeMap<&str, &[u8]> {
        self.tree.files_in(&format!("{schema}/v{version}"))
    }

    /// Whether the set holds no version of any schema.
    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty()
    }
}

/// The number of each folder `v<N>` directly in `folder` that holds a file
/// beneath it, from the lowest.
fn versions_in(tree: &Tree, folder: &str) -> Vec<u32> {
    let mut numbers: Vec<u32> = tree
        .children(folder)
        .into_iter()
        .filter_map(|(name, entry)| {
            let number = version_number(name)?;
            let held = matches!(entry, Entry::Folder)
                && !tree.files_in(&format!("{folder}/{name}")).is_empty();
            held.then_some(number)
        })
        .collect();
    numbers.sort_unstable();
    numbers
}

/// Finds each schema at or below `folder`: `folder` itself where it holds
/// a version, then each folder in it but its versions.
fn walk(tree: &Tree, folder: &str, schemas: &mut Vec<String>) {
    let versions = versions_in(tree, folder);
    if !versions.is_empty() {
        schemas.push(folder.to_string());
    }
    for (name, entry) in tree.children(folder) {
        let is_version = version_number(name).is_some_and(|number| versions.contains(&number));
        if matches!(entry, Entry::Folder) && !is_version {
            walk(tree, &format!("{folder}/{name}"), schemas);
        }
    }
}

/// Reads the schema set in the folder at `dir`: every folder and file
/// beneath it, and each schema they hold. It checks nothing.
pub fn read_set(dir: &Path) -> Result<Set, ReadError> {
    read_schema(dir).map(Set::new)
}

/// The answer of the set compare: each version of each schema of the
/// stable set that it compared, and each way the candidate differs from
/// them (a-released-schema-version-never-changes).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetCompare {
    /// Each schema of the stable set, by its path, with each of its
    /// versions' numbers: in the order of the schemas' paths, then of the
    /// versions' numbers.
    pub versions: Vec<(String, u32)>,
    /// Each difference, in the order of the schemas' paths, then in the
    /// order the stable check gives a schema's. None means each version of
    /// the stable set is in the candidate as the stable set held it.
    pub changes: Vec<SetChange>,
}

/// One way the candidate differs from a version of a schema of the stable
/// set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetChange {
    /// The schema, by its path in the set.
    pub schema: String,
    /// The change, as the stable check names it, its release the stable
    /// set's name.
    pub change: Change,
}

impl fmt::Display for SetChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.schema)?;
        self.change.say(f, "the stable set")
    }
}

/// Holds `candidate` to `stable`, the stable set its caller names `name`:
/// each version of each schema of `stable` is held to the candidate's
/// folder at the same schema's path, an empty one where the candidate
/// holds none there, file for file and byte for byte, as the stable check
/// holds one schema's. No version that only the candidate holds is
/// compared, and no file that lies in no version
/// (a-released-schema-version-never-changes,
/// weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
pub fn compare_sets(stable: &Set, name: &str, candidate: &Set) -> SetCompare {
    let mut compared = SetCompare::default();
    for schema in stable.schemas() {
        let carried = stable.tree().subtree(schema);
        let now = candidate.tree().subtree(schema);
        let held = hold(&now, &carried, name);
        compared
            .versions
            .extend(held.versions.iter().map(|number| (schema.clone(), *number)));
        compared
            .changes
            .extend(held.changes.into_iter().map(|change| SetChange {
                schema: schema.clone(),
                change,
            }));
    }
    compared
}

/// The set at a branch's tip in its copy: the tip's commit, none where the
/// copy holds no such branch, and the set its files hold, one that holds
/// no version where there is no tip.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Head {
    /// The commit the copy's branch stands at.
    pub commit: Option<String>,
    /// The set at that commit.
    pub set: Set,
}

/// Why a branch's set, its history or its head's names could not be read
/// from its copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BranchError {
    /// The copy could not be read.
    Read(weir_branch::Failure),
    /// A file at a tip could not be read as text, named with the tip.
    File(weir_branch::TipError),
    /// The first line of the message of the commit at the branch's tip is
    /// no publish's.
    NotPublished {
        /// The commit.
        commit: String,
        /// Its message's first line.
        line: String,
    },
}

impl fmt::Display for BranchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BranchError::Read(failure) => failure.fmt(f),
            BranchError::File(error) => error.fmt(f),
            BranchError::NotPublished { commit, line } => write!(
                f,
                "the commit {commit} is no publish of a schema set: its message begins `{line}`"
            ),
        }
    }
}

impl std::error::Error for BranchError {}

/// The set that the files at `tip` hold. A file that is not UTF-8 fails,
/// naming the file and the tip, since a branch's files are text.
fn set_of(tip: &weir_branch::Tip) -> Result<Set, BranchError> {
    let files = tip.files("").map_err(BranchError::File)?;
    Ok(Set::new(
        files
            .into_iter()
            .fold(Tree::new(), |tree, (path, text)| tree.file(&path, text)),
    ))
}

/// Reads the set at `branch`'s tip in its copy, with no call to the remote
/// (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
/// A branch the copy does not hold gives no commit and a set that holds no
/// version.
pub fn set_at(branch: &weir_branch::Branch) -> Result<Head, BranchError> {
    match weir_branch::read(branch).map_err(BranchError::Read)? {
        Some(tip) => Ok(Head {
            commit: Some(tip.commit().to_string()),
            set: set_of(&tip)?,
        }),
        None => Ok(Head::default()),
    }
}

/// A version of a candidate stable set that no commit of the `beta`
/// branch held with the same files
/// (a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotHeld {
    /// The schema, by its path in the set.
    pub schema: String,
    /// The number of the version.
    pub version: u32,
}

impl fmt::Display for NotHeld {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: version {}: no set of the beta branch held it with these files",
            self.schema, self.version
        )
    }
}

/// Holds each version of each schema of `candidate`, a set to be marked
/// stable, to the history of `beta` in its copy, read with no call to the
/// remote: a version passes where some commit of that history holds the
/// same schema's version, file for file and byte for byte, and each other
/// gives one [`NotHeld`], in the order of the schemas' paths, then of the
/// versions' numbers. A branch the copy does not hold holds none
/// (a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta,
/// weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
pub fn beta_check(
    candidate: &Set,
    beta: &weir_branch::Branch,
) -> Result<Vec<NotHeld>, BranchError> {
    let mut wanted: Vec<NotHeld> = candidate
        .schemas()
        .iter()
        .flat_map(|schema| {
            candidate
                .versions(schema)
                .into_iter()
                .map(|version| NotHeld {
                    schema: schema.clone(),
                    version,
                })
        })
        .collect();
    if wanted.is_empty() {
        return Ok(wanted);
    }
    for tip in weir_branch::history(beta).map_err(BranchError::Read)? {
        let held = set_of(&tip)?;
        wanted.retain(|version| {
            let folder = format!("{}/v{}", version.schema, version.version);
            held.tree().files_in(&folder) != candidate.files(&version.schema, version.version)
        });
        if wanted.is_empty() {
            break;
        }
    }
    Ok(wanted)
}
