//! A tool names the fields of words that somebody wrote for others: any path
//! passes there, in a store that syncs too, and no secret does
//! (checked-events).

use std::sync::Arc;
use std::time::Duration;

use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{Origin, SyncToken};

use super::*;
use crate::children::Halt;
use crate::kit::Cloud;
use crate::store::{open, Opening};
use crate::sync::{Given, Tokens};
use crate::tests::{build, folders, note, runtime, Asked};

/// A tool that names its text and its lines for written words, and knows a
/// folder.
fn named() -> Fields {
    Fields {
        written: &[("v1.Kept", "/text"), ("v1.Kept", "/lines/*")],
        folders: vec!["/srv/someone".to_string()],
        ..Fields::default()
    }
}

#[test]
fn words_that_name_paths() {
    with(named(), |store| async move {
        let words = format!(
            "Ask /health first.\r\n\n\tThen read ~/notes and {PATH},\nand build with -I/srv/someone/inc. \n"
        );
        takes(&store, vec![text(&words)]).await;
        let rows = store.tables().unwrap();
        let rows = rows.rows(r#"select "text" from "kept""#, &[]).unwrap();
        assert_eq!(rows[0]["text"], words);
    });
}

#[test]
fn a_path_in_what_the_tool_writes_by_itself() {
    with(named(), |store| async move {
        let kept = Kept {
            folder: "/health".to_string(),
            ..text("/health")
        };
        assert_eq!(refuses(&store, vec![kept]).await.1, path("/folder"));
    });
}

#[test]
fn each_item_of_a_list() {
    with(named(), |store| async move {
        let kept = Kept {
            lines: vec![PATH.to_string(), "/health".to_string()],
            ..Kept::default()
        };
        takes(&store, vec![kept]).await;
    });
}

#[test]
fn a_token_in_written_words() {
    with(named(), |store| async move {
        let words = format!("see {PATH}\nkey={}", token());
        let why = refuses(&store, vec![text(&words)]).await.1;
        assert_eq!(why, secret_on("/text", 2));
        let shown = format!("{why} {why:?}");
        assert!(shown.contains("holds a secret"), "{shown}");
        assert!(!shown.contains(&token()), "{shown}");
        assert!(!shown.contains(PATH), "{shown}");
    });
}

#[test]
fn a_mixed_run_in_written_words() {
    with(named(), |store| async move {
        assert_eq!(
            refuses(&store, vec![text(DIGEST)]).await.1,
            secret_of(SecretForm::MixedRun, "/text")
        );
    });
}

/// The strictest rule for a secret counts, and any path passes.
#[test]
fn a_field_named_twice() {
    const ROOT: &[(&str, &str)] = &[("v1.Kept", "/root")];
    let fields = Fields {
        paths: ROOT,
        identifiers: ROOT,
        repository_names: ROOT,
        written: ROOT,
        ..Fields::default()
    };
    let kept = |root: &str| Kept {
        root: root.to_string(),
        ..Kept::default()
    };
    with(fields, move |store| async move {
        assert_eq!(
            refuses(&store, vec![kept(DIGEST)]).await.1,
            secret_of(SecretForm::MixedRun, "/root")
        );
        takes(&store, vec![kept(PATH)]).await;
    });
}

/// A source that gives one token, valid for fifteen minutes.
struct Named;

impl Tokens for Named {
    fn token<'a>(&'a self, store_id: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        let token = SyncToken::new("token-written", store_id, ends);
        Box::pin(std::future::ready(Ok(token)))
    }
}

#[test]
fn written_words_in_a_store_that_syncs() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let object = Cloud::serve().await;
        let mut opening = Opening::new(
            &folders(root.path()),
            "notes",
            "7c9e6679-7425-40de-944b-e07fc1f90ae7",
            crate::tests::schema(),
            crate::tests::spoken(),
            build(),
        );
        opening.fields.written = &[("v1.NoteWritten", "/id"), ("v1.NoteWritten", "/text")];
        opening.given = Some(Given {
            origin: Origin::of_address(&object.origin).unwrap(),
            principal: "principal-1".to_string(),
            tokens: Arc::new(Named),
        });
        let store = open(opening, &TaskTracker::new(), CancellationToken::new())
            .await
            .expect("the store opens");
        let mut state = store.log().unwrap().sync_state();
        // The object gives back each note's id.
        store
            .commit(vec![note(PATH, &format!("see {PATH}")).into()])
            .await
            .expect("the store takes the note");
        let went = state.wait_for(|state| state.pending.is_empty());
        tokio::time::timeout(Duration::from_secs(10), went)
            .await
            .expect("the object takes the event")
            .unwrap();
        let ids: Vec<String> = object.log().into_iter().map(|(_, _, id)| id).collect();
        assert_eq!(ids, [PATH]);
        store.shut().await.unwrap();
    });
}
