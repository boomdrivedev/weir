//! A store's history judged against the ledger's head at its opening: the
//! judge as one property test, the store's head, the opening's judge of a
//! store restored from a backup of its folder, the loss entry of a store
//! with no backend, the proof that holds a synced store's sync, and the
//! store's health while its proof waits or once it refused the restore
//! (restored-histories, store-sync-health,
//! a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
//! a-rule-over-every-input-is-one-property-test).

mod head;
mod health;
mod judge;
mod loss;
mod opening;
mod proof;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{Origin, SyncToken};
use weir_bounded::Halt;

use super::ahead::{client, within};
use super::object::Object;
use super::{build, folders, note, schema, spoken, Asked};
use crate::ledger_head::HeadAt;
use crate::store::{open, OpenError, OpenStore, Opening};
use crate::sync::{Given, Tokens};

/// The drive of the tests' synced store, as the writer's.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// How long a test waits for a step of its order.
const STEP: Duration = Duration::from_secs(10);

/// The token of the copy, which names it to the object.
const COPY: &str = "token-copy";

/// The token of the writer, which puts its notes on the object.
const WRITER: &str = "token-writer";

/// A source that gives the one token `.0` at each ask, valid for fifteen
/// minutes.
struct Named(&'static str);

impl Tokens for Named {
    fn token<'a>(&'a self, store_id: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            self.0, store_id, ends,
        ))))
    }
}

/// The opening of `notes_local`, with no backend, with the folders of
/// `root`.
fn local_opening(root: &Path) -> Opening {
    Opening::new(
        &folders(root),
        "notes",
        "local",
        schema(),
        spoken(),
        build(),
    )
}

/// Opens `notes_local` with the folders of `root`.
async fn local(root: &Path, tasks: &TaskTracker) -> Result<OpenStore, OpenError> {
    open(local_opening(root), tasks, CancellationToken::new()).await
}

/// The number of the object's events that `store`'s leader holds.
fn upstream(store: &OpenStore) -> i64 {
    store.leader().map_or(0, |leader| {
        leader.sync_state().borrow().upstream_head.global
    })
}

/// The fake cloud on 127.0.0.1, a writer that puts its notes on its
/// object, and the scratch folder of a copy of the writer's store.
struct Synced {
    root: tempfile::TempDir,
    writer_root: tempfile::TempDir,
    object: Object,
    tasks: TaskTracker,
    writer: OpenStore,
    written: usize,
}

impl Synced {
    async fn new() -> Synced {
        let (root, writer_root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let object = Object::serve().await;
        let tasks = TaskTracker::new();
        let writer = client(writer_root.path(), &object, WRITER, &tasks).await;
        Synced {
            root,
            writer_root,
            object,
            tasks,
            writer,
            written: 0,
        }
    }

    /// Puts `count` more notes on the object, and returns once the object
    /// holds them.
    async fn put(&mut self, count: usize) {
        let notes = (self.written + 1..=self.written + count)
            .map(|at| note(&format!("note-{at}"), "Milk.").into())
            .collect();
        self.writer.commit(notes).await.unwrap();
        self.written += count;
        let written = self.written;
        within(
            STEP,
            || self.object.log().len() == written,
            "the notes at the object",
        )
        .await;
    }

    /// The opening of the copy of the writer's store in the scratch
    /// folder, synced with the object as the tool gives, with [`COPY`] at
    /// each ask.
    fn opening(&self) -> Opening {
        let mut opening = Opening::new(
            &folders(self.root.path()),
            "notes",
            DRIVE,
            schema(),
            spoken(),
            build(),
        );
        opening.given = Some(Given {
            origin: Origin::of_address(&self.object.origin).unwrap(),
            principal: "principal-1".to_string(),
            tokens: Arc::new(Named(COPY)),
        });
        opening
    }

    /// Opens the copy.
    async fn copy(&self) -> Result<OpenStore, OpenError> {
        open(self.opening(), &self.tasks, CancellationToken::new()).await
    }

    /// Returns once `copy` holds `count` of the object's events.
    async fn holds(&self, copy: &OpenStore, count: i64) {
        within(STEP, || upstream(copy) >= count, "the copy's events").await;
    }

    /// The head at `size` of the object's log.
    fn head(&self, size: u64) -> HeadAt {
        HeadAt {
            size,
            root: self.object.root_at(size),
        }
    }

    async fn end(self) {
        self.writer.shut().await.unwrap();
        drop((self.root, self.writer_root));
    }
}
