//! A wait follows one thing's rows, on the kit's paused clock: a commit
//! about the thing wakes it, a read or a commit about another thing never
//! does, and the minute's backstop wakes it once a minute (resident-waits).

use std::sync::Arc;
use std::time::Duration;

use livestore::live_queries::Decoder;
use livestore::{query_db, DbQueryDef, QueryInput};
use livestore_schema::SqlValue;
use serde::Serialize;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::kit::{self, Kit, Setup};
use crate::store::OpenStore;
use crate::tests::{archived, test_store, test_store_spoken, written};
use crate::wait::{Ended, Watch, BACKSTOP};

/// The note that the waits follow.
const N1: &str = "note-00000001";

/// Another note.
const N2: &str = "note-00000002";

/// A note's row, as a wait keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
struct Note {
    text: String,
    archived: bool,
}

/// The note `text`, not archived.
fn kept(text: &str) -> Option<Note> {
    Some(Note {
        text: text.to_string(),
        archived: false,
    })
}

/// The query of the note `id`'s row.
fn note(id: &str) -> DbQueryDef<Option<Note>> {
    let decode: Decoder<Option<Note>> = Arc::new(|rows| {
        Ok(rows.first().map(|row| Note {
            text: row["text"].as_str().unwrap_or_default().to_string(),
            archived: row["archived"].as_i64() == Some(1),
        }))
    });
    query_db(QueryInput::new(
        r#"select "text", "archived" from "notes" where "id" = ?"#,
        vec![SqlValue::Text(id.to_string())],
        decode,
    ))
}

/// The kit's store, with the note `n1` written `Milk.`.
async fn with_n1(kit: &Kit) -> OpenStore {
    let store = kit.store(test_store(), test_store_spoken()).await;
    store.commit(vec![written(N1, "Milk.")]).await.unwrap();
    store
}

/// Whether the wait sleeps through all but the last second of its minute.
async fn sleeps<Q: crate::wait::ReadQuery>(watch: &mut Watch<Q>, stop: &CancellationToken) -> bool {
    tokio::time::timeout(BACKSTOP - Duration::from_secs(1), watch.changed(stop))
        .await
        .is_err()
}

mod changed {
    use super::*;

    #[test]
    fn wakes_on_a_commit_about_its_thing() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            let stop = CancellationToken::new();
            let mut watch = store.watch(note(N1)).unwrap();
            assert_eq!(watch.seen(), kept("Milk."));
            let before = Instant::now();
            store.commit(vec![written(N1, "Bread.")]).await.unwrap();
            watch.changed(&stop).await.unwrap();
            assert_eq!(Instant::now(), before, "the wait woke at its minute");
            assert_eq!(watch.seen(), kept("Bread."));
            assert!(sleeps(&mut watch, &stop).await, "the wait woke twice");
        });
    }

    #[test]
    fn sleeps_through_a_commit_about_another_thing() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            let stop = CancellationToken::new();
            let mut watch = store.watch(note(N1)).unwrap();
            watch.seen();
            store.commit(vec![written(N2, "Eggs.")]).await.unwrap();
            assert!(
                sleeps(&mut watch, &stop).await,
                "a commit about n2 woke n1's wait"
            );
        });
    }

    #[test]
    fn sleeps_through_reads_with_no_commit() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            let stop = CancellationToken::new();
            let mut watch = store.watch(note(N1)).unwrap();
            watch.seen();
            let live = store.store().unwrap();
            for _ in 0..100 {
                live.query_raw(r#"select * from "notes""#, &[]).unwrap();
                live.query(&note(N1));
                live.query(&note(N2));
            }
            assert!(sleeps(&mut watch, &stop).await, "a read woke the wait");
        });
    }

    #[test]
    fn sleeps_through_another_waits_read() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            let stop = CancellationToken::new();
            let mut first = store.watch(note(N1)).unwrap();
            let mut second = store.watch(note(N1)).unwrap();
            first.seen();
            second.seen();
            let (woke, slept) = tokio::join!(first.changed(&stop), async {
                tokio::time::sleep(BACKSTOP / 2).await;
                sleeps(&mut second, &stop).await
            });
            woke.unwrap();
            assert!(slept, "the first wait's read woke the second");
        });
    }

    #[test]
    fn wakes_sixty_times_in_an_idle_hour() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            let stop = CancellationToken::new();
            let mut watch = store.watch(note(N1)).unwrap();
            let started = Instant::now();
            let mut wakes = 0;
            while started.elapsed() < Duration::from_secs(60 * 60) {
                watch.changed(&stop).await.unwrap();
                assert_eq!(watch.seen(), kept("Milk."));
                wakes += 1;
            }
            assert_eq!(wakes, 60);
        });
    }

    #[test]
    fn wakes_at_once_for_a_commit_after_seen() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            let stop = CancellationToken::new();
            let mut watch = store.watch(note(N1)).unwrap();
            assert_eq!(watch.seen(), kept("Milk."));
            store.commit(vec![written(N1, "Bread.")]).await.unwrap();
            let before = Instant::now();
            watch.changed(&stop).await.unwrap();
            assert_eq!(Instant::now(), before, "the wait did not wake at once");
            assert_eq!(watch.seen(), kept("Bread."));
        });
    }
}

mod until {
    use super::*;

    /// The test of the fact: the note is archived, with its text.
    fn archived_text(note: &Option<Note>) -> Option<String> {
        note.as_ref()
            .filter(|note| note.archived)
            .map(|note| note.text.clone())
    }

    #[test]
    fn returns_at_once_where_the_fact_holds() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            store.commit(vec![archived(N1)]).await.unwrap();
            let stop = CancellationToken::new();
            let mut watch = store.watch(note(N1)).unwrap();
            let before = Instant::now();
            let answer = watch.until(&stop, archived_text).await;
            assert_eq!(answer, Ok("Milk.".to_string()));
            assert_eq!(Instant::now(), before);
        });
    }

    #[test]
    fn returns_once_a_commit_makes_the_fact_hold() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            let stop = CancellationToken::new();
            let mut watch = store.watch(note(N1)).unwrap();
            let before = Instant::now();
            let (answer, ()) = tokio::join!(watch.until(&stop, archived_text), async {
                tokio::time::sleep(Duration::from_secs(10)).await;
                store.commit(vec![archived(N1)]).await.unwrap();
            });
            assert_eq!(answer, Ok("Milk.".to_string()));
            assert_eq!(before.elapsed(), Duration::from_secs(10));
        });
    }

    #[test]
    fn ends_saying_stopped_at_the_stop() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            let stop = CancellationToken::new();
            let mut watch = store.watch(note(N1)).unwrap();
            let (answer, ()) = tokio::join!(watch.until(&stop, archived_text), async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                stop.cancel();
            });
            assert_eq!(answer, Err(Ended::Stopped));
            assert!(answer.unwrap_err().to_string().contains("stopped"));
        });
    }

    #[test]
    fn ends_saying_shut_when_the_store_shuts() {
        kit::run(Setup::default(), |kit| async move {
            let store = with_n1(&kit).await;
            let stop = CancellationToken::new();
            let mut watch = store.watch(note(N1)).unwrap();
            let (answer, ()) = tokio::join!(watch.until(&stop, archived_text), async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                store.shut().await.unwrap();
            });
            assert_eq!(answer, Err(Ended::Shut));
            assert!(answer.unwrap_err().to_string().contains("shut"));
        });
    }
}
