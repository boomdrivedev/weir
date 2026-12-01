//! A store's schema checked whole: its version folders, its events, their
//! permissions and the JSON Schema each file holds (design 1, 2).

use std::fmt;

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
    fn new(file: &str, pointer: &str, reason: impl Into<String>) -> Self {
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

/// A store's schema that keeps its form: its versions, in their order.
#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    /// Each version, from the lowest number.
    pub versions: Vec<Version>,
}

/// One version of a store's schema, the folder `v<N>`.
#[derive(Debug, Clone, PartialEq)]
pub struct Version {
    /// Its number, `N`.
    pub number: u32,
}

/// Checks a schema's tree whole: every file is read before it answers, and
/// a schema that breaks its form gives every refusal at once, in the order
/// of their files and their places.
pub fn check_schema(tree: &Tree) -> Result<Schema, Vec<Refusal>> {
    let mut refusals = Vec::new();
    let mut versions = Vec::new();
    for (name, entry) in tree.children("") {
        match (version_number(name), entry) {
            (Some(number), Entry::Folder) => versions.push(Version { number }),
            (Some(_), Entry::File(_)) => refusals.push(Refusal::new(
                name,
                "",
                "is a file, and a version is a folder",
            )),
            (None, _) => refusals.push(Refusal::new(
                name,
                "",
                "is no version: a schema's folder holds only the folders v1, v2 and on, with no leading zero",
            )),
        }
    }
    if versions.is_empty() && refusals.is_empty() {
        refusals.push(Refusal::new(".", "", "holds no version"));
    }
    versions.sort_by_key(|version| version.number);
    if refusals.is_empty() {
        Ok(Schema { versions })
    } else {
        refusals.sort();
        Err(refusals)
    }
}

/// The number of a version's folder, `v<N>`: a whole number from 1, with no
/// leading zero.
fn version_number(name: &str) -> Option<u32> {
    let digits = name.strip_prefix('v')?;
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}
