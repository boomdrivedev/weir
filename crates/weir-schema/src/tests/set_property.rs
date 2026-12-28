//! The set compare over every pair of sets, one property test
//! (a-rule-over-every-input-is-one-property-test): over a stable set and a
//! candidate whose schemas' folders are generated from models of their
//! events, shared definitions and other files, each schema noted or not
//! and each event marked skippable or not, and edits that change a note or
//! a mark among others, it gives no difference
//! exactly where the oracle over the models says each version of each
//! schema of the stable set only grew, and gives exactly the oracle's
//! growths, each with its schema, in order
//! (a-released-schema-version-only-grows).

use std::collections::BTreeMap;

use proptest::prelude::*;

use super::grown::{self, carried, folder, grown, raw, write, Folder};
use crate::{compare_sets, Set, SetGrowth, Tree};

/// The schemas a generated set may hold, by their paths, in path order:
/// one of them in a folder of another that is none of its versions.
const SCHEMAS: [&str; 4] = [
    "calls/host",
    "stores/notes",
    "stores/notes/examples",
    "stores/tasks",
];

/// A set as generated: each schema's folder, by the schema's index in
/// [`SCHEMAS`], and the bytes of the set's `LICENSE`, where it holds one.
#[derive(Clone, Debug, Default)]
struct Model {
    schemas: BTreeMap<usize, Folder>,
    license: Option<Vec<u8>>,
}

fn set() -> impl Strategy<Value = Model> {
    (
        prop::collection::btree_map(0..SCHEMAS.len(), folder(), 0..4),
        prop::option::of(raw()),
    )
        .prop_map(|(schemas, license)| Model { schemas, license })
}

/// One edit of a set.
#[derive(Clone, Debug)]
enum Edit {
    /// An edit of a schema's folder, an empty one where the set holds none.
    Schema(usize, grown::Edit),
    /// A schema added whole, in place of any there.
    AddSchema(usize, Folder),
    /// A schema removed whole, with each schema in it.
    RemoveSchema(usize),
    /// The set's `LICENSE` written.
    License(Vec<u8>),
}

fn edit() -> impl Strategy<Value = Edit> {
    prop_oneof![
        6 => (0..SCHEMAS.len(), grown::edit()).prop_map(|(schema, edit)| Edit::Schema(schema, edit)),
        1 => (0..SCHEMAS.len(), folder()).prop_map(|(schema, folder)| Edit::AddSchema(schema, folder)),
        1 => (0..SCHEMAS.len()).prop_map(Edit::RemoveSchema),
        1 => raw().prop_map(Edit::License),
    ]
}

/// The stable set and the candidate: one generated on its own, or the
/// stable set with a few edits, none among them.
fn sets() -> impl Strategy<Value = (Model, Model)> {
    prop_oneof![
        1 => (set(), set()),
        4 => (set(), prop::collection::vec(edit(), 0..4)).prop_map(|(stable, edits)| {
            let mut candidate = stable.clone();
            for edit in edits {
                match edit {
                    Edit::Schema(schema, edit) => {
                        edit.apply(candidate.schemas.entry(schema).or_default());
                    }
                    Edit::AddSchema(schema, folder) => {
                        candidate.schemas.insert(schema, folder);
                    }
                    Edit::RemoveSchema(schema) => {
                        let inside = format!("{}/", SCHEMAS[schema]);
                        candidate.schemas.retain(|held, _| {
                            *held != schema && !SCHEMAS[*held].starts_with(&inside)
                        });
                    }
                    Edit::License(bytes) => candidate.license = Some(bytes),
                }
            }
            (stable, candidate)
        }),
    ]
}

fn tree(model: &Model) -> Tree {
    let tree = model.license.iter().fold(Tree::new(), |tree, license| {
        tree.file("LICENSE", license.clone())
    });
    model.schemas.iter().fold(tree, |tree, (schema, folder)| {
        write(tree, &format!("{}/", SCHEMAS[*schema]), folder)
    })
}

proptest! {
    #[test]
    fn any_two_sets((stable, candidate) in sets()) {
        let none = Folder::new();
        let mut held = Vec::new();
        let mut only_grew = true;
        let mut growths = Vec::new();
        for (index, schema) in SCHEMAS.iter().enumerate() {
            let release = stable.schemas.get(&index).unwrap_or(&none);
            let now = candidate.schemas.get(&index).unwrap_or(&none);
            let (only, grew) = grown(release, now);
            only_grew &= only;
            growths.extend(grew.into_iter().map(|growth| SetGrowth {
                schema: schema.to_string(),
                growth,
            }));
            held.extend(carried(release).into_iter().map(|number| (schema.to_string(), number)));
        }
        let compared = compare_sets(
            &Set::new(tree(&stable)),
            "the stable one",
            &Set::new(tree(&candidate)),
        );
        prop_assert_eq!(compared.changes.is_empty(), only_grew, "{:#?}", compared.changes);
        prop_assert_eq!(compared.grown, growths);
        prop_assert_eq!(compared.versions, held);
    }
}
