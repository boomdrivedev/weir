//! A store lies in its own folder of its tool's data folder or state
//! folder, one leader holds it, and it keeps its client id in its folder
//! (tool-stores).

use std::path::Path;

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{folders, note, runtime, schema, spoken};
use crate::store::{open, OpenError, OpenStore, Opening, CLIENT_ID, LEADER_LOCK};
use crate::sync::Backend;

/// Opens `notes_local` with the folders of `root`.
async fn notes(root: &Path, tasks: &TaskTracker) -> Result<OpenStore, OpenError> {
    open(
        Opening::new(&folders(root), "notes", "local", schema(), spoken()),
        tasks,
        CancellationToken::new(),
    )
    .await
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
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), &tasks).await.unwrap();
        let folders = folders(state.path());
        let folder = folders.data.join("stores").join("notes_local");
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
        let elsewhere = folders.state.join("stores").join("notes_local");
        assert!(!elsewhere.exists(), "{elsewhere:?} is there");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_second_opening_of_a_store() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes(state.path(), &tasks).await.unwrap();
        let refusal = notes(state.path(), &tasks)
            .await
            .expect_err("a second leader is refused");
        let folder = folders(state.path())
            .data
            .join("stores")
            .join("notes_local");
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
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), &tasks).await.unwrap();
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
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes(state.path(), &tasks).await.unwrap();
        let made = first.client_id().to_string();
        first.shut().await.unwrap();
        let again = notes(state.path(), &tasks).await.unwrap();
        assert_eq!(again.client_id(), made);
        assert_eq!(kept(again.folder()), made);
        again.shut().await.unwrap();
    });
}

#[test]
fn a_client_id_that_the_folder_holds_before_the_first_opening() {
    let state = tempfile::tempdir().unwrap();
    let folder = folders(state.path())
        .data
        .join("stores")
        .join("notes_local");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(CLIENT_ID), "atlas\n").unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), &tasks).await.unwrap();
        assert_eq!(store.client_id(), "atlas");
        assert_eq!(store.store().unwrap().client_id(), "atlas");
        assert_eq!(kept(&folder), "atlas");
        store.shut().await.unwrap();
    });
}
