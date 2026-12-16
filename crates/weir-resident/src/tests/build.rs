//! A tool's build at each opening of a store: its name, the builds that
//! weir refuses, and the table `build` whose default names it
//! (every-copy-of-a-stores-tables-names-the-build-that-filled-them,
//! a-copy-names-its-build-by-the-default-of-an-empty-build-table,
//! a-stores-build-is-a-digest-of-the-code-that-fills-its-tables,
//! a-rule-over-every-input-is-one-property-test).

use std::path::{Path, PathBuf};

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

/// The `state*.db` files of the store's folder `folder`, LiveStore's
/// tables files, once the store has shut, leaving out the `-wal`, `-shm`
/// and `-journal` files beside them, in order of name.
fn tables_files(folder: &Path) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .expect("the store's folder reads")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.starts_with("state") && name.ends_with(".db"))
        .collect();
    files.sort();
    files
}

/// Opens `notes_local` with the folders of `root` and `build`, commits a
/// note of each of `ids`, reads its notes, and shuts it, giving its
/// folder and the notes that it read.
async fn opened(
    root: &Path,
    build: Build,
    ids: &[&str],
    tasks: &TaskTracker,
) -> (PathBuf, Vec<(String, String)>) {
    let store = notes_with(root, schema(), build, tasks)
        .await
        .expect("the store opens");
    if !ids.is_empty() {
        let events = ids.iter().map(|id| note(id, "Milk.").into()).collect();
        store.commit(events).await.unwrap();
    }
    let live = store.store().expect("the store is open");
    let notes = notes_of(&live);
    drop(live);
    let folder = store.folder().to_path_buf();
    store.shut().await.unwrap();
    (folder, notes)
}

/// The notes `ids`, each with the text `Milk.`, as [`notes_of`] reads them.
fn milk(ids: &[&str]) -> Vec<(String, String)> {
    ids.iter()
        .map(|id| (id.to_string(), "Milk.".to_string()))
        .collect()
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

#[test]
fn the_same_build_again() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (folder, _) = opened(root.path(), build(), &["n1"], &tasks).await;
        let first = tables_files(&folder);
        assert_eq!(first.len(), 1, "{first:?}");
        let (_, notes) = opened(root.path(), build(), &[], &tasks).await;
        assert_eq!(notes, milk(&["n1"]));
        assert_eq!(tables_files(&folder), first);
    });
}

#[test]
fn a_new_build_of_a_store_with_no_backend() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (folder, _) = opened(root.path(), build(), &["n1"], &tasks).await;
        let first = tables_files(&folder);
        assert_eq!(first.len(), 1, "{first:?}");
        let (_, notes) = opened(root.path(), Build::new("a2", "b1"), &[], &tasks).await;
        assert_eq!(notes, milk(&["n1"]));
        let second = tables_files(&folder);
        assert_eq!(second.len(), 1, "{second:?}");
        assert_ne!(second, first);
    });
}

#[test]
fn builds_that_open_a_store_in_turn() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        opened(root.path(), build(), &["n1", "n2"], &tasks).await;
        opened(root.path(), Build::new("a2", "b1"), &["n3"], &tasks).await;
        let store = notes_with(root.path(), schema(), build(), &tasks)
            .await
            .expect("the store opens");
        let logged: Vec<String> = store
            .events(&["v1.NoteWritten"])
            .expect("the log reads")
            .into_iter()
            .map(|event| event.args["id"].as_str().expect("an id").to_string())
            .collect();
        assert_eq!(logged, ["n1", "n2", "n3"]);
        let live = store.store().expect("the store is open");
        assert_eq!(notes_of(&live), milk(&["n1", "n2", "n3"]));
        drop(live);
        store.shut().await.unwrap();
    });
}
