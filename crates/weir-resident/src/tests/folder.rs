//! A store lies in its own folder of its tool's state, one leader holds
//! it, and it keeps its client id in its folder (tool-stores).

use std::path::Path;

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{runtime, schema};
use crate::store::{open, OpenError, OpenStore, Opening, CLIENT_ID, LEADER_LOCK};
use crate::sync::Backend;

/// Opens `notes_local` in `state`, giving `first` as its first client id.
async fn notes(
    state: &Path,
    first: Option<&str>,
    tasks: &TaskTracker,
) -> Result<OpenStore, OpenError> {
    let mut opening = Opening::new(state, "notes", "local", schema());
    opening.first_client_id = first.map(str::to_string);
    open(opening, tasks, CancellationToken::new()).await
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
        let store = notes(state.path(), None, &tasks).await.unwrap();
        let folder = state.path().join("stores").join("notes_local");
        assert_eq!(store.id(), "notes_local");
        assert_eq!(store.folder(), folder);
        assert_eq!(store.backend(), &Backend::None);
        assert!(folder.join(LEADER_LOCK).is_file());
        assert!(
            folder.join("eventlog.db").is_file(),
            "no event log in {folder:?}"
        );
        store.shut().await;
    });
}

#[test]
fn a_second_opening_of_a_store() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes(state.path(), None, &tasks).await.unwrap();
        let refusal = notes(state.path(), None, &tasks)
            .await
            .expect_err("a second leader is refused");
        let folder = state.path().join("stores").join("notes_local");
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
            .commit(super::note("note-1", "the first stays open"))
            .unwrap();
        first.shut().await;
    });
}

#[test]
fn a_client_id_made_at_the_first_opening() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), None, &tasks).await.unwrap();
        let made = kept(store.folder());
        assert_eq!(made.len(), 32, "{made}");
        assert!(
            made.chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
            "{made}"
        );
        assert_eq!(store.client_id(), made);
        assert_eq!(store.store().unwrap().client_id(), made);
        store.shut().await;
    });
}

#[test]
fn a_client_id_kept() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes(state.path(), None, &tasks).await.unwrap();
        let made = first.client_id().to_string();
        first.shut().await;
        let again = notes(state.path(), Some("atlas"), &tasks).await.unwrap();
        assert_eq!(again.client_id(), made);
        assert_eq!(kept(again.folder()), made);
        again.shut().await;
    });
}

#[test]
fn a_first_client_id_given() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(state.path(), Some("atlas"), &tasks).await.unwrap();
        assert_eq!(kept(store.folder()), "atlas");
        assert_eq!(store.client_id(), "atlas");
        assert_eq!(store.store().unwrap().client_id(), "atlas");
        store.shut().await;
    });
}

#[test]
fn a_first_client_id_that_is_refused() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        for first in ["", "at las"] {
            let refusal = notes(state.path(), Some(first), &tasks)
                .await
                .expect_err("the first client id is refused");
            assert!(
                matches!(&refusal, OpenError::ClientId(given) if given == first),
                "{refusal:?}"
            );
        }
    });
}
