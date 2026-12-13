//! A schema's folder as read: each file's path in the folder and its bytes,
//! and each folder.

use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// A schema's folder as read: each entry by its path in the folder,
/// written with `/` and relative to the folder, so no output holds where
/// the folder lay.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tree {
    entries: BTreeMap<String, Entry>,
}

/// An entry of a [`Tree`]: a folder, or a file and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A folder.
    Folder,
    /// A file and its bytes.
    File(Vec<u8>),
}

impl Tree {
    /// An empty tree: the folder of a schema that holds nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// The tree with a file at `path` holding `bytes`, and each folder the
    /// path names above it.
    pub fn file(mut self, path: &str, bytes: impl Into<Vec<u8>>) -> Self {
        self.parents(path);
        self.entries
            .insert(path.to_string(), Entry::File(bytes.into()));
        self
    }

    /// The tree with a folder at `path`, and each folder above it.
    pub fn folder(mut self, path: &str) -> Self {
        self.parents(path);
        self.entries.insert(path.to_string(), Entry::Folder);
        self
    }

    fn parents(&mut self, path: &str) {
        let mut at = 0;
        while let Some(slash) = path[at..].find('/') {
            let parent = &path[..at + slash];
            self.entries.insert(parent.to_string(), Entry::Folder);
            at += slash + 1;
        }
    }

    /// Each file beneath the folder at `folder`, at any depth, by its path
    /// below it, in path order.
    pub(crate) fn files_in(&self, folder: &str) -> BTreeMap<&str, &[u8]> {
        self.entries
            .iter()
            .filter_map(|(path, entry)| {
                let below = path.strip_prefix(folder)?.strip_prefix('/')?;
                match entry {
                    Entry::File(bytes) => Some((below, bytes.as_slice())),
                    Entry::Folder => None,
                }
            })
            .collect()
    }

    /// Every file of the tree, by its path, in path order.
    pub(crate) fn all_files(&self) -> BTreeMap<&str, &[u8]> {
        self.entries
            .iter()
            .filter_map(|(path, entry)| match entry {
                Entry::File(bytes) => Some((path.as_str(), bytes.as_slice())),
                Entry::Folder => None,
            })
            .collect()
    }

    /// The tree of the folder at `folder`: each entry beneath it, by its path
    /// below it; an empty tree where it holds none.
    pub(crate) fn subtree(&self, folder: &str) -> Tree {
        let entries = self
            .entries
            .iter()
            .filter_map(|(path, entry)| {
                let below = path.strip_prefix(folder)?.strip_prefix('/')?;
                Some((below.to_string(), entry.clone()))
            })
            .collect();
        Tree { entries }
    }

    /// The entries directly in the folder at `folder`, or in the schema's
    /// folder itself where `folder` is empty, by name, in name order.
    pub fn children(&self, folder: &str) -> Vec<(&str, &Entry)> {
        self.entries
            .iter()
            .filter_map(|(path, entry)| {
                let name = if folder.is_empty() {
                    path.as_str()
                } else {
                    path.strip_prefix(folder)?.strip_prefix('/')?
                };
                (!name.contains('/')).then_some((name, entry))
            })
            .collect()
    }
}

/// A schema's folder, or a folder or file in it, that could not be read.
#[derive(Debug)]
pub struct ReadError {
    /// The path that could not be read, as the caller named the folder.
    pub path: PathBuf,
    /// Why.
    pub error: io::Error,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} cannot be read: {}", self.path.display(), self.error)
    }
}

impl std::error::Error for ReadError {}

/// Reads the schema's folder at `dir` into a [`Tree`]: every folder and
/// file beneath it, each by its path in the folder. It checks nothing.
pub fn read_schema(dir: &Path) -> Result<Tree, ReadError> {
    let mut tree = Tree::new();
    read_folder(dir, "", &mut tree)?;
    Ok(tree)
}

fn read_folder(dir: &Path, at: &str, tree: &mut Tree) -> Result<(), ReadError> {
    let failed = |path: &Path| {
        let path = path.to_path_buf();
        move |error| ReadError { path, error }
    };
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(failed(dir))? {
        let entry = entry.map_err(failed(dir))?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    for name in names {
        let path = dir.join(&name);
        let key = if at.is_empty() {
            name
        } else {
            format!("{at}/{name}")
        };
        if std::fs::metadata(&path).map_err(failed(&path))?.is_dir() {
            tree.entries.insert(key.clone(), Entry::Folder);
            read_folder(&path, &key, tree)?;
        } else {
            let bytes = std::fs::read(&path).map_err(failed(&path))?;
            tree.entries.insert(key, Entry::File(bytes));
        }
    }
    Ok(())
}
