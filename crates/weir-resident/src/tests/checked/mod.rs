//! What weir looks for in each event beside what the cloud checks: a secret,
//! a path of the computer, and what the event's tool adds (checked-events).
//! The tests' store takes one event, `v1.Kept`, with a text, a list, a map, a
//! folder and a root.

use std::collections::BTreeMap;

use livestore_schema::{
    Column, EventInput, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use weir_words::{clean, Known, SecretForm};

use crate::check::{Fault, Fields, OwnCheck, Spoken, Unfit};
use crate::kit::{self, Kit, Setup};
use crate::store::{CommitError, OpenStore};
use crate::tests::checker_of;

mod any;
mod fields;
mod own;
mod words;
mod written;

/// The one event of the tests' store.
#[derive(livestore_schema::Event, Serialize, Deserialize, Clone, Debug, Default)]
#[event(name = "v1.Kept")]
struct Kept {
    text: String,
    lines: Vec<String>,
    labels: BTreeMap<String, String>,
    folder: String,
    root: String,
}

/// The event with the text `text`.
fn text(text: &str) -> Kept {
    Kept {
        text: text.to_string(),
        ..Kept::default()
    }
}

/// The tests' schema: the text of each event.
fn schema() -> SchemaBuilder {
    Schema::builder()
        .table(Table::new("kept").column(Column::text("text")))
        .materialize::<Kept, _>(|kept, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"insert into "kept" ("text") values (?)"#,
                vec![SqlValue::Text(kept.text)],
            ))
        })
}

/// The tests' store as the cloud speaks it, whose checker takes any arguments.
fn spoken() -> Spoken {
    Spoken {
        names: &["v1.Kept"],
        checker: |name| checker_of("Kept", "{}", name),
        makers: &[],
    }
}

/// A made-up token, joined here so that no scanner reads it as a real one.
fn token() -> String {
    ["ghp_", "0a1B2c3D4e5F6g7H8i9J0k1L"].concat()
}

/// A path of a computer.
const PATH: &str = "/Users/someone/notes/today.md";

/// A digest in base64, which looks like a mixed run.
const DIGEST: &str = "q1W2e3R4t5Y6u7I8o9P0a1S2d3F4g5H6j7K8l9Z0x1C=";

/// Runs `test` in a kit with the tests' store, opened with `fields`.
fn with<F>(fields: Fields, test: impl FnOnce(OpenStore) -> F)
where
    F: std::future::Future<Output = ()>,
{
    kit::run(Setup::default(), |kit: Kit| async move {
        test(kit.store_with(schema(), spoken(), fields).await).await;
    });
}

/// Commits `events`, which must all be taken.
async fn takes(store: &OpenStore, events: Vec<Kept>) {
    let events: Vec<EventInput> = events.into_iter().map(Into::into).collect();
    store.commit(events).await.expect("the store takes them");
}

/// The refusal of `events`, of which the store holds none after it.
async fn refuses(store: &OpenStore, events: Vec<Kept>) -> (usize, Unfit) {
    let before = store.head().unwrap().size;
    let events: Vec<EventInput> = events.into_iter().map(Into::into).collect();
    let refused = store.commit(events).await;
    assert_eq!(store.head().unwrap().size, before);
    match refused {
        Err(CommitError::Unfit { at, event, why, .. }) => {
            assert_eq!(event, "v1.Kept");
            (at, why)
        }
        other => panic!("the store did not refuse them: {other:?}"),
    }
}

/// The refusal for a token on the first line of `field`.
fn secret(field: &str) -> Unfit {
    secret_on(field, 1)
}

/// The refusal for a token on the line `line` of `field`.
fn secret_on(field: &str, line: usize) -> Unfit {
    Unfit::Secret {
        field: field.to_string(),
        line,
        form: SecretForm::Token,
        written: false,
    }
}

/// The refusal for a secret of `form` on the first line of `field`.
fn secret_of(form: SecretForm, field: &str) -> Unfit {
    Unfit::Secret {
        field: field.to_string(),
        line: 1,
        form,
        written: false,
    }
}

/// `why`, the refusal for a secret, where somebody wrote the field's words.
fn in_written(mut why: Unfit) -> Unfit {
    if let Unfit::Secret { written, .. } = &mut why {
        *written = true;
    }
    why
}

/// The refusal for a path in `field`.
fn path(field: &str) -> Unfit {
    Unfit::Path {
        field: field.to_string(),
    }
}
