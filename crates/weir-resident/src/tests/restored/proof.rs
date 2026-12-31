//! The hold on a synced store's sync and the proof that ends it: a
//! restored copy behind the ledger's head opens at once and takes commits,
//! its sync holding every connection, pull and push of its leader, while
//! the proof pulls the object's events after the restored head past the
//! hold, with no live pull; a copy that holds none of its object's events
//! proves nothing; a proof that holds lets the sync go on, and one that
//! fails refuses the restore and each later commit (restored-histories, "A
//! synced store behind the ledger's head holds its sync until its proof",
//! "A synced store's proof pulls its object's events and takes none", "A
//! synced store whose proof fails is refused"); and a proof that does not
//! reach the object tries again on LiveStore's backoff until it does or
//! the store shuts ("A proof that does not reach the object is tried
//! again"). Each test waits out that backoff on the real clock: a paused one
//! runs ahead of a real connection to the object, and ends a wait for it
//! before it has opened.

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use weir_tree::TreeHash;

use super::{upstream, within, Backup, Synced, COPY, STEP};
use crate::kit::cloud::Asked;
use crate::ledger_head::HeadAt;
use crate::restored::{RestoreRefusal, Unproved};
use crate::store::{CommitError, OpenStore};
use crate::tests::health::cloud;
use crate::tests::{note, runtime};

/// How long a test waits to see that the object takes no push.
const QUIET: Duration = Duration::from_millis(500);

/// Puts the object's first `taken` events on a copy of the writer's store,
/// backs the copy up, puts `after` more on the object, which the copy
/// takes too where `takes_after`, and restores the copy from its backup.
pub(super) async fn restored(synced: &mut Synced, taken: usize, after: usize, takes_after: bool) {
    synced.put(taken).await;
    let copy = synced.copy(None).await.unwrap();
    synced.holds(&copy, taken as i64).await;
    let folder = copy.folder().to_path_buf();
    copy.shut().await.unwrap();
    let backup = Backup::of(&folder);
    synced.put(after).await;
    if takes_after {
        let copy = synced.copy(None).await.unwrap();
        synced.holds(&copy, (taken + after) as i64).await;
        copy.shut().await.unwrap();
    }
    backup.restore(&folder);
}

/// The proof's pull of the copy from the event `from`, with no live pull.
pub(super) fn proofs_pull(from: i64) -> Asked {
    Asked::Pull {
        from: Some(from),
        live: false,
    }
}

#[test]
fn a_restored_copy_that_waits_for_its_proof() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        restored(&mut synced, 3, 2, false).await;
        synced.object.hold_pulls_of(COPY);
        let copy = synced.copy(Some(synced.head(5))).await.unwrap();
        copy.commit(vec![note("note-own", "Bread.").into()])
            .await
            .unwrap();
        within(
            STEP,
            || synced.object.asks_of(COPY).contains(&proofs_pull(3)),
            "the proof's pull",
        )
        .await;
        tokio::time::sleep(QUIET).await;
        assert_eq!(upstream(&copy), 3);
        assert_eq!(synced.object.pushes_of(COPY), Vec::<Vec<i64>>::new());
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

#[test]
fn a_copy_that_holds_none_of_its_objects_events() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        synced.put(5).await;
        let copy = synced.copy(Some(synced.head(5))).await.unwrap();
        synced.holds(&copy, 5).await;
        let proofs = synced
            .object
            .asks_of(COPY)
            .into_iter()
            .filter(|asked| matches!(asked, Asked::Pull { live: false, .. }))
            .count();
        assert_eq!(proofs, 0, "weir pulled for a proof");
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

/// The refusal of `copy`'s restore that its proof made, once it made one.
async fn refusal_of(copy: &OpenStore) -> RestoreRefusal {
    let memory = copy.proof_side().expect("a synced copy").memory;
    within(
        STEP,
        || memory.restore_refusal().is_some(),
        "the proof's refusal",
    )
    .await;
    memory.restore_refusal().unwrap()
}

/// Runs `test` with a copy that holds three events and whose restore its
/// proof refused, and then shuts it.
pub(crate) async fn with_refused_copy(test: impl AsyncFnOnce(Arc<OpenStore>)) {
    let mut synced = Synced::new().await;
    restored(&mut synced, 3, 2, false).await;
    synced
        .object
        .take_in_place(2, json!({"id": "note-other", "text": "Tea."}));
    let copy = Arc::new(synced.copy(Some(synced.head(5))).await.unwrap());
    refusal_of(&copy).await;
    test(copy.clone()).await;
    copy.shut().await.unwrap();
    synced.end().await;
}

/// The refusal that `commit`, a later commit of a refused copy, names.
fn refused_commit(commit: Result<(), CommitError>) -> RestoreRefusal {
    match commit {
        Err(CommitError::Restore { refusal, .. }) => *refusal,
        other => panic!("the commit was not refused: {other:?}"),
    }
}

#[test]
fn a_synced_copy_restored() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        restored(&mut synced, 3, 2, true).await;
        synced.object.hold_pulls_of(COPY);
        let copy = synced.copy(Some(synced.head(5))).await.unwrap();
        copy.commit(vec![note("note-own", "Bread.").into()])
            .await
            .unwrap();
        within(
            STEP,
            || synced.object.asks_of(COPY).contains(&proofs_pull(3)),
            "the proof's pull",
        )
        .await;
        synced.object.let_pulls_go(COPY);
        within(
            STEP,
            || synced.object.log().len() == 6,
            "the copy's note at the object",
        )
        .await;
        let (number, parent, id) = synced.object.log()[5].clone();
        assert_eq!((number, parent, id.as_str()), (6, 5, "note-own"));
        synced.holds(&copy, 6).await;
        let asks = synced.object.asks_of(COPY);
        let proofs = asks
            .iter()
            .position(|asked| *asked == proofs_pull(3))
            .unwrap();
        let first_push = asks
            .iter()
            .position(|asked| matches!(asked, Asked::Push { .. }))
            .unwrap();
        assert!(
            proofs < first_push,
            "a push came before the proof's pull: {asks:?}"
        );
        assert_eq!(copy.proof_side().unwrap().memory.restore_refusal(), None);
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

#[test]
fn a_restored_copy_that_the_objects_events_do_not_extend() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        restored(&mut synced, 3, 2, false).await;
        let (restored_head, given) = (synced.head(3), synced.head(5));
        synced
            .object
            .take_in_place(2, json!({"id": "note-other", "text": "Tea."}));
        let ledger = synced.head(5);
        assert_ne!(ledger, given);
        let copy = synced.copy(Some(ledger)).await.unwrap();
        let refusal = refusal_of(&copy).await;
        assert_eq!(refusal.store, copy.id());
        assert_eq!(refusal.restored, restored_head);
        assert_eq!(refusal.ledger, ledger);
        assert_eq!(refusal.why, Unproved::Root(given.root));
        let words = refusal.to_string();
        for part in [
            format!("size 3 with the root {}", restored_head.root),
            format!("the root {} at size 5", given.root),
            format!("size 5 has the root {}", ledger.root),
        ] {
            assert!(words.contains(&part), "{words} names no {part}");
        }
        let commit = copy.commit(vec![note("note-own", "Bread.").into()]).await;
        let named = refused_commit(commit);
        assert_eq!(named, refusal);
        tokio::time::sleep(QUIET).await;
        assert_eq!(synced.object.pushes_of(COPY), Vec::<Vec<i64>>::new());
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

#[test]
fn an_object_short_of_the_ledgers_head() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        restored(&mut synced, 3, 2, false).await;
        let ledger = HeadAt {
            size: 7,
            root: TreeHash([5; 32]),
        };
        let copy = synced.copy(Some(ledger)).await.unwrap();
        let refusal = refusal_of(&copy).await;
        assert_eq!(refusal.ledger, ledger);
        assert_eq!(refusal.why, Unproved::Short { head: 5 });
        let words = refusal.to_string();
        for part in ["up to event 5", "the ledger's head at size 7"] {
            assert!(words.contains(part), "{words} names no {part}");
        }
        let commit = copy.commit(vec![note("note-own", "Bread.").into()]).await;
        refused_commit(commit);
        tokio::time::sleep(QUIET).await;
        assert_eq!(synced.object.pushes_of(COPY), Vec::<Vec<i64>>::new());
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

#[test]
fn a_proof_tried_again() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        restored(&mut synced, 3, 2, false).await;
        synced.object.refuse_upgrades_of(COPY, 2, 503);
        let before = synced.object.upgrades_of(COPY);
        let copy = synced.copy(Some(synced.head(5))).await.unwrap();
        synced.holds(&copy, 5).await;
        assert!(
            synced.object.upgrades_of(COPY) - before >= 3,
            "the proof did not try a third time"
        );
        assert!(
            synced.object.asks_of(COPY).contains(&proofs_pull(3)),
            "no pull of the proof"
        );
        let failure = cloud(&copy).last_error.expect("no failure of the proof");
        assert!(failure.words.contains("proof"), "{failure:?}");
        assert_eq!(copy.proof_side().unwrap().memory.restore_refusal(), None);
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

#[test]
fn a_store_shut_while_its_proof_waits() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        restored(&mut synced, 3, 2, false).await;
        synced.object.refuse_upgrades_of(COPY, usize::MAX, 503);
        let before = synced.object.upgrades_of(COPY);
        let copy = synced.copy(Some(synced.head(5))).await.unwrap();
        within(
            STEP,
            || synced.object.upgrades_of(COPY) - before >= 2,
            "the proof's second try",
        )
        .await;
        tokio::time::timeout(STEP, copy.shut())
            .await
            .expect("the shut did not return")
            .unwrap();
        assert_eq!(synced.object.pushes_of(COPY), Vec::<Vec<i64>>::new());
        assert!(copy.leader().is_none(), "the shut store kept its leader");
        synced.end().await;
    });
}
