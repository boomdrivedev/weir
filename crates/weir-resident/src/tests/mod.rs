//! The crate's tests of its logic, as units: each runs on a runtime it
//! builds, opens its stores in a scratch state folder, and serves the sync
//! on 127.0.0.1 in the test where it needs one, and reaches no other
//! network (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::sync::Arc;

use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, SqlValue, Table};
use serde::{Deserialize, Serialize};

mod backend;
mod commit;
mod fixtures;
mod folder;
mod ids;
mod names;
mod sync;
mod tasks;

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
