//! The set compare over every pair of sets, one property test
//! (a-rule-over-every-input-is-one-property-test): it gives no difference
//! exactly where each version of each schema of the stable set is, in the
//! candidate, file for file and byte for byte as the stable set held it
//! (a-released-schema-version-never-changes).

use std::collections::BTreeMap;

use proptest::prelude::*;

use crate::{compare_sets, Set, Tree};

/// The schemas a generated set may hold, by their paths: one of them in a
/// folder of another that is none of its versions.
const SCHEMAS: [&str; 4] = [
    "calls/host",
    "stores/notes",
    "stores/notes/examples",
    "stores/tasks",
];

/// The folders a generated schema may hold, and the number of each that is
/// a version: `v01` and `examples` are none.
const FOLDERS: [(&str, Option<u32>); 5] = [
    ("v1", Some(1)),
    ("v2", Some(2)),
    ("v10", Some(10)),
    ("v01", None),
    ("examples", None),
];

/// The files a generated schema's folders may hold, by their paths in the
/// folder.
const FILES: [&str; 3] = [
    "NoteWritten.schema.json",
    "shared.schema.json",
    "more/NoteWritten.schema.json",
];

/// A set as generated: each file's bytes by its path in the set.
type Files = BTreeMap<String, Vec<u8>>;

/// A few bytes from a small set, so that two files often hold the same.
fn bytes() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(0..3u8, 0..3)
}

/// A path of a set: a file of a schema's folder, a schema's `marks.json`,
/// or the set's `LICENSE`.
fn path() -> impl Strategy<Value = String> {
    prop_oneof![
        4 => (0..SCHEMAS.len(), 0..FOLDERS.len(), 0..FILES.len()).prop_map(
            |(schema, folder, file)| {
                format!("{}/{}/{}", SCHEMAS[schema], FOLDERS[folder].0, FILES[file])
            }
        ),
        1 => (0..SCHEMAS.len()).prop_map(|schema| format!("{}/marks.json", SCHEMAS[schema])),
        1 => Just("LICENSE".to_string()),
    ]
}

fn set() -> impl Strategy<Value = Files> {
    prop::collection::btree_map(path(), bytes(), 0..10)
}

/// One edit of a set.
#[derive(Clone, Debug)]
enum Edit {
    /// A file written, added or changed.
    Write(String, Vec<u8>),
    /// A file removed, where the set holds it.
    Remove(String),
    /// A folder of a schema removed whole.
    RemoveFolder(usize, usize),
    /// A schema removed whole, with each schema in it.
    RemoveSchema(usize),
}

fn edit() -> impl Strategy<Value = Edit> {
    prop_oneof![
        (path(), bytes()).prop_map(|(path, bytes)| Edit::Write(path, bytes)),
        path().prop_map(Edit::Remove),
        (0..SCHEMAS.len(), 0..FOLDERS.len())
            .prop_map(|(schema, folder)| Edit::RemoveFolder(schema, folder)),
        (0..SCHEMAS.len()).prop_map(Edit::RemoveSchema),
    ]
}

/// The stable set and the candidate: one generated on its own, or the
/// stable set with a few edits, none among them.
fn sets() -> impl Strategy<Value = (Files, Files)> {
    prop_oneof![
        (set(), set()),
        (set(), prop::collection::vec(edit(), 0..3)).prop_map(|(stable, edits)| {
            let mut candidate = stable.clone();
            for edit in edits {
                let prefix = match edit {
                    Edit::Write(path, bytes) => {
                        candidate.insert(path, bytes);
                        continue;
                    }
                    Edit::Remove(path) => {
                        candidate.remove(&path);
                        continue;
                    }
                    Edit::RemoveFolder(schema, folder) => {
                        format!("{}/{}/", SCHEMAS[schema], FOLDERS[folder].0)
                    }
                    Edit::RemoveSchema(schema) => format!("{}/", SCHEMAS[schema]),
                };
                candidate.retain(|path, _| !path.starts_with(&prefix));
            }
            (stable, candidate)
        }),
    ]
}

fn tree(files: &Files) -> Tree {
    files.iter().fold(Tree::new(), |tree, (path, bytes)| {
        tree.file(path, bytes.clone())
    })
}

/// The files of `files` under the folder `folder`.
fn under<'a>(files: &'a Files, folder: &str) -> Vec<(&'a String, &'a Vec<u8>)> {
    let prefix = format!("{folder}/");
    files
        .iter()
        .filter(|(path, _)| path.starts_with(&prefix))
        .collect()
}

proptest! {
    #[test]
    fn any_two_sets((stable, candidate) in sets()) {
        let mut held: Vec<(String, u32)> = Vec::new();
        for schema in SCHEMAS {
            for (folder, number) in FOLDERS {
                let Some(number) = number else { continue };
                if !under(&stable, &format!("{schema}/{folder}")).is_empty() {
                    held.push((schema.to_string(), number));
                }
            }
        }
        held.sort();
        let kept = held.iter().all(|(schema, number)| {
            let folder = format!("{schema}/v{number}");
            under(&stable, &folder) == under(&candidate, &folder)
        });
        let compared = compare_sets(
            &Set::new(tree(&stable)),
            "the stable one",
            &Set::new(tree(&candidate)),
        );
        prop_assert_eq!(compared.changes.is_empty(), kept, "{:#?}", compared.changes);
        prop_assert_eq!(compared.versions, held);
    }
}
