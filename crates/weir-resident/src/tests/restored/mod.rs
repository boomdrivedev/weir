//! A store's history judged against the ledger's head at its opening: the
//! judge as one property test, the store's head, the opening's judge of a
//! store restored from a backup of its folder, the loss entry of a store
//! with no backend, the proof that holds a synced store's sync, and the
//! store's health while its proof waits or once it refused the restore
//! (restored-histories, store-sync-health,
//! a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
//! a-rule-over-every-input-is-one-property-test).
//!
//! A test backs a store up by copying its folder while it is shut, and
//! restores it by putting the copy back in place of the folder. A store
//! with no backend, `notes_local`, holds the cloud's test store and one
//! event more, `v2.HistoryRestored`, the tests' own event of a loss, whose
//! checkers are those of the test store's generated builder and, for the
//! entry, that of a small file of weir's spelling of it
//! (weirs-test-code-names-no-tool-either).

mod head;
mod health;
mod judge;
mod loss;
mod opening;
mod proof;

pub(crate) use proof::with_refused_copy;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use livestore_schema::{EventInput, MaterializeError, SchemaBuilder};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{Origin, SyncToken};
use weir_bounded::Halt;
use weir_instance::{Checker, Refused, Version};

use super::ahead::{client, within};
use super::{build, folders, note, schema, spoken, test_store, Asked};
use crate::check::Spoken;
use crate::kit::Cloud;
use crate::ledger_head::HeadAt;
use crate::store::{open, Lost, OpenError, OpenStore, Opening};
use crate::sync::{Given, Tokens};

/// The drive of the tests' synced store, as the writer's.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// How long a test waits for a step of its order.
const STEP: Duration = Duration::from_secs(10);

/// The token of the copy, which names it to the object.
const COPY: &str = "token-copy";

/// The token of the writer, which puts its notes on the object.
const WRITER: &str = "token-writer";

/// A single-threaded runtime with a paused clock, whose clock jumps to the
/// next timer when it has nothing to do, so a test waits out a backoff in
/// no real time. The fake cloud answers on 127.0.0.1 in the same runtime.
fn paused() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .expect("a runtime")
}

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

/// The name of the tests' event of a loss.
const LOST: &str = "v2.HistoryRestored";

/// The tests' event of a loss: the restored head and the ledger's head, as
/// weir spells them.
#[derive(livestore_schema::Event, Serialize, Deserialize, Clone, Debug)]
#[event(name = "v2.HistoryRestored")]
struct HistoryRestored {
    restored: Value,
    ledger: Value,
}

/// The tests' store with no backend's schema, not yet built: the test
/// store's, and the tests' event of a loss, which writes no row.
fn loss_schema() -> SchemaBuilder {
    super::test_store().materialize::<HistoryRestored, _>(|_, _| Ok::<_, MaterializeError>(()))
}

/// The tests' file of [`LOST`]: the two heads, as weir spells them.
const LOST_FILE: &str = r#"{
  "type": "object",
  "additionalProperties": false,
  "required": ["restored", "ledger"],
  "properties": {
    "restored": { "$ref": "shared.schema.json#/$defs/head" },
    "ledger": { "$ref": "shared.schema.json#/$defs/head" }
  }
}"#;

/// The definition of a head that each file of [`LOST`] shares: its size, and
/// its root in base64 with its padding.
const HEAD: &str = r#"{
  "$defs": {
    "head": {
      "type": "object",
      "additionalProperties": false,
      "required": ["size", "root"],
      "properties": {
        "size": { "type": "integer", "minimum": 0 },
        "root": { "type": "string", "pattern": "^[A-Za-z0-9+/]{43}=$" }
      }
    }
  }
}"#;

/// The checker of the event `name`: that of [`LOST`] from `file`, and that of
/// each other event from the test store's generated builder.
fn checker_with(file: &str, name: &str) -> Result<Checker, Refused> {
    if name != LOST {
        return test_store::checker(name);
    }
    let version = Version {
        number: 2,
        shared: Some(HEAD),
        files: &[("HistoryRestored", file)],
    };
    weir_instance::checker(&[version], name)
}

/// The tests' builder of checkers, by [`LOST_FILE`].
fn loss_checker(name: &str) -> Result<Checker, Refused> {
    checker_with(LOST_FILE, name)
}

/// A builder of checkers whose file of [`LOST`] refuses the field `restored`.
fn refusing_checker(name: &str) -> Result<Checker, Refused> {
    let file = r#"{ "properties": { "restored": false } }"#;
    checker_with(file, name)
}

/// The tests' store with no backend as the cloud speaks it: the test
/// store's two events and [`LOST`], the builder `checker`, and no event that
/// names its maker.
fn loss_spoken(checker: fn(&str) -> Result<Checker, Refused>) -> Spoken {
    Spoken {
        names: &["v1.NoteArchived", "v1.NoteWritten", LOST],
        checker,
        makers: &[],
    }
}

/// The tests' maker of an event's input, as a store's generated Rust reads
/// an event: its type, once its arguments pass the store's check, which the
/// commit holds them to. It makes the tests' event of a loss alone.
fn loss_input(name: &str, args: Value) -> Result<EventInput, Refused> {
    if name != LOST {
        return Err(Refused::Unknown {
            name: name.to_string(),
        });
    }
    let event: HistoryRestored = serde_json::from_value(args).map_err(|_| Refused::Unread {
        name: name.to_string(),
    })?;
    Ok(event.into())
}

/// The tests' event of a loss, as the tool names it at an opening.
fn lost() -> Lost {
    Lost {
        name: LOST.to_string(),
        input: loss_input,
    }
}

/// The opening of `notes_local`, with no backend, with the folders of
/// `root`, the tests' event of a loss and the ledger head `ledger_head`.
fn local_opening(root: &Path, ledger_head: Option<HeadAt>) -> Opening {
    let mut opening = Opening::new(
        &folders(root),
        "notes",
        "local",
        loss_schema(),
        loss_spoken(loss_checker),
        build(),
    );
    opening.lost = Some(lost());
    opening.ledger_head = ledger_head;
    opening
}

/// Opens `opening` on `tasks`.
async fn opened(opening: Opening, tasks: &TaskTracker) -> Result<OpenStore, OpenError> {
    open(opening, tasks, CancellationToken::new()).await
}

/// Opens `notes_local` with the folders of `root`, with the ledger head
/// `ledger_head`.
async fn local(
    root: &Path,
    tasks: &TaskTracker,
    ledger_head: Option<HeadAt>,
) -> Result<OpenStore, OpenError> {
    opened(local_opening(root, ledger_head), tasks).await
}

/// The id of the note `number` of a store with no backend.
fn note_id(number: usize) -> String {
    format!("note-{number:08}")
}

/// Commits the notes `numbers` to `store`, one commit each, each with the
/// text `Milk.`.
async fn write(store: &OpenStore, numbers: std::ops::RangeInclusive<usize>) {
    for number in numbers {
        store
            .commit(vec![super::written(&note_id(number), "Milk.")])
            .await
            .unwrap();
    }
}

/// The number of `store`'s notes and of its entries of a loss.
fn counts(store: &OpenStore) -> (usize, usize) {
    let notes = store.events(&["v1.NoteWritten"]).unwrap().len();
    let entries = store.events(&[LOST]).unwrap().len();
    (notes, entries)
}

/// A store's folder, copied while it was shut into a scratch folder of
/// its own.
struct Backup {
    kept: tempfile::TempDir,
}

/// Copies each file of the folder `from`, and of its folders, into `to`.
fn copied(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let into = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copied(&path, &into);
        } else {
            std::fs::copy(&path, &into).unwrap();
        }
    }
}

impl Backup {
    /// Backs up the folder `folder` of a store that is shut.
    fn of(folder: &Path) -> Backup {
        let kept = tempfile::tempdir().unwrap();
        copied(folder, kept.path());
        Backup { kept }
    }

    /// Restores the backup in place of the folder `folder`.
    fn restore(&self, folder: &Path) {
        std::fs::remove_dir_all(folder).unwrap();
        copied(self.kept.path(), folder);
    }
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
    object: Cloud,
    tasks: TaskTracker,
    writer: OpenStore,
    written: usize,
}

impl Synced {
    async fn new() -> Synced {
        let (root, writer_root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let object = Cloud::serve().await;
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
    /// each ask, and the ledger head `ledger_head`.
    fn opening(&self, ledger_head: Option<HeadAt>) -> Opening {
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
        opening.ledger_head = ledger_head;
        opening
    }

    /// Opens the copy, with the ledger head `ledger_head`.
    async fn copy(&self, ledger_head: Option<HeadAt>) -> Result<OpenStore, OpenError> {
        opened(self.opening(ledger_head), &self.tasks).await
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
