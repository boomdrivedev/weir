//! A schema set: the schemas of one version of their publisher, each a
//! folder of the set that holds version folders `v<N>`, read from a folder
//! (schema-set, weir-checks-and-publishes-each-schema-set).

use std::collections::BTreeMap;
use std::path::Path;

use crate::check::version_number;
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
