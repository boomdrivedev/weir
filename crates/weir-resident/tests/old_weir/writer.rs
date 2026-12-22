//! A host's store as the weir of an earlier revision writes it. `cloud.sh`
//! copies this file into the examples of `weir-resident` at the revision
//! that Boomdrive v0.65.5 pins and builds it there, so it uses that
//! revision's calls, and no build of this tree compiles it.
//!
//!   old-weir-writer <state folder> <host.toml> <drive> <id>=<text>...
//!
//! It opens `test_<drive>` in the state folder, synced through the
//! `host.toml`, commits each note as one commit in the order given, waits
//! until the cloud has confirmed them all, and shuts the store. It takes
//! the store's sync token from the variable `OLD_WEIR_TOKEN`, so it needs
//! no key of the host's.

#[rustfmt::skip]
#[allow(dead_code)]
#[path = "../tests/fixtures/test-store/rust/mod.rs"]
mod test_store;

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, SqlValue, Table};
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{CallError, SyncToken};
use weir_bounded::Halt;
use weir_resident::check::Spoken;
use weir_resident::health::SyncHealth;
use weir_resident::store::{open, Opening};
use weir_resident::sync::{Attached, Backend, Tokens};

use test_store::v1;

/// The one token that the run is given.
struct Given(String);

impl Tokens for Given {
    fn token<'a>(
        &'a self,
        store_id: &'a str,
        _: Option<SyncToken>,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<SyncToken, CallError>> + Send + 'a>> {
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(10);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            &self.0, store_id, ends,
        ))))
    }
}

/// The test store's schema, as `tests/cloud.rs` keeps it.
fn schema() -> Arc<Schema> {
    Schema::builder()
        .table(
            Table::new("notes")
                .column(Column::text("id").primary_key())
                .column(Column::text("text")),
        )
        .materialize::<v1::NoteWritten, _>(|note, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"insert into "notes" ("id", "text") values (?, ?)"#,
                vec![SqlValue::Text(note.id.0), SqlValue::Text(note.text)],
            ))
        })
        .materialize::<v1::NoteArchived, _>(|note, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"delete from "notes" where "id" = ?"#,
                vec![SqlValue::Text(note.id.0)],
            ))
        })
        .build()
}

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let mut next = |what: &str| args.next().unwrap_or_else(|| panic!("no {what} given"));
    let state = PathBuf::from(next("state folder"));
    let host_toml = PathBuf::from(next("host.toml"));
    let drive = next("drive");
    let token = std::env::var("OLD_WEIR_TOKEN").expect("OLD_WEIR_TOKEN is not set");
    let spoken = Spoken {
        versions: test_store::VERSIONS,
        check: test_store::check,
        makers: &[],
    };
    let mut opening = Opening::new(&state, "test", &drive, schema(), spoken);
    opening.attached = Some(Attached {
        host_toml,
        tokens: Arc::new(Given(token)),
    });
    let store = open(opening, &TaskTracker::new(), CancellationToken::new())
        .await
        .expect("the store did not open");
    assert!(
        matches!(store.backend(), Backend::Cloud { .. }),
        "the store does not sync: {:?}",
        store.backend()
    );
    for note in args {
        let (id, text) = note.split_once('=').expect("a note is <id>=<text>");
        store
            .commit(vec![v1::NoteWritten {
                id: v1::NoteId(id.to_string()),
                text: text.to_string(),
            }
            .into()])
            .await
            .expect("a note was not committed");
    }
    let confirmed = tokio::time::timeout(Duration::from_secs(30), async {
        while !matches!(store.health(), SyncHealth::Cloud(sync) if sync.waiting == 0) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await;
    assert!(
        confirmed.is_ok(),
        "the cloud did not confirm the notes within 30 seconds: {:?}",
        store.health()
    );
    store.shut().await.expect("the store did not shut");
}
