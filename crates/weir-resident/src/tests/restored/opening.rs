//! The opening's judge of a store against the ledger's head that its tool
//! gives: no head, a history restored at its head, a copy past it, and a
//! history that the head does not cover (restored-histories, "A tool gives
//! the ledger's head for its store at the opening", "A store that holds
//! the ledger's head opens only where its events give it").

use tokio_util::task::TaskTracker;

use super::{counts, local, write};
use crate::tests::runtime;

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
