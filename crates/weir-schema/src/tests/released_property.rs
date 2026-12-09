//! The released check passes exactly where each version that a release
//! holds is as the first release that holds it held it, over generated
//! releases in shuffled tag order and generated folders
//! (a-released-schema-version-never-changes,
//! a-rule-over-every-input-is-one-property-test).

use std::collections::BTreeMap;

use proptest::prelude::*;

use crate::released::{hold, Release, Tag};
use crate::Tree;

/// The files a version's folder may hold.
const FILES: [&str; 4] = [
    "shared.schema.json",
    "NoteWritten.schema.json",
    "NoteArchived.schema.json",
    "notes.txt",
];

/// The bytes a file may hold.
const BYTES: [&str; 2] = [r#"{"type":"string"}"#, r#"{"type":"integer"}"#];

/// A version's folder: each file by its place among `FILES`, with its
/// bytes' place among `BYTES`. A folder that holds no file holds no
/// version.
type Folder = BTreeMap<usize, usize>;

/// A release as generated: its three numbers and its versions' folders.
type Generated = ([u64; 3], BTreeMap<u32, Folder>);

/// Where the schema's folder now takes one version from.
#[derive(Clone, Debug)]
enum Source {
    /// It holds no such version.
    Absent,
    /// The version as the release at this place, among the generated, held
    /// it.
    Release(usize),
    /// A folder of its own.
    Own(Folder),
}

fn folder() -> impl Strategy<Value = Folder> {
    prop::collection::btree_map(0..FILES.len(), 0..BYTES.len(), 0..=FILES.len())
}

/// Up to four releases, each with distinct numbers, whose tags' names sort
/// apart from their numbers, in shuffled order.
fn releases() -> impl Strategy<Value = Vec<Generated>> {
    prop::collection::btree_set((0u64..2, 0u64..12, 0u64..2), 0..5)
        .prop_flat_map(|numbers| {
            let folders = prop::collection::vec(
                prop::collection::btree_map(1u32..=3, folder(), 0..=3),
                numbers.len(),
            );
            (Just(numbers), folders)
        })
        .prop_map(|(numbers, folders)| {
            numbers
                .into_iter()
                .map(|(major, minor, patch)| [major, minor, patch])
                .zip(folders)
                .collect::<Vec<_>>()
        })
        .prop_shuffle()
}

fn source() -> impl Strategy<Value = Source> {
    prop_oneof![
        1 => Just(Source::Absent),
        4 => (0usize..4).prop_map(Source::Release),
        1 => folder().prop_map(Source::Own),
    ]
}

/// A tree of `versions`, with a root entry that is no version where `stray`
/// is set.
fn tree(versions: &BTreeMap<u32, Folder>, stray: bool) -> Tree {
    let mut tree = Tree::new();
    for (version, files) in versions {
        for (file, bytes) in files {
            tree = tree.file(&format!("v{version}/{}", FILES[*file]), BYTES[*bytes]);
        }
    }
    if stray {
        tree = tree
            .file("notes.txt", "notes")
            .file("v01/notes.txt", "notes");
    }
    tree
}

/// Whether each version that a release holds is, in `now`, as the first
/// release in the order of their numbers that holds it held it.
fn as_first_released(generated: &[Generated], now: &BTreeMap<u32, Folder>) -> bool {
    let mut ordered = generated.to_vec();
    ordered.sort_by_key(|(numbers, _)| *numbers);
    (1..=3).all(|version| {
        let first = ordered
            .iter()
            .find_map(|(_, versions)| versions.get(&version).filter(|folder| !folder.is_empty()));
        first.is_none_or(|first| now.get(&version) == Some(first))
    })
}

proptest! {
    #[test]
    fn any_history(
        generated in releases(),
        sources in prop::collection::vec(source(), 3),
        strays in (any::<bool>(), any::<bool>()),
    ) {
        let mut now = BTreeMap::new();
        for (version, source) in (1u32..).zip(&sources) {
            let folder = match source {
                Source::Absent => None,
                Source::Release(place) => generated
                    .get(place % generated.len().max(1))
                    .and_then(|(_, versions)| versions.get(&version).cloned()),
                Source::Own(folder) => Some(folder.clone()),
            };
            if let Some(folder) = folder.filter(|folder| !folder.is_empty()) {
                now.insert(version, folder);
            }
        }
        let releases: Vec<Release> = generated
            .iter()
            .map(|([major, minor, patch], versions)| Release {
                tag: Tag::parse(&format!("v{major}.{minor}.{patch}")).unwrap(),
                tree: tree(versions, strays.1),
            })
            .collect();
        let released = hold(&tree(&now, strays.0), &releases);
        prop_assert_eq!(
            released.changes.is_empty(),
            as_first_released(&generated, &now),
            "{:#?}",
            released.changes
        );
    }
}
