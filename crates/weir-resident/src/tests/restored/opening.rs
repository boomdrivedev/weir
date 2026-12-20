//! The opening's judge of a store against the ledger's head that its tool
//! gives: no head, a history restored at its head, a copy past it, and a
//! history that the head does not cover (restored-histories, "A tool gives
//! the ledger's head for its store at the opening", "A store that holds
//! the ledger's head opens only where its events give it").

use tokio_util::task::TaskTracker;
use weir_tree::TreeHash;

use super::{counts, local, within, write, Backup, Synced, STEP};
use crate::ledger_head::HeadAt;
use crate::store::OpenError;
use crate::tests::{note, runtime};

#[test]
fn no_ledger_head() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = local(root.path(), &tasks, None).await.unwrap();
        write(&store, 1..=2).await;
        store.shut().await.unwrap();
        let store = local(root.path(), &tasks, None).await.unwrap();
        assert_eq!(counts(&store), (2, 0));
        assert_eq!(store.loss(), None);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_history_restored_at_its_ledger_head() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = local(root.path(), &tasks, None).await.unwrap();
        write(&store, 1..=3).await;
        let head = store.head().unwrap();
        let folder = store.folder().to_path_buf();
        store.shut().await.unwrap();
        let backup = Backup::of(&folder);
        let store = local(root.path(), &tasks, None).await.unwrap();
        write(&store, 4..=5).await;
        store.shut().await.unwrap();
        backup.restore(&folder);
        let store = local(root.path(), &tasks, Some(head)).await.unwrap();
        assert_eq!(counts(&store), (3, 0));
        assert_eq!(store.loss(), None);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_copy_past_the_ledgers_head() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        synced.put(5).await;
        let copy = synced.copy(None).await.unwrap();
        synced.holds(&copy, 5).await;
        copy.shut().await.unwrap();
        let copy = synced.copy(Some(synced.head(3))).await.unwrap();
        assert_eq!(copy.loss(), None);
        synced.put(1).await;
        synced.holds(&copy, 6).await;
        copy.commit(vec![note("note-own", "Bread.").into()])
            .await
            .unwrap();
        within(
            STEP,
            || synced.object.log().len() == 7,
            "the copy's note at the object",
        )
        .await;
        synced.holds(&copy, 7).await;
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

#[test]
fn a_history_that_the_ledgers_head_does_not_cover() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = local(root.path(), &tasks, None).await.unwrap();
        write(&store, 1..=2).await;
        let given = store.head().unwrap();
        write(&store, 3..=3).await;
        store.shut().await.unwrap();
        let ledger = HeadAt {
            size: 2,
            root: TreeHash([7; 32]),
        };
        let error = local(root.path(), &tasks, Some(ledger)).await.unwrap_err();
        assert!(
            matches!(
                &error,
                OpenError::Unextended { store, ledger: named, root }
                    if store == "notes_local" && *named == ledger && *root == given.root
            ),
            "{error:?}"
        );
        let words = error.to_string();
        for part in [
            "notes_local".to_string(),
            format!("size 2 with the root {}", ledger.root),
            format!("the root {} at size 2", given.root),
        ] {
            assert!(words.contains(&part), "{words} names no {part}");
        }
        let store = local(root.path(), &tasks, None).await.unwrap();
        assert_eq!(counts(&store), (3, 0));
        store.shut().await.unwrap();
    });
}
