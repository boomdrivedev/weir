//! The crate's tests of its logic, as units: each runs on a runtime it
//! builds, opens its stores with a scratch data folder and state folder,
//! the [`folders`] of a scratch folder of its own, and serves the sync
//! on 127.0.0.1 in the test where it needs one, and reaches no other
//! network (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::future::Future;
use std::path::Path;
use std::pin::Pin;

use livestore_schema::{
    Column, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use serde::{Deserialize, Serialize};
use weir_instance::{Checker, Refused, Version};

use crate::check::Spoken;
use crate::store::{Build, Folders};

#[cfg(feature = "kit")]
mod ahead;
mod backend;
#[cfg(feature = "kit")]
mod behind;
mod build;
#[cfg(feature = "kit")]
mod caught_up;
#[cfg(feature = "kit")]
mod check;
#[cfg(feature = "kit")]
mod checked;
mod checkers;
mod children;
mod client;
mod commit;
#[cfg(feature = "kit")]
mod commit_at;
#[cfg(feature = "kit")]
mod end;
#[cfg(feature = "kit")]
mod events;
mod fixtures;
mod folder;
mod hang;
mod health;
#[cfg(feature = "kit")]
mod hosts;
mod ids;
#[cfg(feature = "kit")]
mod kit;
#[cfg(feature = "kit")]
mod ledger_head;
#[cfg(feature = "kit")]
mod log;
mod names;
#[cfg(feature = "kit")]
mod new_set;
#[cfg(feature = "kit")]
mod not_taken;
#[cfg(feature = "kit")]
mod queues;
mod registry;
mod registry_statement;
#[cfg(feature = "kit")]
mod restored;
mod run;
#[cfg(feature = "kit")]
mod serve;
#[cfg(feature = "kit")]
mod settled;
mod sync;
#[cfg(feature = "kit")]
mod tasks;
mod version;
#[cfg(feature = "kit")]
mod wait;
mod wake;
mod wake_session;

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

/// The tests' schema, not yet built: the one event, and the one table
/// `notes` that it writes a row of.
pub(crate) fn schema() -> SchemaBuilder {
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
}

/// The tests' build, the revision `a1` built by `b1`.
pub(crate) fn build() -> Build {
    Build::new("a1", "b1")
}

/// The host that the tests' `host.toml` attaches, the principal as which
/// a store of a drive that it names syncs.
pub(crate) const HOST: &str = "hst-21fe31dfa154a261626bf854046fd227";

/// A host other than [`HOST`].
pub(crate) const ANOTHER: &str = "hst-0f1e2d3c4b5a69788796a5b4c3d2e1f0";

/// The checker of the event `name` of a schema of one version 1, which holds
/// the one event `event`, whose file is `file`.
pub(crate) fn checker_of(event: &str, file: &str, name: &str) -> Result<Checker, Refused> {
    let version = Version {
        number: 1,
        shared: None,
        files: &[(event, file)],
    };
    weir_instance::checker(&[version], name)
}

/// The tests' builder of checkers: that of `v1.NoteWritten` takes any
/// arguments, and any other name is refused as a schema's is.
fn notes_checker(name: &str) -> Result<Checker, Refused> {
    checker_of("NoteWritten", "{}", name)
}

/// The tests' store as the cloud speaks it: `v1.NoteWritten` alone, the
/// tests' builder of checkers, and no event that names its maker.
pub(crate) fn spoken() -> Spoken {
    Spoken {
        names: &["v1.NoteWritten"],
        checker: notes_checker,
        makers: &[],
    }
}

/// The tests' store as the cloud speaks it, with `text` as the field that
/// names the maker of `v1.NoteWritten`, since neither the tests' store
/// nor the test store has an event that names its maker.
pub(crate) fn spoken_with_maker() -> Spoken {
    Spoken {
        makers: &[("v1.NoteWritten", "text")],
        ..spoken()
    }
}

/// The data folder `<root>/data` and the state folder `<root>/state` of
/// the scratch folder `root`, neither of them made.
pub(crate) fn folders(root: &Path) -> Folders {
    Folders {
        data: root.join("data"),
        state: root.join("state"),
    }
}

/// A runtime of the test's own, with the time and the network of tokio.
pub(crate) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime")
}

/// The test store's schema, not yet built: its two events, and the table
/// `notes` whose row of each note they write.
#[cfg(feature = "kit")]
pub(crate) fn test_store() -> SchemaBuilder {
    use test_store::v1::{NoteArchived, NoteWritten};
    let schema = Schema::builder().table(
        Table::new("notes")
            .column(Column::text("id").primary_key())
            .column(Column::text("text"))
            .column(Column::integer("archived")),
    );
    let schema = crate::materialize!(schema, NoteWritten, |note, _| {
        Ok::<_, MaterializeError>(SqlStatement::new(
            r#"insert into "notes" ("id", "text", "archived") values (?, ?, 0)
               on conflict ("id") do update set "text" = excluded."text""#,
            vec![SqlValue::Text(note.id.0), SqlValue::Text(note.text)],
        ))
    });
    crate::materialize!(schema, NoteArchived, |note, _| {
        Ok::<_, MaterializeError>(SqlStatement::new(
            r#"update "notes" set "archived" = 1 where "id" = ?"#,
            vec![SqlValue::Text(note.id.0)],
        ))
    })
}

/// The test store as the cloud speaks it: each event name of its generated
/// Rust, its generated builder of checkers, and no event that names its maker, as the
/// cloud's test store has none.
#[cfg(feature = "kit")]
pub(crate) fn test_store_spoken() -> Spoken {
    Spoken {
        names: test_store::NAMES,
        checker: test_store::checker,
        makers: &[],
    }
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
