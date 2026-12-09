//! Each version of a store's schema that a release carries, held to the
//! folder that the first release to carry it had
//! (a-released-schema-version-never-changes,
//! weir-schema-holds-each-released-version-to-its-first-release-tag-through-git).

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use crate::check::{event_stem, version_number, SHARED};
use crate::compare::Failure;
use crate::git;
use crate::tree::{read_schema, Tree};

/// A release's tag, `v<major>.<minor>.<patch>`, with its three numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tag {
    /// The tag's name, as git gives it.
    pub name: String,
    /// Its major, minor and patch numbers, in that order.
    pub numbers: [u64; 3],
}

impl Tag {
    /// `name` read as a release's tag: `v` and three whole numbers joined
    /// by dots, each written with no leading zero. Any other tag is no
    /// release: a pre-release, a number with a leading zero, two numbers or
    /// four, or a tag with no `v`.
    pub(crate) fn parse(name: &str) -> Option<Tag> {
        let mut parts = name.strip_prefix('v')?.split('.');
        let mut numbers = [0; 3];
        for number in &mut numbers {
            *number = whole(parts.next()?)?;
        }
        parts.next().is_none().then(|| Tag {
            name: name.to_string(),
            numbers,
        })
    }
}

/// A whole number written with no leading zero, `0` itself among them.
fn whole(digits: &str) -> Option<u64> {
    let leading_zero = digits.len() > 1 && digits.starts_with('0');
    if digits.is_empty() || leading_zero || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// The releases among the tags `names`, in the order of their numbers:
/// major, then minor, then patch, each as a number.
pub(crate) fn releases<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<Tag> {
    let mut releases: Vec<Tag> = names.into_iter().filter_map(Tag::parse).collect();
    releases.sort_by_key(|tag| tag.numbers);
    releases
}

/// One release: its tag, and the schema's folder as that release held it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Release {
    /// The release's tag.
    pub tag: Tag,
    /// The schema's folder at the tag, at the path it has now.
    pub tree: Tree,
}

/// What the released check found: each version that a release holds, with
/// its first release, and each difference from it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Released {
    /// Each version that a release holds, with the tag of its first
    /// release, in the order of the versions' numbers: what the schema's
    /// folder was held to.
    pub versions: Vec<ReleasedVersion>,
    /// Each difference, in the order of the versions' numbers, then of the
    /// files' names, a version's shared definitions first. None means each
    /// released version is as its first release held it.
    pub changes: Vec<Change>,
}

/// A version that a release holds, and the tag of the first release, in
/// the releases' order, that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleasedVersion {
    /// The version's number, `<N>` of its folder `v<N>`.
    pub number: u32,
    /// The tag of its first release.
    pub release: String,
}

/// One difference between a released version's folder now and as its
/// first release held it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The version's number.
    pub version: u32,
    /// The tag of the version's first release.
    pub release: String,
    /// The file, by its path in the version's folder; none where the
    /// schema's folder no longer holds the version.
    pub file: Option<String>,
    /// How it differs.
    pub how: ChangeKind,
}

/// How a file of a released version differs from its first release's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    /// The folder holds it, and the first release did not.
    Added,
    /// The first release held it, and the folder does not.
    Removed,
    /// Both hold it, with other bytes.
    Changed,
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (number, tag) = (self.version, &self.release);
        let Some(file) = &self.file else {
            return write!(f, "version {number}: removed, though {tag} carries it");
        };
        let since = format!("since {tag}, the first release that carries it");
        if file == SHARED {
            let how = match self.how {
                ChangeKind::Added => "added",
                ChangeKind::Removed => "removed",
                ChangeKind::Changed => "changed",
            };
            return write!(
                f,
                "the shared definitions of version {number}: {how} {since}"
            );
        }
        let name = match event_stem(file) {
            Some(event) if !file.contains('/') => format!("v{number}.{event}"),
            _ => format!("v{number}/{file}"),
        };
        let how = match self.how {
            ChangeKind::Added => "added to",
            ChangeKind::Removed => "removed from",
            ChangeKind::Changed => "changed in",
        };
        write!(f, "{name}: {how} version {number} {since}")
    }
}

/// Each file under a version's folder `v<N>` in `tree`, by the version's
/// number and then by the file's path in the version's folder. A version
/// is held where a file lies under its folder; an entry at the root that
/// is no version is left out.
fn by_version(tree: &Tree) -> BTreeMap<u32, BTreeMap<&str, &[u8]>> {
    let mut versions: BTreeMap<u32, BTreeMap<&str, &[u8]>> = BTreeMap::new();
    for (path, bytes) in tree.files() {
        let Some((folder, file)) = path.split_once('/') else {
            continue;
        };
        if let Some(number) = version_number(folder) {
            versions.entry(number).or_default().insert(file, bytes);
        }
    }
    versions
}

/// Holds the schema's folder `now` to `releases`, in any order: each
/// version that a release holds is compared, byte for byte, with its folder
/// at its first release, the first in the order of the releases' numbers
/// whose folder holds a file under it. A later release changes nothing, and
/// a version that no release holds is not compared. It starts no process
/// and reads no disk.
pub(crate) fn hold(now: &Tree, releases: &[Release]) -> Released {
    let mut ordered: Vec<&Release> = releases.iter().collect();
    ordered.sort_by_key(|release| release.tag.numbers);
    let mut first: BTreeMap<u32, (&str, BTreeMap<&str, &[u8]>)> = BTreeMap::new();
    for release in ordered {
        for (number, files) in by_version(&release.tree) {
            first
                .entry(number)
                .or_insert((release.tag.name.as_str(), files));
        }
    }
    let held = by_version(now);
    let mut answer = Released::default();
    for (number, (tag, then)) in first {
        answer.versions.push(ReleasedVersion {
            number,
            release: tag.to_string(),
        });
        let change = |file: Option<&str>, how| Change {
            version: number,
            release: tag.to_string(),
            file: file.map(str::to_string),
            how,
        };
        let Some(files) = held.get(&number) else {
            answer.changes.push(change(None, ChangeKind::Removed));
            continue;
        };
        let mut names: Vec<&str> = then.keys().chain(files.keys()).copied().collect();
        names.sort_by_key(|name| (*name != SHARED, *name));
        names.dedup();
        for name in names {
            let how = match (then.get(name), files.get(name)) {
                (Some(was), Some(is)) if was == is => continue,
                (Some(_), Some(_)) => ChangeKind::Changed,
                (Some(_), None) => ChangeKind::Removed,
                (None, _) => ChangeKind::Added,
            };
            answer.changes.push(change(Some(name), how));
        }
    }
    answer
}

/// Holds each version of the store's schema at `schema_dir` that a release
/// carries to its folder at the first release that carries it, byte for
/// byte, and writes nothing. A release is a tag `v<major>.<minor>.<patch>`
/// of the git repository that holds the folder, read through the `git` on
/// the caller's `PATH`, at the path the folder has in it now
/// (a-released-schema-version-never-changes,
/// weir-schema-holds-each-released-version-to-its-first-release-tag-through-git).
/// It judges no keyword: the schema's form is `check_schema`'s. A folder
/// that cannot be read is [`Failure::Read`]; one in no repository, a `git`
/// that cannot be run, or a release whose tree cannot be read, is
/// [`Failure::Repository`].
pub fn released(schema_dir: &Path) -> Result<Released, Failure> {
    let now = read_schema(schema_dir).map_err(Failure::Read)?;
    let releases = git::releases(schema_dir)
        .map_err(|words| Failure::Repository(schema_dir.to_path_buf(), words))?;
    Ok(hold(&now, &releases))
}
