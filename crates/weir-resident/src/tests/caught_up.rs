//! A store's health says whether its copy has caught up with its object,
//! with the object's head and the copy's, and a tool waits for its copy to
//! catch up within the bound it names (store-sync-health,
//! a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
//!
//! A first client puts its notes on the store's object on 127.0.0.1, and a
//! fresh copy of the store, on a second client, syncs with the object in
//! an order the test forces: the object holds the second client's pull
//! with no answer until the test lets it go, or answers it with its first
//! events and the count that remains, and nothing after. The test can let
//! the pull go while LiveStore makes the copy's session, after it copies
//! the leader's tables into the session and before it reads the leader's
//! head, so that the leader takes the first events between the two.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use livestore_core::GlobalEvent;
use livestore_sync::{Leader, PageInfo, PullItem, PullResItem};
use proptest::prelude::*;
use serde_json::json;
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{Origin, SyncToken};
use weir_bounded::Halt;

use super::ahead::{client, ids, within};
use super::health::{cloud, once};
use super::{build, folders, note, runtime, schema, spoken, Asked};
use crate::health::{CaughtUp, CloudSync, Heads, NotCaughtUp, SyncFailure, SyncHealth};
use crate::kit::Cloud;
use crate::store::{open, Between, OpenStore, Opening};
use crate::sync::{object_head, Given, Tokens};

/// How long a test waits for a step of its order.
const STEP: Duration = Duration::from_secs(10);

/// The token of the client that puts its notes on the object.
const FIRST: &str = "token-first";

/// The token of the client whose copy is fresh.
const SECOND: &str = "token-second";

/// How many notes the object holds before the fresh copy opens.
const NOTES: usize = 3;

/// The drive of the tests' store.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// A source that gives one token at each ask, valid for fifteen minutes.
struct Named(&'static str);

impl Tokens for Named {
    fn token<'a>(&'a self, store_id: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            self.0, store_id, ends,
        ))))
    }
}

/// Opens `notes_<drive>` with the folders of `root`, synced with `object`
/// with `token` at each ask, and with `between` run after LiveStore copies
/// the leader's tables into the store's session and before it reads the
/// leader's head.
async fn forced(
    root: &Path,
    object: &Cloud,
    token: &'static str,
    between: Between,
    tasks: &TaskTracker,
) -> OpenStore {
    let mut opening = Opening::new(&folders(root), "notes", DRIVE, schema(), spoken(), build());
    opening.given = Some(Given {
        origin: Origin::of_address(&object.origin).unwrap(),
        principal: "principal-1".to_string(),
        tokens: Arc::new(Named(token)),
    });
    opening.between = Some(between);
    open(opening, tasks, CancellationToken::new())
        .await
        .expect("the store opens")
}

/// Returns once `leader` holds the object's events up to `head`, looking
/// every 10 ms for at most [`STEP`]. It blocks its thread, since LiveStore
/// runs the step that calls it with no await.
fn leader_holds(leader: &Leader, head: i64) {
    let states = leader.sync_state();
    let ends = Instant::now() + STEP;
    tokio::task::block_in_place(|| {
        while states.borrow().upstream_head.global < head {
            assert!(
                Instant::now() < ends,
                "the leader did not hold event {head} within {STEP:?}: {:?}",
                *states.borrow()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    });
}

/// Puts [`NOTES`] notes on `object` through a first client of the store
/// with the folders of `root`, and shuts that client.
async fn put_notes(object: &Cloud, root: &std::path::Path, tasks: &TaskTracker) {
    let first = client(root, object, FIRST, tasks).await;
    let notes = (1..=NOTES)
        .map(|at| note(&format!("note-{at}"), "Milk.").into())
        .collect();
    first.commit(notes).await.unwrap();
    within(
        STEP,
        || object.log().len() == NOTES,
        "the notes at the object",
    )
    .await;
    first.shut().await.unwrap();
}

#[test]
fn a_fresh_copy_of_a_store_whose_object_holds_events() {
    let (first_root, second_root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let object = Cloud::serve().await;
        let tasks = TaskTracker::new();
        put_notes(&object, first_root.path(), &tasks).await;
        object.hold_pulls_of(SECOND);

        let fresh = client(second_root.path(), &object, SECOND, &tasks).await;
        within(
            STEP,
            || !object.pulls_of(SECOND).is_empty(),
            "the fresh copy's pull",
        )
        .await;
        let behind = once(&fresh, "a connection", |sync| sync.connected).await;
        assert!(!behind.caught_up, "{behind:?}");
        assert!(!fresh.health().caught_up(), "{behind:?}");
        assert_eq!(
            behind.heads,
            Heads {
                object: None,
                copy: 0
            }
        );
        assert!(ids(&fresh).is_empty(), "the copy holds no note yet");

        object.let_pulls_go(SECOND);
        let caught = fresh.caught_up(STEP).await;
        let heads = Heads {
            object: Some(3),
            copy: 3,
        };
        assert_eq!(caught, Ok(CaughtUp::At(heads)));
        let sync = cloud(&fresh);
        assert!(sync.caught_up, "{sync:?}");
        assert_eq!(sync.heads, heads);
        assert_eq!(sync.behind(fresh.id()), None);
        assert_eq!(ids(&fresh), ["note-1", "note-2", "note-3"]);
        fresh.shut().await.unwrap();
    });
}

#[test]
fn a_wait_whose_pull_stalls() {
    let (first_root, second_root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let object = Arc::new(Cloud::serve().await);
        let tasks = TaskTracker::new();
        put_notes(&object, first_root.path(), &tasks).await;
        object.hold_pulls_of(SECOND);
        object.stall_after(SECOND, 1);

        let held = object.clone();
        let between: Between = Arc::new(move |leader| {
            held.let_pulls_go(SECOND);
            leader_holds(leader, 1);
        });
        let fresh = forced(second_root.path(), &object, SECOND, between, &tasks).await;
        once(&fresh, "the copy's first note", |sync| sync.heads.copy == 1).await;
        let within = Duration::from_millis(200);
        let Err(not) = fresh.caught_up(within).await else {
            panic!("the copy caught up: {:?}", cloud(&fresh));
        };
        assert_eq!(not.store, fresh.id());
        assert_eq!(not.within, within);
        assert!(!not.sync.caught_up, "{not:?}");
        assert_eq!(
            not.sync.heads,
            Heads {
                object: Some(3),
                copy: 1
            }
        );
        assert_eq!(
            not.to_string(),
            format!(
                "the copy of the store {} has not caught up with its object: \
                 the object's head was event 3 when the sync connected, \
                 and the copy holds its events up to event 1, after a wait of 200 ms",
                fresh.id()
            )
        );
        assert_eq!(ids(&fresh), ["note-1"]);
        fresh.shut().await.unwrap();
    });
}

#[test]
fn a_store_of_the_drive_local_is_caught_up() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let opening = Opening::new(
            &folders(state.path()),
            "notes",
            "local",
            schema(),
            spoken(),
            build(),
        );
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .expect("the store opens");
        assert_eq!(store.health(), SyncHealth::NoBackend);
        assert!(store.health().caught_up());
        assert_eq!(
            store.caught_up(Duration::ZERO).await,
            Ok(CaughtUp::NoBackend)
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn the_words_of_a_copy_that_no_pull_has_reached() {
    let at = OffsetDateTime::from_unix_timestamp(1_797_564_920).unwrap();
    let sync = CloudSync {
        connected: false,
        waiting: 0,
        caught_up: false,
        heads: Heads {
            object: None,
            copy: 0,
        },
        last_error: Some(SyncFailure {
            words: "IsOfflineError: socket closed".to_string(),
            at,
        }),
        token_refusal: None,
        push_refusal: None,
        facts_refusal: None,
        last_answer: None,
        head_refusal: None,
        proof: None,
    };
    assert_eq!(
        sync.behind("notes_d1").as_deref(),
        Some(
            "the copy of the store notes_d1 has not caught up with its object: \
             no pull of the sync has had the object's answer, \
             and the copy holds none of its events; \
             the store is not connected to its object; \
             the sync's last error, at 2026-12-18T03:35:20Z: IsOfflineError: socket closed"
        )
    );
    let not = NotCaughtUp {
        store: "notes_d1".to_string(),
        within: Duration::from_secs(60),
        sync: Box::new(CloudSync {
            connected: true,
            last_error: None,
            ..sync
        }),
    };
    assert_eq!(
        not.to_string(),
        "the copy of the store notes_d1 has not caught up with its object: \
         no pull of the sync has had the object's answer, \
         and the copy holds none of its events, after a wait of 60 seconds"
    );
}

/// The event numbered `at`, a note of another client.
fn event(at: i64) -> PullItem {
    PullItem {
        event_encoded: GlobalEvent {
            name: "v1.NoteWritten".to_string(),
            args: json!({"id": format!("note-{at}"), "text": "Milk."}),
            seq_num: at,
            parent_seq_num: at - 1,
            client_id: "another".to_string(),
            session_id: "session".to_string(),
        },
        metadata: None,
    }
}

proptest! {
    /// However the object pages the events after a pull's cursor, the
    /// pull's first answer gives the number of the object's last event,
    /// and an answer that does not say how many remain gives none.
    #[test]
    fn a_first_answer_however_the_object_pages_it(
        cursor in 0i64..10_000,
        after in 0usize..300,
        page in 0usize..300,
    ) {
        let page = page.min(after);
        let batch = (1..=page).map(|at| event(cursor + i64::try_from(at).unwrap())).collect();
        let remaining = after - page;
        let page_info = if remaining > 0 {
            PageInfo::MoreKnown { remaining: u64::try_from(remaining).unwrap() }
        } else {
            PageInfo::NoMore
        };
        let answer = PullResItem { batch, page_info };
        let last = cursor + i64::try_from(after).unwrap();
        prop_assert_eq!(object_head(cursor, &answer), Some(last));
        let unknown = PullResItem { page_info: PageInfo::MoreUnknown, ..answer };
        prop_assert_eq!(object_head(cursor, &unknown), None);
    }
}
