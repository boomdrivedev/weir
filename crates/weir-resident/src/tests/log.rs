//! A tool reads a store's log and its sync's state, with no way to write
//! (tool-stores).

use std::sync::Arc;
use std::time::Duration;

use livestore_core::SeqNum;
use livestore_sqlite::EventQuery;
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{Origin, SyncToken};

use super::{build, folders, note, runtime, schema, spoken, Asked};
use crate::children::Halt;
use crate::kit::{self, Cloud, Kit, Setup};
use crate::store::{open, OpenStore, Opening};
use crate::sync::{Given, Tokens};

/// The kit's store with `count` notes, `n1` first.
async fn notes(kit: &Kit, count: usize) -> OpenStore {
    let store = kit.store(schema(), spoken()).await;
    for number in 1..=count {
        let written = note(&format!("n{number}"), "Milk.");
        store.commit(vec![written.into()]).await.unwrap();
    }
    store
}

/// How many events the log of `store` holds, asked by SQL.
fn count(store: &OpenStore) -> i64 {
    let rows = store
        .log()
        .expect("the store is open")
        .rows("select count(*) as \"held\" from eventlog", &[]);
    rows.unwrap()[0]["held"].as_i64().unwrap()
}

#[test]
fn events_between_two_numbers() {
    kit::run(Setup::default(), |kit| async move {
        let store = notes(&kit, 4).await;
        let query = EventQuery {
            since: Some(SeqNum::new(1, 0, 0)),
            until: Some(SeqNum::new(3, 0, 0)),
            ..EventQuery::default()
        };
        let events = store.log().unwrap().events(&query).unwrap();
        let held: Vec<_> = events
            .iter()
            .map(|event| (event.seq_num.global, event.client_id.as_str()))
            .collect();
        assert_eq!(held, [(2, store.client_id()), (3, store.client_id())]);
    });
}

#[test]
fn a_count_by_sql() {
    kit::run(Setup::default(), |kit| async move {
        assert_eq!(count(&notes(&kit, 3).await), 3);
    });
}

#[test]
fn a_statement_that_writes() {
    kit::run(Setup::default(), |kit| async move {
        let store = notes(&kit, 3).await;
        let log = store.log().unwrap();
        for sql in [
            "insert into eventlog select * from eventlog limit 1",
            "delete from eventlog",
            "delete from eventlog returning *",
            "begin",
        ] {
            let refused = log.rows(sql, &[]).expect_err(sql);
            assert!(refused.contains("does not only read"), "{sql}: {refused}");
        }
        assert_eq!(count(&store), 3);
    });
}

/// A source that gives one token, valid for fifteen minutes.
struct Named;

impl Tokens for Named {
    fn token<'a>(&'a self, store_id: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            "token-log",
            store_id,
            ends,
        ))))
    }
}

#[test]
fn the_syncs_state() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let object = Cloud::serve().await;
        let mut opening = Opening::new(
            &folders(root.path()),
            "notes",
            "7c9e6679-7425-40de-944b-e07fc1f90ae7",
            schema(),
            spoken(),
            build(),
        );
        opening.given = Some(Given {
            origin: Origin::of_address(&object.origin).unwrap(),
            principal: "principal-1".to_string(),
            tokens: Arc::new(Named),
        });
        object.hold_pushes_of("token-log");
        let store = open(opening, &TaskTracker::new(), CancellationToken::new())
            .await
            .expect("the store opens");
        let mut state = store.log().unwrap().sync_state();
        store
            .commit(vec![note("n1", "Milk.").into()])
            .await
            .unwrap();
        assert_eq!(state.borrow_and_update().pending.len(), 1);
        object.let_pushes_go("token-log");
        let went = state.wait_for(|state| state.pending.is_empty());
        tokio::time::timeout(Duration::from_secs(10), went)
            .await
            .expect("the object takes the event")
            .unwrap();
        store.shut().await.unwrap();
    });
}

#[test]
fn a_store_that_is_shut() {
    kit::run(Setup::default(), |kit| async move {
        let store = notes(&kit, 1).await;
        store.shut().await.unwrap();
        assert!(store.log().is_none(), "a shut store gives its log");
    });
}
