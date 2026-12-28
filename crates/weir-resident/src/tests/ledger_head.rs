//! A host's take of its account ledger's head: the judge of each head
//! against the copy's synced events and the last head taken, as one
//! property test, and the take of an open ledger copy synced with the
//! fake cloud on 127.0.0.1, which answers the key's address and the
//! snapshot ask as the test directs (ledger-heads, store-sync-health,
//! a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
//! a-hosts-snapshot-ask-cuts-its-account-ledger,
//! a-rule-over-every-input-is-one-property-test).
//!
//! A writer, a client of the store's object of its own, puts its notes on
//! the object, and the ledger copy pulls them. Each test runs on the real
//! clock, as the tests of a copy's wait to catch up do: a paused clock
//! jumps past each try's limit while a socket's answer is on its way, so a
//! take's calls would stop at their limit.

use std::path::Path;
use std::time::Duration;

use proptest::prelude::*;
use serde_json::json;
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::HeadWords;
use weir_tree::{leaf, Event, TreeHash};

use super::ahead::{client, within};
use super::health::cloud;
use super::{build, folders, note, runtime, schema, spoken};
use crate::kit::cloud::{head_note, signed, CLIENT, DOMAIN, OTHER_SEED, SEED, SESSION, TOKEN};
use crate::kit::Cloud;
use crate::ledger_head::{
    judged, take_within, HeadAt, HeadError, HeadRefusal, HeadTake, Judged, UnderHead, LEDGER_HEAD,
};
use crate::store::{open, OpenStore, Opening};

/// The event `number` of a ledger's log, with the arguments `args`.
pub(crate) fn logged(number: u64, args: u64) -> Event {
    Event {
        number,
        parent: number - 1,
        name: "v1.NoteWritten".into(),
        args: json!({"id": format!("note-{number}"), "text": args}),
        client: "client-1".into(),
        session: "session-1".into(),
    }
}

/// The root of the tree over `leaves`, as RFC 9162's MTH defines it,
/// written apart from the tree's crate's edge.
pub(crate) fn mth(leaves: &[TreeHash]) -> TreeHash {
    match leaves {
        [] => TreeHash(sha256(&[])),
        [one] => *one,
        _ => {
            let k = 1 << (leaves.len() - 1).ilog2();
            let (left, right) = (mth(&leaves[..k]), mth(&leaves[k..]));
            TreeHash(sha256(&[&[1u8][..], &left.0, &right.0].concat()))
        }
    }
}

/// The SHA-256 of `bytes`.
fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::{Digest as _, Sha256};
    Sha256::digest(bytes).into()
}

/// The head at `size` over `log`.
pub(crate) fn head_over(log: &[Event], size: usize) -> HeadAt {
    let leaves: Vec<TreeHash> = log[..size].iter().map(leaf).collect();
    HeadAt {
        size: size as u64,
        root: mth(&leaves),
    }
}

/// A head over a log: the size, whether it is over the log with one event
/// changed, and which event.
#[derive(Debug, Clone)]
struct Drawn {
    size: usize,
    changed: Option<usize>,
}

/// The head `drawn` over `log`, of which the changed log changes one
/// event's arguments.
fn head_of(log: &[Event], drawn: &Drawn) -> HeadAt {
    let size = drawn.size.min(log.len());
    match drawn.changed {
        None => head_over(log, size),
        Some(at) => {
            let mut changed = log.to_vec();
            if let Some(event) = changed.get_mut(at % log.len().max(1)) {
                event.args = json!({"changed": true});
            }
            head_over(&changed, size)
        }
    }
}

fn drawn() -> impl Strategy<Value = Drawn> {
    (0usize..=8, proptest::option::of(0usize..8))
        .prop_map(|(size, changed)| Drawn { size, changed })
}

proptest! {
    /// For every log, every last head or none and every new head, each over
    /// the log or over a log with one event changed, at any size up to the
    /// log's, the judge takes the new head exactly where the copy's events
    /// give both roots and the new head is the larger, keeps the last
    /// exactly where they give both and the new head is no larger, and
    /// refuses otherwise, naming each root they do not give.
    #[test]
    fn any_log_and_any_two_heads(
        args in proptest::collection::vec(0u64..4, 0..8),
        last in proptest::option::of(drawn()),
        new in drawn(),
    ) {
        let log: Vec<Event> = args
            .iter()
            .enumerate()
            .map(|(at, args)| logged(at as u64 + 1, *args))
            .collect();
        let last = last.map(|last| head_of(&log, &last));
        let new = head_of(&log, &new);
        let gives = |head: &HeadAt| head_over(&log, head.size as usize) == *head;
        let mut unproduced = Vec::new();
        if !gives(&new) {
            unproduced.push(new);
        }
        if let Some(last) = last.filter(|last| !gives(last)) {
            unproduced.push(last);
        }
        let expected = if !unproduced.is_empty() {
            Judged::Refused { unproduced }
        } else if last.is_some_and(|last| new.size <= last.size) {
            Judged::Kept
        } else {
            Judged::Taken
        };
        prop_assert_eq!(judged(&log, last, new), expected);
    }
}

/// How long a test waits for a step of its order, and the bound of each
/// take but the one that stays behind.
const STEP: Duration = Duration::from_secs(10);

/// The token of the ledger copy, which names it to the object: the one
/// that the kit's attachment gives.
const COPY: &str = TOKEN;

/// The token of the writer, which puts its notes on the object.
const WRITER: &str = "token-writer";

/// The ledger copy's store id.
const STORE: &str = "ledger_acct-1";

/// The words of the tests' heads.
fn words() -> HeadWords {
    HeadWords::new(DOMAIN, "example").unwrap()
}

/// The origin of each head of the ledger copy.
fn origin() -> String {
    format!("{DOMAIN}/Ledger/{STORE}")
}

/// Opens the ledger copy of the account `acct-1` with the folders of
/// `root`, synced with `object` as the host that the kit's attachment in
/// `root` attaches, with [`COPY`] at each ask.
async fn copy(root: &Path, object: &Cloud, tasks: &TaskTracker) -> OpenStore {
    let mut opening = Opening::ledger(&folders(root), "acct-1", schema(), spoken(), build());
    opening.attached = Some(object.attached(root, "acct-1"));
    open(opening, tasks, CancellationToken::new())
        .await
        .expect("the copy opens")
}

/// The number of the object's events that `store`'s leader holds.
fn upstream(store: &OpenStore) -> i64 {
    store.leader().map_or(0, |leader| {
        leader.sync_state().borrow().upstream_head.global
    })
}

/// Returns once `store` holds `count` of the object's events.
async fn holds(store: &OpenStore, count: i64) {
    within(STEP, || upstream(store) >= count, "the copy's events").await;
}

/// A writer of notes on `object`, with the folders of `root`.
struct Writer {
    store: OpenStore,
    written: usize,
}

impl Writer {
    async fn new(root: &Path, object: &Cloud, tasks: &TaskTracker) -> Writer {
        Writer {
            store: client(root, object, WRITER, tasks).await,
            written: 0,
        }
    }

    /// Puts `count` more notes on `object`.
    async fn put(&mut self, object: &Cloud, count: usize) {
        let notes = (self.written + 1..=self.written + count)
            .map(|at| note(&format!("note-{at}"), "Milk.").into())
            .collect();
        self.store.commit(notes).await.unwrap();
        self.written += count;
        let written = self.written;
        within(
            STEP,
            || object.log().len() == written,
            "the notes at the object",
        )
        .await;
    }
}

/// The scratch folders of a test, the object, its tasks, a writer and the
/// ledger copy, which holds the writer's first `notes` notes.
struct Scene {
    root: tempfile::TempDir,
    writer_root: tempfile::TempDir,
    object: Cloud,
    tasks: TaskTracker,
    writer: Writer,
    copy: OpenStore,
    opened: OffsetDateTime,
}

impl Scene {
    /// The scene with `notes` notes on the object, the object directed by
    /// `direct` before the copy opens, and the copy holding `held` of the
    /// notes.
    async fn new(notes: usize, held: usize, direct: impl FnOnce(&Cloud)) -> Scene {
        let (root, writer_root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let object = Cloud::serve().await;
        let tasks = TaskTracker::new();
        let mut writer = Writer::new(writer_root.path(), &object, &tasks).await;
        writer.put(&object, notes).await;
        direct(&object);
        let opened = OffsetDateTime::now_utc();
        let copy = copy(root.path(), &object, &tasks).await;
        holds(&copy, held as i64).await;
        Scene {
            root,
            writer_root,
            object,
            tasks,
            writer,
            copy,
            opened,
        }
    }

    /// The scene with `notes` notes on the object, all held by the copy.
    async fn holding(notes: usize) -> Scene {
        Scene::new(notes, notes, |_| {}).await
    }

    /// Puts `count` more notes on the object, and returns once the copy
    /// holds them.
    async fn put(&mut self, count: usize) {
        self.writer.put(&self.object, count).await;
        holds(&self.copy, self.writer.written as i64).await;
    }

    /// The take of the copy's head.
    async fn take(&self) -> Result<HeadTake, HeadError> {
        self.copy.take_ledger_head(&words(), STEP).await
    }

    /// The head at `size` of the object's log, as the object answers it.
    fn head(&self, size: u64) -> HeadAt {
        HeadAt {
            size,
            root: self.object.root_at(size),
        }
    }

    /// The note that the copy's folder keeps as its last head, or none.
    fn kept(&self) -> Option<String> {
        std::fs::read_to_string(self.copy.folder().join(LEDGER_HEAD)).ok()
    }

    async fn end(self) {
        self.copy.shut().await.unwrap();
        self.writer.store.shut().await.unwrap();
        drop((self.root, self.writer_root));
    }
}

/// The head taken by `take`, with the head before it.
fn taken(take: Result<HeadTake, HeadError>) -> (u64, Option<u64>, String) {
    match take {
        Ok(HeadTake::Taken { head, before }) => (
            head.size(),
            before.map(|before| before.size()),
            head.note().to_string(),
        ),
        other => panic!("no head was taken: {other:?}"),
    }
}

/// The head kept and the head answered, by size, of `take`.
fn kept(take: Result<HeadTake, HeadError>) -> (u64, u64) {
    match take {
        Ok(HeadTake::Kept { last, answered }) => (last.size(), answered.size()),
        other => panic!("the last head was not kept: {other:?}"),
    }
}

/// Why `take` checked no head.
fn not_checked(take: Result<HeadTake, HeadError>) -> String {
    match take {
        Err(HeadError::NotChecked { store, why }) => {
            assert_eq!(store, STORE);
            why
        }
        other => panic!("the head was checked: {other:?}"),
    }
}

#[test]
fn a_store_that_is_not_the_ledgers_copy() {
    let (root, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let object = Cloud::serve().await;
        let tasks = TaskTracker::new();
        let notes = client(root.path(), &object, WRITER, &tasks).await;
        let error = notes.take_ledger_head(&words(), STEP).await.unwrap_err();
        assert!(
            matches!(&error, HeadError::NotALedgerCopy { store } if store == notes.id()),
            "{error:?}"
        );
        assert!(error.to_string().contains(notes.id()), "{error}");
        let opening = Opening::ledger(
            &folders(other.path()),
            "acct-1",
            schema(),
            spoken(),
            build(),
        );
        let unsynced = open(opening, &tasks, CancellationToken::new())
            .await
            .unwrap();
        let error = unsynced.take_ledger_head(&words(), STEP).await.unwrap_err();
        assert!(
            matches!(&error, HeadError::NotALedgerCopy { store } if store == STORE),
            "{error:?}"
        );
        assert_eq!(object.gets(), Vec::new(), "a request reached the cloud");
        notes.shut().await.unwrap();
        unsynced.shut().await.unwrap();
    });
}

#[test]
fn the_calls_of_a_take() {
    runtime().block_on(async {
        let scene = Scene::holding(2).await;
        assert_eq!(taken(scene.take().await).0, 2);
        assert_eq!(
            scene.object.gets(),
            [
                ("/.well-known/example/tree-head-key".to_string(), None),
                (
                    format!("/sync/snapshot?storeId={STORE}"),
                    Some(format!("Bearer {COPY}"))
                ),
            ]
        );
        scene.end().await;
    });
}

#[test]
fn a_head_of_another_key() {
    runtime().block_on(async {
        let mut scene = Scene::holding(1).await;
        let (_, _, first) = taken(scene.take().await);
        scene.put(1).await;
        scene.object.serve_key_of(SEED);
        scene.object.sign_with(OTHER_SEED);
        let why = not_checked(scene.take().await);
        assert!(why.contains("signature"), "{why}");
        assert!(why.contains(&format!("the key {}+", origin())), "{why}");
        assert_eq!(scene.kept(), Some(first), "the last head did not stay");
        assert_eq!(cloud(&scene.copy).head_refusal, None);
        scene.end().await;
    });
}

#[test]
fn heads_by_an_earlier_key_and_then_by_the_later() {
    runtime().block_on(async {
        let mut scene = Scene::holding(1).await;
        taken(scene.take().await);
        // The cloud's key is replaced; the earlier one still counts until
        // a head by the later one stands.
        scene.object.serve_keys_of(&[OTHER_SEED, SEED]);
        scene.put(1).await;
        assert_eq!(taken(scene.take().await).0, 2);
        scene.object.sign_with(OTHER_SEED);
        scene.put(1).await;
        let (size, before, third) = taken(scene.take().await);
        assert_eq!((size, before), (3, Some(2)));
        // A larger head by the earlier key comes after the later key's.
        scene.object.sign_with(SEED);
        scene.put(1).await;
        let why = not_checked(scene.take().await);
        assert!(why.contains("earlier key"), "{why}");
        assert_eq!(scene.kept(), Some(third), "the last head did not stay");
        assert_eq!(cloud(&scene.copy).head_refusal, None);
        // The head that stood before goes on counting.
        scene.object.head_at(Some(2));
        assert_eq!(kept(scene.take().await), (3, 2));
        scene.end().await;
    });
}

#[test]
fn a_head_of_another_store() {
    runtime().block_on(async {
        let scene = Scene::holding(1).await;
        scene.object.sign_as_store(Some("ledger_acct-2"));
        let why = not_checked(scene.take().await);
        assert!(
            why.contains(&format!("{DOMAIN}/Ledger/ledger_acct-2")),
            "{why}"
        );
        assert!(why.contains(&origin()), "{why}");
        assert_eq!(scene.kept(), None);
        scene.end().await;
    });
}

#[test]
fn a_head_whose_size_is_not_its_snapshots_event() {
    runtime().block_on(async {
        let scene = Scene::holding(3).await;
        scene.object.head_at(Some(2));
        scene.object.snapshot_at(Some(3));
        let why = not_checked(scene.take().await);
        assert_eq!(why, "its size is 2, and its snapshot's event is 3");
        assert_eq!(scene.kept(), None);
        scene.end().await;
    });
}

#[test]
fn no_snapshot() {
    runtime().block_on(async {
        let mut scene = Scene::holding(1).await;
        let (_, _, first) = taken(scene.take().await);
        scene.put(1).await;
        scene.object.keep_no_snapshot();
        assert!(
            matches!(scene.take().await, Ok(HeadTake::NoSnapshot)),
            "a head was answered"
        );
        assert_eq!(scene.kept(), Some(first), "the last head did not stay");
        scene.end().await;
    });
}

#[test]
fn no_key_at_the_address() {
    runtime().block_on(async {
        let scene = Scene::holding(1).await;
        scene.object.answer_key(Some(404));
        let error = scene.take().await.unwrap_err();
        assert!(matches!(error, HeadError::Call(_)), "{error:?}");
        let words = error.to_string();
        assert!(words.contains("the read of the tree-head key"), "{words}");
        assert!(words.contains("404"), "{words}");
        assert_eq!(scene.object.gets().len(), 1, "the snapshot was asked");
        assert_eq!(scene.kept(), None);
        assert_eq!(cloud(&scene.copy).head_refusal, None);
        scene.end().await;
    });
}

#[test]
fn an_event_of_the_hosts_own_that_waits() {
    runtime().block_on(async {
        let scene = Scene::new(3, 3, |object| object.hold_pushes_of(COPY)).await;
        scene
            .copy
            .commit(vec![note("note-own", "Bread.").into()])
            .await
            .unwrap();
        assert_eq!(cloud(&scene.copy).waiting, 1, "the copy's own event");
        assert_eq!(taken(scene.take().await).0, 3);
        assert_eq!(scene.object.log().len(), 3);
        scene.end().await;
    });
}

#[test]
fn a_copy_that_catches_up() {
    runtime().block_on(async {
        let scene = Scene::new(4, 0, |object| object.hold_pulls_of(COPY)).await;
        assert_eq!(upstream(&scene.copy), 0);
        let let_go = async {
            within(STEP, || scene.object.gets().len() >= 2, "the snapshot ask").await;
            scene.object.let_pulls_go(COPY);
        };
        let (take, ()) = tokio::join!(scene.take(), let_go);
        assert_eq!(taken(take).0, 4);
        assert_eq!(upstream(&scene.copy), 4);
        scene.end().await;
    });
}

#[test]
fn a_copy_that_stays_behind() {
    runtime().block_on(async {
        let scene = Scene::new(4, 2, |object| object.hold_past(COPY, 2)).await;
        let within = Duration::from_secs(1);
        let error = scene
            .copy
            .take_ledger_head(&words(), within)
            .await
            .unwrap_err();
        assert!(
            matches!(
                &error,
                HeadError::Behind { store, held: 2, needed: 4, within: bound }
                    if store == STORE && *bound == within
            ),
            "{error:?}"
        );
        let words = error.to_string();
        for part in [STORE, "held 2", "need 4", "took no head and refused none"] {
            assert!(words.contains(part), "{words} names no {part}");
        }
        assert_eq!(scene.kept(), None);
        assert_eq!(cloud(&scene.copy).head_refusal, None);
        scene.end().await;
    });
}

/// How long a take's group has in a test of its limit.
const GROUP: Duration = Duration::from_secs(1);

#[test]
fn a_snapshot_ask_that_is_never_answered() {
    runtime().block_on(async {
        let mut scene = Scene::holding(1).await;
        let (_, _, first) = taken(scene.take().await);
        scene.put(1).await;
        scene.object.hold_snapshot_ask();
        let error = take_within(&scene.copy, &words(), STEP, GROUP)
            .await
            .unwrap_err();
        assert!(
            matches!(
                &error,
                HeadError::AtLimit { store, limit } if store == STORE && *limit == GROUP
            ),
            "{error:?}"
        );
        let words = error.to_string();
        for part in [STORE, "after 1s", "took no head and refused none"] {
            assert!(words.contains(part), "{words} names no {part}");
        }
        assert_eq!(scene.kept(), Some(first), "the last head did not stay");
        assert_eq!(cloud(&scene.copy).head_refusal, None);
        scene.end().await;
    });
}

#[test]
fn a_store_shut_during_a_take() {
    runtime().block_on(async {
        let mut scene = Scene::holding(1).await;
        let (_, _, first) = taken(scene.take().await);
        scene.put(1).await;
        scene.object.hold_snapshot_ask();
        let asked = || {
            let gets = scene.object.gets();
            let asks = gets.iter().filter(|(path, _)| path.starts_with("/sync/"));
            asks.count() == 2
        };
        let shuts = async {
            within(STEP, asked, "the second snapshot ask").await;
            scene.copy.shut().await.unwrap();
        };
        let (take, ()) = tokio::join!(scene.take(), shuts);
        let error = take.unwrap_err();
        assert!(
            matches!(&error, HeadError::Shut { store } if store == STORE),
            "{error:?}"
        );
        assert!(error.to_string().contains("is shut"), "{error}");
        assert_eq!(scene.kept(), Some(first), "the last head did not stay");
        scene.end().await;
    });
}

#[test]
fn a_bound_longer_than_what_is_left_of_the_limit() {
    runtime().block_on(async {
        let scene = Scene::new(4, 2, |object| object.hold_past(COPY, 2)).await;
        let limit = GROUP * 2;
        let error = take_within(&scene.copy, &words(), STEP * 60, limit)
            .await
            .unwrap_err();
        assert!(
            matches!(
                &error,
                HeadError::Behind { store, held: 2, needed: 4, within }
                    if store == STORE && *within <= limit
            ),
            "{error:?}"
        );
        assert_eq!(scene.kept(), None);
        scene.end().await;
    });
}

#[test]
fn the_first_head() {
    runtime().block_on(async {
        let scene = Scene::holding(2).await;
        let (size, before, note) = taken(scene.take().await);
        assert_eq!((size, before), (2, None));
        assert_eq!(scene.kept(), Some(note), "the head is not kept as signed");
        scene.end().await;
    });
}

#[test]
fn a_head_that_extends_the_last() {
    runtime().block_on(async {
        let mut scene = Scene::holding(2).await;
        taken(scene.take().await);
        scene.put(2).await;
        let (size, before, note) = taken(scene.take().await);
        assert_eq!((size, before), (4, Some(2)));
        assert_eq!(scene.kept(), Some(note));
        scene.end().await;
    });
}

#[test]
fn the_same_head_again() {
    runtime().block_on(async {
        let scene = Scene::holding(4).await;
        let (_, _, note) = taken(scene.take().await);
        assert_eq!(kept(scene.take().await), (4, 4));
        assert_eq!(scene.kept(), Some(note));
        assert_eq!(cloud(&scene.copy).head_refusal, None);
        scene.end().await;
    });
}

#[test]
fn an_older_head() {
    runtime().block_on(async {
        let scene = Scene::holding(4).await;
        let (_, _, note) = taken(scene.take().await);
        scene.object.head_at(Some(2));
        assert_eq!(kept(scene.take().await), (4, 2));
        assert_eq!(scene.kept(), Some(note));
        assert_eq!(cloud(&scene.copy).head_refusal, None);
        scene.end().await;
    });
}

/// The scene whose copy took the head at size 2, and then holds the
/// object's events 3 and 4, with the object's heads signed over its log
/// with event 2 changed.
async fn changed_after_two() -> (Scene, HeadAt) {
    let mut scene = Scene::holding(2).await;
    taken(scene.take().await);
    let last = scene.head(2);
    scene.put(2).await;
    scene.object.change_event(Some(2));
    (scene, last)
}

/// The refusal of `take`.
fn refused(take: Result<HeadTake, HeadError>) -> HeadRefusal {
    match take {
        Err(HeadError::Refused(refusal)) => *refusal,
        other => panic!("the head was not refused: {other:?}"),
    }
}

#[test]
fn a_head_over_a_changed_ledger() {
    runtime().block_on(async {
        let (scene, last) = changed_after_two().await;
        let kept_before = scene.kept();
        let refusal = refused(scene.take().await);
        let head = scene.head(4);
        assert_eq!(refusal.store, STORE);
        assert_eq!(refusal.head, head);
        assert_eq!(refusal.last, Some(last));
        assert_eq!(refusal.unproduced, [head]);
        let words = refusal.to_string();
        for part in [
            STORE.to_string(),
            format!("size 4 with the root {}", head.root),
            format!("the new head's root {} at size 4", head.root),
            format!("size 2 with the root {}", last.root),
        ] {
            assert!(words.contains(&part), "{words} names no {part}");
        }
        assert_eq!(scene.kept(), kept_before, "the last head did not stay");
        scene.end().await;
    });
}

#[test]
fn a_first_head_that_the_copy_does_not_produce() {
    runtime().block_on(async {
        let scene = Scene::holding(2).await;
        scene.object.change_event(Some(1));
        let refusal = refused(scene.take().await);
        let head = scene.head(2);
        assert_eq!(refusal.head, head);
        assert_eq!(refusal.last, None);
        assert_eq!(refusal.unproduced, [head]);
        assert!(
            refusal.to_string().contains("it has taken no head"),
            "{refusal}"
        );
        assert_eq!(scene.kept(), None, "a head was taken");
        scene.end().await;
    });
}

#[test]
fn a_head_kept_through_a_new_opening() {
    runtime().block_on(async {
        let scene = Scene::holding(4).await;
        let (_, _, note) = taken(scene.take().await);
        let folder = scene.root.path().to_path_buf();
        let object = &scene.object;
        scene.copy.shut().await.unwrap();
        let again = copy(&folder, object, &scene.tasks).await;
        object.head_at(Some(2));
        let take = again.take_ledger_head(&words(), STEP).await;
        assert_eq!(kept(take), (4, 2));
        assert_eq!(
            std::fs::read_to_string(again.folder().join(LEDGER_HEAD)).ok(),
            Some(note)
        );
        assert_eq!(cloud(&again).head_refusal, None);
        again.shut().await.unwrap();
        scene.writer.store.shut().await.unwrap();
    });
}

#[test]
fn a_kept_head_that_does_not_read() {
    runtime().block_on(async {
        let scene = Scene::holding(2).await;
        let file = scene.copy.folder().join(LEDGER_HEAD);
        let no_checkpoint = signed("a note that is no checkpoint\n", SEED, &origin());
        std::fs::write(&file, &no_checkpoint).unwrap();
        let error = scene.take().await.unwrap_err();
        assert!(
            matches!(&error, HeadError::Kept { file: named, .. } if *named == file),
            "{error:?}"
        );
        assert!(
            error.to_string().contains(&file.display().to_string()),
            "{error}"
        );
        assert_eq!(scene.kept(), Some(no_checkpoint), "a head was taken");
        assert_eq!(cloud(&scene.copy).head_refusal, None);
        // A head of another origin reads as no head of the copy's either.
        let other = head_note(
            &format!("{DOMAIN}/Ledger/ledger_acct-2"),
            2,
            TreeHash([3; 32]),
            SEED,
        );
        std::fs::write(&file, &other).unwrap();
        assert!(matches!(scene.take().await, Err(HeadError::Kept { .. })));
        scene.end().await;
    });
}

#[test]
fn a_refused_head_in_the_health() {
    runtime().block_on(async {
        let (scene, last) = changed_after_two().await;
        let refusal = refused(scene.take().await);
        let held = cloud(&scene.copy)
            .head_refusal
            .expect("the health names no refused head");
        assert_eq!(held, refusal);
        assert_eq!(held.head, scene.head(4));
        assert_eq!(held.last, Some(last));
        assert_eq!(held.unproduced, [scene.head(4)]);
        assert!(
            held.at >= scene.opened,
            "{} before {}",
            held.at,
            scene.opened
        );
        scene.end().await;
    });
}

#[test]
fn a_head_taken_after_a_refusal() {
    runtime().block_on(async {
        let (mut scene, _) = changed_after_two().await;
        refused(scene.take().await);
        scene.object.change_event(None);
        scene.put(1).await;
        let (size, before, _) = taken(scene.take().await);
        assert_eq!((size, before), (5, Some(2)));
        assert_eq!(cloud(&scene.copy).head_refusal, None);
        scene.end().await;
    });
}

#[test]
fn a_take_that_fails_after_a_refusal() {
    runtime().block_on(async {
        let (scene, _) = changed_after_two().await;
        let refusal = refused(scene.take().await);
        scene.object.answer_key(Some(404));
        assert!(matches!(scene.take().await, Err(HeadError::Call(_))));
        assert_eq!(cloud(&scene.copy).head_refusal, Some(refusal));
        scene.end().await;
    });
}

#[test]
fn the_head_that_a_copy_took() {
    runtime().block_on(async {
        let scene = Scene::holding(4).await;
        let (_, _, note) = taken(scene.take().await);
        let last = scene
            .copy
            .ledger_head(&words())
            .unwrap()
            .expect("the copy took a head");
        assert_eq!(last.at(), scene.head(4));
        assert_eq!(last.note(), note, "the head is not the note as signed");
        scene.end().await;
    });
}

#[test]
fn a_copy_that_has_taken_no_head() {
    runtime().block_on(async {
        let scene = Scene::holding(3).await;
        assert_eq!(scene.copy.ledger_head(&words()).unwrap(), None);
        scene.end().await;
    });
}

#[test]
fn a_kept_head_that_does_not_read_for_the_read() {
    runtime().block_on(async {
        let scene = Scene::holding(2).await;
        let file = scene.copy.folder().join(LEDGER_HEAD);
        std::fs::write(
            &file,
            signed("a note that is no checkpoint\n", SEED, &origin()),
        )
        .unwrap();
        let error = scene.copy.ledger_head(&words()).unwrap_err();
        assert!(
            matches!(&error, HeadError::Kept { file: named, .. } if *named == file),
            "{error:?}"
        );
        assert!(
            error.to_string().contains(&file.display().to_string()),
            "{error}"
        );
        scene.end().await;
    });
}

#[test]
fn a_store_that_is_not_a_ledger_copy() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let object = Cloud::serve().await;
        let tasks = TaskTracker::new();
        let notes = client(root.path(), &object, WRITER, &tasks).await;
        let error = notes.ledger_head(&words()).unwrap_err();
        assert!(
            matches!(&error, HeadError::NotALedgerCopy { store } if store == notes.id()),
            "{error:?}"
        );
        assert!(error.to_string().contains(notes.id()), "{error}");
        notes.shut().await.unwrap();
    });
}

/// The events under the copy's last head, which `under_ledger_head` gives.
fn under(copy: &OpenStore) -> UnderHead {
    copy.under_ledger_head(&words())
        .unwrap()
        .expect("the copy took a head")
}

#[test]
fn the_events_under_the_head() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let object = Cloud::serve().await;
        let written: Vec<_> = (1..=250)
            .map(|at| json!({"id": format!("note-{at}"), "text": format!("Milk {at}.")}))
            .collect();
        for args in &written {
            object.write("v1.NoteWritten", args.clone());
        }
        let tasks = TaskTracker::new();
        let copy = copy(root.path(), &object, &tasks).await;
        holds(&copy, 250).await;
        assert_eq!(taken(copy.take_ledger_head(&words(), STEP).await).0, 250);
        let under = under(&copy);
        assert_eq!(under.head.at().size, 250);
        assert_eq!(under.head.root(), object.root_at(250));
        let read: Vec<Event> = under.events;
        let expected: Vec<Event> = written
            .into_iter()
            .enumerate()
            .map(|(at, args)| Event {
                number: at as u64 + 1,
                parent: at as u64,
                name: "v1.NoteWritten".into(),
                args,
                client: CLIENT.into(),
                session: SESSION.into(),
            })
            .collect();
        assert_eq!(read, expected);
        copy.shut().await.unwrap();
    });
}

#[test]
fn an_event_of_the_hosts_own_under_no_head() {
    runtime().block_on(async {
        let scene = Scene::new(3, 3, |object| object.hold_pushes_of(COPY)).await;
        scene
            .copy
            .commit(vec![note("note-own", "Bread.").into()])
            .await
            .unwrap();
        assert_eq!(cloud(&scene.copy).waiting, 1, "the copy's own event");
        assert_eq!(taken(scene.take().await).0, 3);
        let under = under(&scene.copy);
        assert_eq!(under.head.size(), 3);
        let ids: Vec<&str> = under
            .events
            .iter()
            .map(|event| event.args["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["note-1", "note-2", "note-3"]);
        scene.end().await;
    });
}

#[test]
fn a_kept_head_that_the_copys_events_do_not_give() {
    runtime().block_on(async {
        let scene = Scene::holding(2).await;
        let signed = TreeHash([3; 32]);
        std::fs::write(
            scene.copy.folder().join(LEDGER_HEAD),
            head_note(&origin(), 2, signed, SEED),
        )
        .unwrap();
        let error = scene.copy.under_ledger_head(&words()).unwrap_err();
        let given = scene.object.root_at(2);
        assert!(
            matches!(
                &error,
                HeadError::Unproduced { store, head, root }
                    if store == STORE && *head == HeadAt { size: 2, root: signed } && *root == Some(given)
            ),
            "{error:?}"
        );
        let words = error.to_string();
        for part in [
            STORE.to_string(),
            format!("at size 2 with the root {signed}"),
            format!("they give the root {given} at size 2"),
        ] {
            assert!(words.contains(&part), "{words} names no {part}");
        }
        scene.end().await;
    });
}
