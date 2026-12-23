//! A push that the store's object answers is ahead pulls the events after
//! the store's head, rebases the store's waiting events on them and pushes
//! them again, and a socket that drops between that answer and the retry
//! leaves no event behind (store-sync,
//! a-stores-leader-records-its-cause-and-pulls-again-after-a-failed-pull).
//!
//! Two clients of one store sync with the store's object on 127.0.0.1, in
//! an order the test forces: each commits a note, the first's push goes
//! through, and the object never sends it to the second, whose first live
//! pull it leaves off its list, so the second's push meets the object's
//! answer that it is ahead.
//!
//! A read of the first client's notes can meet the write of the second
//! note into its session: the test holds the read between LiveStore's
//! select and the keep of its rows in the session's cache until the second
//! note is in the session. A cache that kept the read's rows after the
//! write would give the first note alone to every later read, and the
//! next read must give both notes.

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::Interest;
use tracing::{Event, Metadata, Subscriber};
use weir_attach::{Origin, SyncToken};
use weir_bounded::Halt;

use super::commit::notes_of;
use super::health::cloud;
use super::{build, folders, note, runtime, schema, spoken, Asked};
use crate::check::Spoken;
use crate::health::CloudSync;
use crate::kit::Cloud;
use crate::store::{open, OpenStore, Opening};
use crate::sync::{Given, Tokens};

/// The drive of the tests' store.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// How long a test waits for a step of its order.
const STEP: Duration = Duration::from_secs(10);

/// The bound within which both notes reach the object once the second
/// client's push meets the answer that the object is ahead.
const BOUND: Duration = Duration::from_secs(10);

/// The token of the first client, which names it to the object.
const FIRST: &str = "token-first";

/// The token of the second client.
const SECOND: &str = "token-second";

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

/// Opens `notes_<drive>` with the folders of `root`, synced with the
/// object as the tool gives, with `token` at each ask.
pub(crate) async fn client(
    root: &Path,
    object: &Cloud,
    token: &'static str,
    tasks: &TaskTracker,
) -> OpenStore {
    client_until(
        root,
        object,
        token,
        spoken(),
        tasks,
        CancellationToken::new(),
    )
    .await
}

/// Opens the store as [`client`] does, as the cloud speaks it `spoken`,
/// until its shut or `stop`.
pub(crate) async fn client_until(
    root: &Path,
    object: &Cloud,
    token: &'static str,
    spoken: Spoken,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> OpenStore {
    let mut opening = Opening::new(&folders(root), "notes", DRIVE, schema(), spoken, build());
    opening.given = Some(Given {
        origin: Origin::of_address(&object.origin).unwrap(),
        principal: "principal-1".to_string(),
        tokens: Arc::new(Named(token)),
    });
    open(opening, tasks, stop).await.expect("the store opens")
}

/// Waits up to `limit` for `done` to hold, and otherwise fails naming
/// `what`.
pub(crate) async fn within(limit: Duration, done: impl Fn() -> bool, what: &str) {
    tokio::time::timeout(limit, async {
        while !done() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{what} did not come within {limit:?}"));
}

/// The ids of the notes that `store` holds, in their order.
pub(crate) fn ids(store: &OpenStore) -> Vec<String> {
    notes_of(&store.store().expect("the store is open"))
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

/// Runs the forced order with two clients of one store, the object
/// directed by `direct` before either opens, and returns the object and
/// the second client's sync once both notes reached the object, the
/// second's push having met the answer that the object is ahead. Both
/// stores are shut at the end.
fn forced(direct: impl FnOnce(&Cloud)) -> (Cloud, CloudSync) {
    let (first_root, second_root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let object = Cloud::serve().await;
        object.unlist_first_pull_of(SECOND);
        direct(&object);
        let tasks = TaskTracker::new();
        let first = client(first_root.path(), &object, FIRST, &tasks).await;
        let second = client(second_root.path(), &object, SECOND, &tasks).await;
        within(
            STEP,
            || !object.pulls_of(FIRST).is_empty() && !object.pulls_of(SECOND).is_empty(),
            "a pull of each client",
        )
        .await;

        first
            .commit(vec![note("note-first", "Milk.").into()])
            .await
            .unwrap();
        within(
            STEP,
            || object.log().len() == 1,
            "the first note at the object",
        )
        .await;
        second
            .commit(vec![note("note-second", "Bread.").into()])
            .await
            .unwrap();
        within(
            STEP,
            || object.aheads_of(SECOND) >= 1,
            "the object's answer to the second push that it is ahead",
        )
        .await;

        within(
            BOUND,
            || object.log().len() == 2 && cloud(&second).waiting == 0 && cloud(&first).waiting == 0,
            "both notes at the object, and no event waiting on either client",
        )
        .await;
        assert_eq!(
            object.log(),
            [
                (1, 0, "note-first".to_string()),
                (2, 1, "note-second".to_string()),
            ],
            "each note once, the second rebased on the first",
        );
        let both = ["note-first".to_string(), "note-second".to_string()];
        within(
            STEP,
            || ids(&first) == both,
            "both notes on the first client",
        )
        .await;
        assert_eq!(ids(&second), both, "both notes on the second client");
        let sync = cloud(&second);
        first.shut().await.unwrap();
        second.shut().await.unwrap();
        (object, sync)
    })
}

#[test]
fn two_clients_of_one_store() {
    let (object, sync) = forced(|_| {});
    assert_eq!(object.sockets_of(SECOND), 1, "the second client's sockets");
    assert_eq!(sync.last_error, None, "{sync:?}");
}

/// The name of LiveStore's span of each select of a session's database,
/// which records whether the select's rows came from the session's cache
/// after the select and before the cache keeps them.
const SELECT: &str = "sql-in-memory-select";

/// A read held at LiveStore's span of its select where the select missed
/// the session's cache: after the select read its rows and before the
/// cache keeps them, until the test lets it go. It holds one read alone.
#[derive(Default)]
struct Hold {
    /// Whether a read is held, and whether the test let it go.
    state: Mutex<(bool, bool)>,
    changed: Condvar,
}

impl Hold {
    fn state(&self) -> MutexGuard<'_, (bool, bool)> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Holds the reading thread until the test lets it go, where no read
    /// was held before.
    fn hold(&self) {
        let mut state = self.state();
        if state.0 {
            return;
        }
        state.0 = true;
        self.changed.notify_all();
        while !state.1 {
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Whether a read is held.
    fn held(&self) -> bool {
        self.state().0
    }

    /// Lets the held read go.
    fn let_go(&self) {
        self.state().1 = true;
        self.changed.notify_all();
    }
}

/// The subscriber of the reading thread: it takes LiveStore's span of each
/// select alone, and holds the thread where the span records that the
/// select missed the cache.
struct Holding(Arc<Hold>);

/// Whether a span's record says that its select missed the cache.
struct Missed(bool);

impl Visit for Missed {
    fn record_bool(&mut self, field: &Field, value: bool) {
        if field.name() == "sql.cached" && !value {
            self.0 = true;
        }
    }

    fn record_debug(&mut self, _: &Field, _: &dyn fmt::Debug) {}
}

impl Subscriber for Holding {
    fn register_callsite(&self, _: &'static Metadata<'static>) -> Interest {
        Interest::sometimes()
    }

    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.name() == SELECT
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, values: &Record<'_>) {
        let mut missed = Missed(false);
        values.record(&mut missed);
        if missed.0 {
            self.0.hold();
        }
    }

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, _: &Event<'_>) {}

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

/// The first client reads its notes while it holds the first note alone,
/// and the read is held after its select and before the session's cache
/// keeps its rows, until the second note has come into the first client's
/// session, whose write of it the read meets. The read gives the first
/// note alone, and the first client's next read gives both notes.
#[test]
fn a_read_that_the_second_note_meets() {
    let (first_root, second_root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let object = Cloud::serve().await;
        object.unlist_first_pull_of(SECOND);
        let tasks = TaskTracker::new();
        let first = client(first_root.path(), &object, FIRST, &tasks).await;
        let second = client(second_root.path(), &object, SECOND, &tasks).await;
        within(
            STEP,
            || !object.pulls_of(FIRST).is_empty() && !object.pulls_of(SECOND).is_empty(),
            "a pull of each client",
        )
        .await;
        first
            .commit(vec![note("note-first", "Milk.").into()])
            .await
            .unwrap();
        within(
            STEP,
            || object.log().len() == 1,
            "the first note at the object",
        )
        .await;

        let hold = Arc::new(Hold::default());
        let session = first.store().expect("the store is open");
        let holding = Holding(hold.clone());
        let read = std::thread::spawn(move || {
            tracing::subscriber::with_default(holding, || notes_of(&session))
        });
        within(
            STEP,
            || hold.held(),
            "the first client's read held after its select",
        )
        .await;
        second
            .commit(vec![note("note-second", "Bread.").into()])
            .await
            .unwrap();
        within(
            BOUND,
            || object.log().len() == 2 && cloud(&first).heads.copy == 2,
            "both notes at the object, and the second in the first client's session",
        )
        .await;
        hold.let_go();
        let read: Vec<String> = read
            .join()
            .expect("the held read ends")
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(
            read,
            ["note-first"],
            "the held read, selected before the second note"
        );

        let both = ["note-first".to_string(), "note-second".to_string()];
        within(
            STEP,
            || ids(&first) == both,
            "both notes on the first client",
        )
        .await;
        first.shut().await.unwrap();
        second.shut().await.unwrap();
    });
}

#[test]
fn a_socket_that_drops_between_the_answer_and_the_retry() {
    let (object, _) = forced(|object| object.drop_after_ahead(SECOND));
    assert_eq!(object.sockets_of(SECOND), 2, "the second client's sockets");
    assert_eq!(
        object.pulls_of(SECOND).last(),
        Some(&None),
        "the second client's pull on its new socket, from its head, which holds no event of the object",
    );
}

#[test]
fn a_socket_that_closes_as_a_page_comes() {
    let (first_root, second_root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let object = Cloud::serve().await;
        object.close_after_page_to(SECOND);
        let tasks = TaskTracker::new();
        let first = client(first_root.path(), &object, FIRST, &tasks).await;
        let second = client(second_root.path(), &object, SECOND, &tasks).await;
        within(
            STEP,
            || !object.pulls_of(FIRST).is_empty() && !object.pulls_of(SECOND).is_empty(),
            "a pull of each client",
        )
        .await;
        first
            .commit(vec![note("note-first", "Milk.").into()])
            .await
            .unwrap();
        within(
            STEP,
            || object.log().len() == 1,
            "the first note at the object",
        )
        .await;
        second
            .commit(vec![note("note-second", "Bread.").into()])
            .await
            .unwrap();
        within(
            BOUND,
            || object.log().len() == 2 && cloud(&second).waiting == 0,
            "the second note at the object, and no event waiting on the second client",
        )
        .await;
        assert_eq!(
            object.log(),
            [
                (1, 0, "note-first".to_string()),
                (2, 1, "note-second".to_string()),
            ],
            "each note once, the second after the first",
        );
        assert_eq!(object.sockets_of(SECOND), 2, "the second client's sockets");
        first.shut().await.unwrap();
        second.shut().await.unwrap();
    });
}

/// The token of the one client of a job.
const JOB: &str = "token-job";

#[test]
fn a_publish_and_a_follow_back_to_back() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let object = Cloud::serve().await;
        let tasks = TaskTracker::new();
        let publish = client(root.path(), &object, JOB, &tasks).await;
        publish
            .commit(vec![note("note-publish", "Milk.").into()])
            .await
            .unwrap();
        within(
            STEP,
            || object.log().len() == 1 && cloud(&publish).waiting == 0,
            "the publish's note at the object, and taken",
        )
        .await;
        publish.shut().await.unwrap();

        object.list_late(JOB);
        let follow = client(root.path(), &object, JOB, &tasks).await;
        within(
            STEP,
            || object.pulls_of(JOB).len() == 2,
            "the follow's pull",
        )
        .await;
        follow
            .commit(vec![note("note-follow", "Bread.").into()])
            .await
            .unwrap();
        within(
            BOUND,
            || object.log().len() == 2 && cloud(&follow).waiting == 0,
            "the follow's note at the object, and no event waiting",
        )
        .await;
        assert_eq!(
            object.log(),
            [
                (1, 0, "note-publish".to_string()),
                (2, 1, "note-follow".to_string()),
            ],
            "each note once, the follow's after the publish's",
        );
        assert_eq!(object.sockets_of(JOB), 2, "the job's sockets");
        follow.shut().await.unwrap();
    });
}
