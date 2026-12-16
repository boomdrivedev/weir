//! A tool's build at each opening of a store: its name, the builds that
//! weir refuses, and the table `build` whose default names it
//! (every-copy-of-a-stores-tables-names-the-build-that-filled-them,
//! a-copy-names-its-build-by-the-default-of-an-empty-build-table,
//! a-stores-build-is-a-digest-of-the-code-that-fills-its-tables,
//! a-rule-over-every-input-is-one-property-test).

use std::path::Path;

use livestore::Store;
use livestore_schema::{Column, SchemaBuilder, Table};
use proptest::prelude::*;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::commit::notes_of;
use super::{build, folders, note, runtime, schema, spoken};
use crate::store::{open, Build, OpenError, OpenStore, Opening, STORES};

/// Opens `notes_local` with the folders of `root`, `schema` and `build`,
/// with no `host.toml` and no sync of its own.
async fn notes_with(
    root: &Path,
    schema: SchemaBuilder,
    build: Build,
    tasks: &TaskTracker,
) -> Result<OpenStore, OpenError> {
    open(
        Opening::new(&folders(root), "notes", "local", schema, spoken(), build),
        tasks,
        CancellationToken::new(),
    )
    .await
}

/// The refusal of opening `notes_local` with the folders of a scratch
/// folder, `schema` and `build`, once it is clear that neither folder
/// holds `stores/notes_local/`.
fn refused(schema: SchemaBuilder, build: Build) -> OpenError {
    let root = tempfile::tempdir().unwrap();
    let refused = runtime().block_on(async {
        let tasks = TaskTracker::new();
        notes_with(root.path(), schema, build, &tasks)
            .await
            .expect_err("the opening is refused")
    });
    let made = folders(root.path());
    for folder in [made.data, made.state] {
        assert!(
            !folder.join(STORES).join("notes_local").exists(),
            "{} was made",
            folder.display()
        );
    }
    refused
}

/// The rows of the table `build`, and the default of its column `name` as
/// SQLite's `pragma_table_info('build')` gives it.
fn build_table(store: &Store) -> (usize, String) {
    let rows = store
        .query_raw(r#"select * from "build""#, &[])
        .expect("the table build reads")
        .len();
    let default = store
        .query_raw(
            "select dflt_value from pragma_table_info('build') where name = 'name'",
            &[],
        )
        .expect("the table's columns read");
    let [column] = default.as_slice() else {
        panic!("the table build has no one column name: {default:?}");
    };
    let default = column["dflt_value"]
        .as_str()
        .expect("a default as text")
        .to_string();
    (rows, default)
}

#[test]
fn a_builds_name() {
    let build = Build::new(
        "47799db3",
        "rustc 1.91.0 (f8297e351 2025-10-28) for aarch64-apple-darwin",
    );
    assert_eq!(
        build.name(),
        "revision 47799db3, built by rustc 1.91.0 (f8297e351 2025-10-28) for aarch64-apple-darwin"
    );
    assert!(build.fits().is_ok(), "{:?}", build.fits());
}

/// A revision or a built by: an empty text, a text with a `'`, a text with
/// a control character, a text with neither, and any text at all.
fn part() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        "\\PC{0,12}'\\PC{0,12}",
        "\\PC{0,12}\\p{Cc}\\PC{0,12}",
        "\\PC{1,24}",
        any::<String>(),
    ]
}

/// Whether `text` is a part that names code: not empty, with no `'` and
/// no control character.
fn names_code(text: &str) -> bool {
    !text.is_empty() && !text.contains('\'') && !text.chars().any(char::is_control)
}

proptest! {
    #[test]
    fn every_revision_and_every_built_by(revision in part(), built_by in part()) {
        let build = Build::new(&revision, &built_by);
        let name = format!("revision {revision}, built by {built_by}");
        prop_assert_eq!(build.name(), name.clone());
        match build.fits() {
            Ok(()) => prop_assert!(names_code(&revision) && names_code(&built_by)),
            Err(OpenError::Build { name: refused, .. }) => {
                prop_assert!(!(names_code(&revision) && names_code(&built_by)));
                prop_assert_eq!(refused, name);
            }
            Err(other) => prop_assert!(false, "refused as another fault: {other}"),
        }
    }
}

#[test]
fn a_build_that_does_not_fit() {
    for (build, name) in [
        (Build::new("", "b1"), "revision , built by b1"),
        (Build::new("a1", "it's"), "revision a1, built by it's"),
    ] {
        match refused(schema(), build) {
            OpenError::Build { name: refused, .. } => assert_eq!(refused, name),
            other => panic!("refused as another fault: {other}"),
        }
    }
}

#[test]
fn the_table_of_a_store() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes_with(root.path(), schema(), build(), &tasks)
            .await
            .expect("the store opens");
        store
            .commit(vec![note("n1", "Milk.").into()])
            .await
            .unwrap();
        let live = store.store().expect("the store is open");
        assert_eq!(
            notes_of(&live),
            vec![("n1".to_string(), "Milk.".to_string())]
        );
        assert_eq!(
            build_table(&live),
            (0, "'revision a1, built by b1'".to_string())
        );
        drop(live);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_tools_schema_with_a_table_build() {
    let own = schema().table(Table::new("build").column(Column::text("name")));
    match refused(own, build()) {
        OpenError::BuildTable => {}
        other => panic!("refused as another fault: {other}"),
    }
}
