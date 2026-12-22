//! A synced store's health while its proof waits, once it holds, and once
//! it refused the restore: the proof with both heads, or the refusal with
//! its root and its time, a copy that is not caught up while either
//! stands, and the words of a copy that is behind (store-sync-health, "A
//! store's health names the proof that its restored history waits on", "A
//! store's health names the restore that its proof refused").

use serde_json::json;
use time::OffsetDateTime;

use super::proof::{proofs_pull, restored};
use super::{within, Synced, COPY, STEP};
use crate::health::Proof;
use crate::restored::Unproved;
use crate::tests::health::cloud;
use crate::tests::runtime;

#[test]
fn a_proof_that_waits_in_the_health() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        restored(&mut synced, 3, 2, false).await;
        synced.object.hold_pulls_of(COPY);
        let (restored_head, ledger) = (synced.head(3), synced.head(5));
        let copy = synced.copy(Some(ledger)).await.unwrap();
        let sync = cloud(&copy);
        assert_eq!(
            sync.proof,
            Some(Proof::Waits {
                restored: restored_head,
                ledger
            })
        );
        assert!(!sync.caught_up, "a copy whose proof waits is caught up");
        let words = sync.behind(copy.id()).expect("no words of a copy behind");
        for part in [
            format!("the ledger's head at size 5 with the root {}", ledger.root),
            format!("its head at size 3 with the root {}", restored_head.root),
        ] {
            assert!(words.contains(&part), "{words} names no {part}");
        }
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

#[test]
fn a_proof_that_holds_leaves_the_health() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        restored(&mut synced, 3, 2, false).await;
        synced.object.hold_pulls_of(COPY);
        let copy = synced.copy(Some(synced.head(5))).await.unwrap();
        within(
            STEP,
            || synced.object.asks_of(COPY).contains(&proofs_pull(3)),
            "the proof's pull",
        )
        .await;
        assert!(cloud(&copy).proof.is_some(), "no proof waits");
        synced.object.let_pulls_go(COPY);
        copy.caught_up(STEP)
            .await
            .expect("the copy did not catch up");
        let sync = cloud(&copy);
        assert_eq!(sync.proof, None);
        assert!(sync.caught_up);
        assert_eq!(sync.heads.copy, 5);
        copy.shut().await.unwrap();
        synced.end().await;
    });
}

#[test]
fn a_refused_restore_in_the_health() {
    runtime().block_on(async {
        let mut synced = Synced::new().await;
        restored(&mut synced, 3, 2, false).await;
        let (restored_head, given) = (synced.head(3), synced.head(5));
        synced
            .object
            .take_in_place(2, json!({"id": "note-other", "text": "Tea."}));
        let ledger = synced.head(5);
        let opened = OffsetDateTime::now_utc();
        let copy = synced.copy(Some(ledger)).await.unwrap();
        within(
            STEP,
            || matches!(cloud(&copy).proof, Some(Proof::Refused(_))),
            "the refusal in the health",
        )
        .await;
        let sync = cloud(&copy);
        let Some(Proof::Refused(refusal)) = &sync.proof else {
            unreachable!("the health names the refusal");
        };
        assert_eq!(refusal.restored, restored_head);
        assert_eq!(refusal.ledger, ledger);
        assert_eq!(refusal.why, Unproved::Root(given.root));
        assert!(refusal.at >= opened, "{} is before {opened}", refusal.at);
        assert!(!sync.caught_up, "a refused copy is caught up");
        let words = sync.behind(copy.id()).expect("no words of a copy behind");
        assert!(words.contains(&refusal.to_string()), "{words}");
        copy.shut().await.unwrap();
        synced.end().await;
    });
}
