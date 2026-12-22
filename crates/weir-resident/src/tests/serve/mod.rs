//! The resident's serving of its open stores to the callers of its user on
//! its host (store-serving), each part in a file of its own.

mod follow;
mod wire;

use std::path::Path;

use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{build, folders, schema, spoken};
use crate::store::{open, OpenStore, Opening};

/// The name of the tests' one event.
const WRITTEN: &str = "v1.NoteWritten";

/// The caller's event that writes the note `id`.
fn a_note(id: &str) -> (String, Value) {
    (WRITTEN.to_string(), json!({"id": id, "text": "Milk."}))
}

/// Opens the store `<name>_local`, with no backend, with the folders of
/// `root`.
async fn local(root: &Path, name: &str, tasks: &TaskTracker) -> OpenStore {
    open(
        Opening::new(&folders(root), name, "local", schema(), spoken(), build()),
        tasks,
        CancellationToken::new(),
    )
    .await
    .expect("the store opens")
}

/// Commits a note of each of `ids` to `store` as one.
async fn put(store: &OpenStore, ids: &[&str]) -> Vec<i64> {
    let events = ids.iter().map(|id| a_note(id)).collect();
    store
        .commit_at(events, None)
        .await
        .expect("the notes are written")
}
