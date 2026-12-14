//! A store lies in its own folder of its tool's data folder or state
//! folder, a new store lies in the data folder unless the cloud is its
//! backend, one leader holds it, and it keeps its client id in its folder
//! (tool-stores).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::backend::{given, host_toml, Refusing};
use super::{folders, note, runtime, schema, spoken};
use crate::store::{open, OpenError, OpenStore, Opening, CLIENT_ID, LEADER_LOCK, STORES};
use crate::sync::{Attached, Backend};

/// A drive of the cloud.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// Another drive of the cloud.
const OTHER: &str = "16fd2706-8baf-433b-82eb-8c7fada847da";

/// The id of the store `notes` for [`DRIVE`].
fn notes_of_the_drive() -> String {
    format!("notes_{DRIVE}")
}

/// Opens `notes_local` with the folders of `root`.
async fn notes(root: &Path, tasks: &TaskTracker) -> Result<OpenStore, OpenError> {
    open(
        Opening::new(&folders(root), "notes", "local", schema(), spoken()),
        tasks,
        CancellationToken::new(),
    )
    .await
}

/// The `host.toml` at `path`, with a source of tokens that refuses each
/// ask, so that the store's sync reaches no network.
fn attached(path: &Path) -> Attached {
    Attached {
        host_toml: path.to_path_buf(),
        tokens: Arc::new(Refusing::default()),
    }
}

/// The folder of `notes_<DRIVE>`, opened with the folders of `root` and as
/// `with` sets its opening, once the store has shut.
fn made(root: &Path, with: impl FnOnce(&mut Opening)) -> PathBuf {
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let mut opening = Opening::new(&folders(root), "notes", DRIVE, schema(), spoken());
        with(&mut opening);
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .expect("the store opens");
        let folder = store.folder().to_path_buf();
        store.shut().await.unwrap();
        folder
    })
}

/// Fails the test where `folder` is there.
fn not_there(folder: &Path) {
    assert!(!folder.exists(), "{} is there", folder.display());
}

/// What the folder `folder` keeps as its client id.
fn kept(folder: &Path) -> String {
    std::fs::read_to_string(folder.join(CLIENT_ID))
        .unwrap()
        .trim()
        .to_string()
}

#[test]
fn an_open_store_is_send_and_sync() {
    fn shared<T: Send + Sync>() {}
    shared::<OpenStore>();
}

#[test]
fn the_folder_of_a_store() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await.unwrap();
        let folders = folders(root.path());
        let folder = folders.data.join(STORES).join("notes_local");
        assert_eq!(store.id(), "notes_local");
        assert_eq!(store.folder(), folder);
        assert_eq!(store.backend(), &Backend::None);
        assert!(folder.join(LEADER_LOCK).is_file());
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        assert!(
            folder.join("eventlog.db").is_file(),
            "no event log in {folder:?}"
        );
        let elsewhere = folders.state.join(STORES).join("notes_local");
        assert!(!elsewhere.exists(), "{elsewhere:?} is there");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_second_opening_of_a_store() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes(root.path(), &tasks).await.unwrap();
        let refusal = notes(root.path(), &tasks)
            .await
            .expect_err("a second leader is refused");
        let folder = folders(root.path()).data.join(STORES).join("notes_local");
        assert!(
            matches!(&refusal, OpenError::Held(held) if *held == folder),
            "{refusal:?}"
        );
        assert_eq!(
            refusal.to_string(),
            format!("another leader holds the store at {}", folder.display())
        );
        first
            .store()
            .expect("the first stays open")
            .commit(note("note-1", "the first stays open"))
            .unwrap();
        first.shut().await.unwrap();
    });
}

#[test]
fn a_client_id_made_at_the_first_opening() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await.unwrap();
        let made = kept(store.folder());
        assert_eq!(made.len(), 32, "{made}");
        assert!(
            made.chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
            "{made}"
        );
        assert_eq!(store.client_id(), made);
        assert_eq!(store.store().unwrap().client_id(), made);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_client_id_kept() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes(root.path(), &tasks).await.unwrap();
        let made = first.client_id().to_string();
        first.shut().await.unwrap();
        let again = notes(root.path(), &tasks).await.unwrap();
        assert_eq!(again.client_id(), made);
        assert_eq!(kept(again.folder()), made);
        again.shut().await.unwrap();
    });
}

#[test]
fn a_client_id_that_the_folder_holds_before_the_first_opening() {
    let root = tempfile::tempdir().unwrap();
    let folder = folders(root.path()).data.join(STORES).join("notes_local");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(CLIENT_ID), "atlas\n").unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await.unwrap();
        assert_eq!(store.client_id(), "atlas");
        assert_eq!(store.store().unwrap().client_id(), "atlas");
        assert_eq!(kept(&folder), "atlas");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_drive_that_host_toml_names() {
    let root = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &[DRIVE]);
    let folder = made(root.path(), |opening| {
        opening.attached = Some(attached(&path))
    });
    let folders = folders(root.path());
    assert_eq!(
        folder,
        folders.state.join(STORES).join(notes_of_the_drive())
    );
    assert!(folder.is_dir(), "{} is not there", folder.display());
    not_there(&folders.data.join(STORES).join(notes_of_the_drive()));
}

#[test]
fn a_drive_that_host_toml_does_not_name() {
    let root = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &[OTHER]);
    let folder = made(root.path(), |opening| {
        opening.attached = Some(attached(&path))
    });
    let folders = folders(root.path());
    assert_eq!(folder, folders.data.join(STORES).join(notes_of_the_drive()));
    assert!(folder.is_dir(), "{} is not there", folder.display());
    not_there(&folders.state.join(STORES).join(notes_of_the_drive()));
}

#[test]
fn a_host_that_is_not_attached() {
    let root = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let folder = made(root.path(), |opening| {
        opening.attached = Some(attached(&path))
    });
    let folders = folders(root.path());
    assert_eq!(folder, folders.data.join(STORES).join(notes_of_the_drive()));
    assert!(folder.is_dir(), "{} is not there", folder.display());
    not_there(&folders.state.join(STORES).join(notes_of_the_drive()));
}

#[test]
fn a_drive_given_a_sync() {
    let root = tempfile::tempdir().unwrap();
    let tokens = Arc::new(Refusing::default());
    let folder = made(root.path(), |opening| opening.given = Some(given(tokens)));
    let folders = folders(root.path());
    assert_eq!(
        folder,
        folders.state.join(STORES).join(notes_of_the_drive())
    );
    assert!(folder.is_dir(), "{} is not there", folder.display());
    not_there(&folders.data.join(STORES).join(notes_of_the_drive()));
}
