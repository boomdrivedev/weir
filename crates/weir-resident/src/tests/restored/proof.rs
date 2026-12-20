//! The hold on a synced store's sync and the proof that ends it: a
//! restored copy behind the ledger's head opens at once and takes commits,
//! its sync holding every connection, pull and push of its leader, while
//! the proof pulls the object's events after the restored head past the
//! hold, with no live pull; a copy that holds none of its object's events
//! proves nothing (restored-histories, "A synced store behind the ledger's
//! head holds its sync until its proof", "A synced store's proof pulls its
//! object's events and takes none").

use std::time::Duration;

use super::{upstream, within, Backup, Synced, COPY, STEP};
use crate::tests::object::Asked;
use crate::tests::{note, runtime};

/// How long a test waits to see that the object takes no push.
const QUIET: Duration = Duration::from_millis(500);

/// Puts the object's first `taken` events on a copy of the writer's store,
/// backs the copy up, puts `after` more on the object, which the copy
/// takes too where `takes_after`, and restores the copy from its backup.
async fn restored(synced: &mut Synced, taken: usize, after: usize, takes_after: bool) {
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
fn proofs_pull(from: i64) -> Asked {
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
