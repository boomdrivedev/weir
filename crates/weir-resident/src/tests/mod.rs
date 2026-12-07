//! The crate's tests of its logic, as units: each runs on a runtime it
//! builds, opens its stores in a scratch state folder, and serves the sync
//! on 127.0.0.1 in the test where it needs one, and reaches no other
//! network (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, SqlValue, Table};
use serde::{Deserialize, Serialize};

mod backend;
mod children;
mod commit;
#[cfg(feature = "kit")]
mod end;
mod fixtures;
mod folder;
mod health;
mod ids;
#[cfg(feature = "kit")]
mod kit;
mod names;
mod sync;
#[cfg(feature = "kit")]
mod tasks;
#[cfg(feature = "kit")]
mod wait;

// The test store's Rust as weir-schema wrote it, which a test of the crate
// holds byte for byte, so the crate's format task leaves it as prettyplease
// laid it out.
#[cfg(feature = "kit")]
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "../../tests/fixtures/test-store/rust/mod.rs"]
mod test_store;

/// A source of tokens' ask, as [`crate::sync::Tokens`] gives it.
pub(crate) type Asked<'a> = Pin<
    Box<dyn Future<Output = Result<weir_attach::SyncToken, weir_attach::CallError>> + Send + 'a>,
>;

/// The one event of the tests' store: a note was written.
#[derive(livestore_schema::Event, Serialize, Deserialize, Clone, Debug)]
#[event(name = "v1.NoteWritten")]
pub(crate) struct NoteWritten {
    pub id: String,
    pub text: String,
}

/// The note `id` with the text `text`.
pub(crate) fn note(id: &str, text: &str) -> NoteWritten {
    NoteWritten {
        id: id.to_string(),
        text: text.to_string(),
    }
}

/// The tests' schema: the one event, and the one table `notes` that it
/// writes a row of.
pub(crate) fn schema() -> Arc<Schema> {
    Schema::builder()
        .table(
            Table::new("notes")
                .column(Column::text("id").primary_key())
                .column(Column::text("text")),
        )
        .materialize::<NoteWritten, _>(|note, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"insert into "notes" ("id", "text") values (?, ?)"#,
                vec![SqlValue::Text(note.id), SqlValue::Text(note.text)],
            ))
        })
        .build()
}

/// A runtime of the test's own, with the time and the network of tokio.
pub(crate) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime")
}

/// The test store's schema: its two events, and the table `notes` whose
/// row of each note they write.
#[cfg(feature = "kit")]
pub(crate) fn test_store() -> Arc<Schema> {
    use test_store::v1::{NoteArchived, NoteWritten};
    Schema::builder()
        .table(
            Table::new("notes")
                .column(Column::text("id").primary_key())
                .column(Column::text("text"))
                .column(Column::integer("archived")),
        )
        .materialize::<NoteWritten, _>(|note, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"insert into "notes" ("id", "text", "archived") values (?, ?, 0)
                   on conflict ("id") do update set "text" = excluded."text""#,
                vec![SqlValue::Text(note.id.0), SqlValue::Text(note.text)],
            ))
        })
        .materialize::<NoteArchived, _>(|note, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"update "notes" set "archived" = 1 where "id" = ?"#,
                vec![SqlValue::Text(note.id.0)],
            ))
        })
        .build()
}

/// The test store's event that writes the note `id` with `text`.
#[cfg(feature = "kit")]
pub(crate) fn written(id: &str, text: &str) -> livestore_schema::EventInput {
    test_store::v1::NoteWritten {
        id: id.to_string().into(),
        text: text.to_string(),
    }
    .into()
}

/// The test store's event that archives the note `id`.
#[cfg(feature = "kit")]
pub(crate) fn archived(id: &str) -> livestore_schema::EventInput {
    test_store::v1::NoteArchived {
        id: id.to_string().into(),
    }
    .into()
}
