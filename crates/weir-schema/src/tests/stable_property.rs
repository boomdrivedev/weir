//! The stable check over every pair of folders, one property test
//! (a-rule-over-every-input-is-one-property-test): it gives no difference
//! exactly where each version of the stable release's folder is, in the
//! schema's folder, file for file and byte for byte as that release held
//! it (a-released-schema-version-never-changes,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).

use std::collections::BTreeMap;

use proptest::prelude::*;

use crate::stable::hold;
use crate::Tree;

/// The root folders a generated folder may hold, and the number of each
/// that is a version: `v01` and `examples` are none.
const FOLDERS: [(&str, Option<u32>); 5] = [
    ("v1", Some(1)),
    ("v2", Some(2)),
    ("v10", Some(10)),
    ("v01", None),
    ("examples", None),
];

/// The files a generated folder's root folders may hold, by their paths in
/// the root folder.
const FILES: [&str; 5] = [
    "NoteWritten.schema.json",
    "NoteArchived.schema.json",
    "shared.schema.json",
    "notes.txt",
    "more/NoteWritten.schema.json",
];

/// A folder as generated: each file's bytes by its path in the folder.
type Folder = BTreeMap<String, Vec<u8>>;

/// A few bytes from a small set, so that two files often hold the same.
fn bytes() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(0..3u8, 0..3)
}

fn path() -> impl Strategy<Value = String> {
    (0..FOLDERS.len(), 0..FILES.len())
        .prop_map(|(folder, file)| format!("{}/{}", FOLDERS[folder].0, FILES[file]))
}

/// A folder of some versions of some files, with or without a file beside
/// them.
fn folder() -> impl Strategy<Value = Folder> {
    (
        prop::collection::btree_map(path(), bytes(), 0..8),
        prop::option::of(bytes()),
    )
        .prop_map(|(mut files, readme)| {
            if let Some(readme) = readme {
                files.insert("README.md".to_string(), readme);
            }
            files
        })
}

/// One edit of a folder.
#[derive(Clone, Debug)]
enum Edit {
    /// A file written, added or changed.
    Write(String, Vec<u8>),
    /// A file removed, where the folder holds it.
    Remove(String),
    /// A root folder removed whole.
    RemoveFolder(usize),
}

fn edit() -> impl Strategy<Value = Edit> {
    prop_oneof![
        (path(), bytes()).prop_map(|(path, bytes)| Edit::Write(path, bytes)),
        bytes().prop_map(|bytes| Edit::Write("README.md".to_string(), bytes)),
        path().prop_map(Edit::Remove),
        (0..FOLDERS.len()).prop_map(Edit::RemoveFolder),
    ]
}

/// The stable release's folder and the schema's folder: one generated on
/// its own, or the release's folder with a few edits, none among them.
fn folders() -> impl Strategy<Value = (Folder, Folder)> {
    prop_oneof![
        (folder(), folder()),
        (folder(), prop::collection::vec(edit(), 0..3)).prop_map(|(release, edits)| {
            let mut now = release.clone();
            for edit in edits {
                match edit {
                    Edit::Write(path, bytes) => {
                        now.insert(path, bytes);
                    }
                    Edit::Remove(path) => {
                        now.remove(&path);
                    }
                    Edit::RemoveFolder(folder) => {
                        let prefix = format!("{}/", FOLDERS[folder].0);
                        now.retain(|path, _| !path.starts_with(&prefix));
                    }
                }
            }
            (release, now)
        }),
    ]
}

fn tree(folder: &Folder) -> Tree {
    folder.iter().fold(Tree::new(), |tree, (path, bytes)| {
        tree.file(path, bytes.clone())
    })
}

/// The files of `folder` under the root folder `name`.
fn under<'a>(folder: &'a Folder, name: &str) -> Vec<(&'a String, &'a Vec<u8>)> {
    let prefix = format!("{name}/");
    folder
        .iter()
        .filter(|(path, _)| path.starts_with(&prefix))
        .collect()
}

proptest! {
    #[test]
    fn any_two_folders((release, now) in folders()) {
        let carried: Vec<(&str, u32)> = FOLDERS
            .iter()
            .filter_map(|(name, number)| Some((*name, (*number)?)))
            .filter(|(name, _)| !under(&release, name).is_empty())
            .collect();
        let alike = carried
            .iter()
            .all(|(name, _)| under(&release, name) == under(&now, name));
        let stable = hold(&tree(&now), &tree(&release), "v0.1.0");
        prop_assert_eq!(stable.changes.is_empty(), alike, "{:#?}", stable.changes);
        let mut numbers: Vec<u32> = carried.iter().map(|(_, number)| *number).collect();
        numbers.sort_unstable();
        prop_assert_eq!(stable.versions, numbers);
    }
}
