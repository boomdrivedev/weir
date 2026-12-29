//! Each store's signed heads as the ledger holds them under the copy's
//! head, the first head that holds an act, and whether an act's key counts
//! for good (ledger-store-heads,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//! The store of each act is `notes`, and no checkpoint is signed by any
//! key, since the read of an account's ledger verifies none.

use std::convert::Infallible;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};
use weir_resident::kit::cloud::{head_note, OTHER_SEED, SEED};
use weir_resident::ledger_head::{HeadError, HeadTake};
use weir_sign::soft::SoftKey;
use weir_tree::TreeHash;

use super::log::{host, person, plain, Log};
use super::{at, held_by, member, runtime, stood, taken_over, words, Scene, STEP};
use crate::{Act, Counted, HeadWriter, Ledger, Principal, StoreHead};

/// The drive of the tests' store, D.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// The store of the tests' acts.
const STORE: &str = "notes";

/// A root as a checkpoint writes it, the base64 of 32 bytes all `n`.
fn root(n: u8) -> String {
    STANDARD.encode([n; 32])
}

/// A checkpoint that no key signed, of `size`.
fn checkpoint(size: u64) -> String {
    format!(
        "example.dev/Notes/{STORE}_{DRIVE}\n{size}\n{}\n\nno key signed it\n",
        root(1)
    )
}

/// A `v1.HeadWritten` of `notes` of the drive `drive` by `host` at `size`.
fn written(drive: &str, host: &str, size: u64) -> Value {
    json!({
        "store": STORE,
        "drive": drive,
        "writtenBy": {"is": "host", "host": host},
        "size": size,
        "root": root(1),
        "checkpoint": checkpoint(size),
        "at": at("12:00"),
    })
}

/// A `v1.HeadWritten` of `notes` of D by the cloud at `size`.
fn clouds(size: u64) -> Value {
    json!({
        "store": STORE,
        "drive": DRIVE,
        "writtenBy": {"is": "cloud"},
        "size": size,
        "root": root(2),
        "checkpoint": checkpoint(size),
        "at": at("13:00"),
    })
}

/// The act numbered `number` of `notes` of D.
fn act(number: u64) -> Act {
    Act {
        store: STORE.to_string(),
        drive: DRIVE.to_string(),
        host: host(1),
        number,
    }
}

/// The ledger of "A store's two heads": a `v1.HeadWritten` of `notes` of D
/// at size 4 at entry 3 and one of it by the cloud at size 9 at
/// entry 5, with events of no key and no head between them.
fn two_heads() -> Log {
    let mut log = Log::new();
    log.nothing();
    log.nothing();
    assert_eq!(log.push("v1.HeadWritten", written(DRIVE, &host(1), 4)), 3);
    log.nothing();
    assert_eq!(log.push("v1.HeadWritten", clouds(9)), 5);
    log
}

#[test]
fn a_stores_two_heads() {
    runtime().block_on(async {
        let scene = two_heads().taken().await;
        let ledger = scene.ledger();
        assert_eq!(
            ledger.heads(),
            [
                StoreHead {
                    entry: 3,
                    store: STORE.to_string(),
                    drive: DRIVE.to_string(),
                    writer: HeadWriter::Host(host(1)),
                    size: 4,
                    root: root(1),
                    checkpoint: checkpoint(4),
                },
                StoreHead {
                    entry: 5,
                    store: STORE.to_string(),
                    drive: DRIVE.to_string(),
                    writer: HeadWriter::Cloud,
                    size: 9,
                    root: root(2),
                    checkpoint: checkpoint(9),
                },
            ]
        );
        scene.end().await;
    });
}

/// A `v1.HeadWritten` of `notes` of D by the cloud at `size`, whose checkpoint
/// `seed` signed.
fn clouds_by(size: u64, seed: [u8; 32]) -> (&'static str, Value) {
    let mut head = clouds(size);
    let origin = format!("example.dev/Notes/{STORE}_{DRIVE}");
    head["checkpoint"] = json!(head_note(&origin, size, TreeHash([2; 32]), seed));
    ("v1.HeadWritten", head)
}

/// The ledger's own order says where the earlier key stops: its head over
/// the entries before the later key's first head is taken, and its
/// head over that entry is not.
#[test]
fn a_ledger_head_by_an_earlier_key_after_a_head_by_the_later() {
    runtime().block_on(async {
        let scene = Scene::new().await;
        scene.cloud.serve_keys_of(&[OTHER_SEED, SEED]);
        scene.write(vec![
            clouds_by(1, SEED),
            clouds_by(2, SEED),
            clouds_by(3, OTHER_SEED),
        ]);
        scene.holds(3).await;
        scene.cloud.head_at(Some(2));
        assert_eq!(scene.take().await, 2);
        scene.cloud.head_at(None);
        let words = words();
        let take = || scene.copy.take_ledger_head(words.head(), STEP);
        match take().await {
            Err(HeadError::NotChecked { why, .. }) => {
                assert!(why.contains("earlier key"), "{why}");
            }
            other => panic!("the head was checked: {other:?}"),
        }
        scene.cloud.sign_with(OTHER_SEED);
        assert!(
            matches!(take().await, Ok(HeadTake::Taken { head, .. }) if head.size() == 3),
            "the later key's head was not taken"
        );
        scene.end().await;
    });
}

#[test]
fn a_head_that_holds_an_act() {
    runtime().block_on(async {
        let scene = two_heads().taken().await;
        let ledger = scene.ledger();
        let holding = held_by(&ledger, &act(7));
        let head = holding.value.expect("a head holds the act");
        assert_eq!((head.entry, head.size), (5, 9));
        assert_eq!((head.root, head.checkpoint), (root(2), checkpoint(9)));
        assert_eq!(holding.stale, None);
        scene.end().await;
    });
}

/// The entries of the heads that `ledger` asks of for `act`, where the store
/// answers that the head at `own` alone is of its own tree, and the entry of
/// the head that holds the act.
fn asked_of(ledger: &Ledger, act: &Act, own: u64) -> (Vec<u64>, Option<u64>) {
    let mut asked = Vec::new();
    let Ok(holding) = ledger.holding(act, |head| {
        asked.push(head.entry);
        Ok::<_, Infallible>(head.entry == own)
    });
    (asked, holding.value.map(|head| head.entry))
}

#[test]
fn a_head_of_another_tree_than_the_stores() {
    runtime().block_on(async {
        let scene = two_heads().taken().await;
        let ledger = scene.ledger();
        // Both heads reach the act 2, and the first alone is asked where it
        // is the store's own.
        assert_eq!(asked_of(&ledger, &act(2), 3), (vec![3], Some(3)));
        assert_eq!(asked_of(&ledger, &act(2), 5), (vec![3, 5], Some(5)));
        assert_eq!(asked_of(&ledger, &act(2), 9), (vec![3, 5], None));
        // The head at entry 3 does not reach the act 7, and is not asked.
        assert_eq!(asked_of(&ledger, &act(7), 5), (vec![5], Some(5)));
        scene.end().await;
    });
}

#[test]
fn a_store_that_cannot_tell_its_tree() {
    runtime().block_on(async {
        let (log, k) = revoked_at(6);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let shut = |_: &StoreHead| Err("the store is shut");
        assert_eq!(ledger.holding(&act(7), shut), Err("the store is shut"));
        let counted = ledger.counts(&k.public_key(), &m1(), &act(7), shut);
        assert_eq!(counted, Err("the store is shut"));
        scene.end().await;
    });
}

#[test]
fn a_key_revoked_after_a_head_of_another_tree() {
    runtime().block_on(async {
        let (log, k) = revoked_at(6);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        for (own, expected) in [
            (true, Counted::ForGood { entry: 5 }),
            (false, Counted::Revoked { entry: 6 }),
        ] {
            let Ok(counted) = ledger.counts(&k.public_key(), &m1(), &act(7), |_| {
                Ok::<_, Infallible>(own)
            });
            assert_eq!(counted.value, expected);
        }
        scene.end().await;
    });
}

#[test]
fn an_act_that_no_head_holds_yet() {
    runtime().block_on(async {
        let scene = two_heads().taken().await;
        let ledger = scene.ledger();
        let holding = held_by(&ledger, &act(12));
        assert_eq!(holding.value, None);
        assert_eq!(holding.head, ledger.head());
        assert_eq!(holding.head.size, 5);
        scene.end().await;
    });
}

#[test]
fn an_act_with_no_place_in_its_log() {
    runtime().block_on(async {
        let (log, k) = revoked_at(6);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        assert_eq!(held_by(&ledger, &act(0)).value, None);
        let counted = stood(&ledger, &k.public_key(), &m1(), &act(0));
        assert_eq!(counted.value, Counted::Revoked { entry: 6 });
        scene.end().await;
    });
}

#[test]
fn a_hosts_own_store() {
    runtime().block_on(async {
        let mut log = Log::new();
        log.nothing();
        log.push("v1.HeadWritten", written("local", &host(1), 4));
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let on_another_host = Act {
            store: STORE.to_string(),
            drive: "local".to_string(),
            host: host(2),
            number: 2,
        };
        assert_eq!(held_by(&ledger, &on_another_host).value, None);
        let on_its_host = Act {
            host: host(1),
            ..on_another_host
        };
        let by_the_cloud = StoreHead {
            writer: HeadWriter::Cloud,
            ..ledger.heads()[0].clone()
        };
        assert!(ledger.heads()[0].reaches(&on_its_host));
        assert!(!by_the_cloud.reaches(&on_its_host));
        assert_eq!(
            held_by(&ledger, &on_its_host).value.map(|head| head.entry),
            Some(2)
        );
        scene.end().await;
    });
}

/// The member `m1` as a principal.
fn m1() -> Principal {
    Principal::Member(member(1))
}

/// The ledger of a member's first key K at entry 1 and a later key B at
/// entry 2, with K revoked by B's signature at the entry `revoked`, and
/// the head of `notes` of D by the cloud at size 9 at entry 5, events
/// of no key filling the other entries; and K.
fn revoked_at(revoked: u64) -> (Log, SoftKey) {
    let (k, b) = (person(1), person(2));
    let mut log = Log::new();
    log.first_key(&member(1), &k);
    log.member_key(&member(1), &b, &k);
    for entry in 3..=revoked.max(5) {
        if entry == revoked {
            log.revoke_member_key(&member(1), &k, &b);
        } else if entry == 5 {
            log.push("v1.HeadWritten", clouds(9));
        } else {
            log.nothing();
        }
    }
    (log, k)
}

#[test]
fn a_key_revoked_before_the_head() {
    runtime().block_on(async {
        let (log, k) = revoked_at(4);
        let scene = log.taken().await;
        let counted = stood(&scene.ledger(), &k.public_key(), &m1(), &act(7));
        assert_eq!(counted.value, Counted::Revoked { entry: 4 });
        scene.end().await;
    });
}

#[test]
fn a_key_revoked_after_the_head() {
    runtime().block_on(async {
        let (log, k) = revoked_at(6);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        assert_eq!(ledger.head().size, 6);
        let counted = stood(&ledger, &k.public_key(), &m1(), &act(7));
        assert_eq!(counted.value, Counted::ForGood { entry: 5 });
        scene.end().await;
    });
}

#[test]
fn a_key_that_the_member_never_held() {
    runtime().block_on(async {
        let (a, k) = (person(1), person(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.first_key(&member(2), &k);
        log.nothing();
        log.nothing();
        assert_eq!(log.push("v1.HeadWritten", clouds(9)), 5);
        let scene = log.taken().await;
        let counted = stood(&scene.ledger(), &k.public_key(), &m1(), &act(7));
        assert_eq!(counted.value, Counted::NeverHeld);
        scene.end().await;
    });
}

#[test]
fn no_head_yet_and_a_standing_key() {
    runtime().block_on(async {
        let (log, k) = revoked_at(7);
        // The head taken is at size 6, before K's revocation at entry 7.
        let scene = taken_over(log.from(1)[..6].to_vec()).await;
        let counted = stood(&scene.ledger(), &k.public_key(), &m1(), &act(12));
        assert_eq!(counted.value, Counted::HostOnly);
        assert_eq!(counted.head.size, 6);
        scene.end().await;
    });
}

#[test]
fn no_head_yet_and_a_revoked_key() {
    runtime().block_on(async {
        let (log, k) = revoked_at(6);
        let scene = log.taken().await;
        let counted = stood(&scene.ledger(), &k.public_key(), &m1(), &act(12));
        assert_eq!(counted.value, Counted::Revoked { entry: 6 });
        scene.end().await;
    });
}

/// The ledger of `m1`'s security key of the seed 1 at entry 1, a setting that
/// allows plain keys at entry 2 and `m1`'s plain key of the seed 2 at entry
/// 3.
fn with_plain_key() -> Log {
    let a = person(1);
    let mut log = Log::new();
    log.first_key(&member(1), &a);
    log.plain_keys("allowed", &member(1), &a);
    assert_eq!(log.member_key(&member(1), &plain(2), &a), 3);
    log
}

#[test]
fn plain_keys_forbidden_before_the_head() {
    runtime().block_on(async {
        let (a, p) = (person(1), plain(2));
        let mut log = with_plain_key();
        assert_eq!(log.plain_keys("forbidden", &member(1), &a), 4);
        assert_eq!(log.push("v1.HeadWritten", clouds(9)), 5);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let counted = |key: &SoftKey| stood(&ledger, &key.public_key(), &m1(), &act(7)).value;
        assert_eq!(counted(&p), Counted::Forbidden { entry: Some(4) });
        assert_eq!(counted(&a), Counted::ForGood { entry: 5 });
        scene.end().await;
    });
}

#[test]
fn plain_keys_forbidden_after_the_head() {
    runtime().block_on(async {
        let mut log = with_plain_key();
        log.nothing();
        assert_eq!(log.push("v1.HeadWritten", clouds(9)), 5);
        assert_eq!(log.plain_keys("forbidden", &member(1), &person(1)), 6);
        let scene = log.taken().await;
        let counted = stood(&scene.ledger(), &plain(2).public_key(), &m1(), &act(7));
        assert_eq!(counted.value, Counted::ForGood { entry: 5 });
        scene.end().await;
    });
}

#[test]
fn a_machines_plain_key_and_a_ledger_with_no_setting() {
    runtime().block_on(async {
        let (a, d) = (person(1), plain(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.machine_key("deploy", &d, 1, &member(1), &a);
        assert_eq!(log.push("v1.HeadWritten", clouds(9)), 3);
        let scene = log.taken().await;
        let deploy = Principal::Machine("deploy".to_string());
        let counted = stood(&scene.ledger(), &d.public_key(), &deploy, &act(7));
        assert_eq!(counted.value, Counted::ForGood { entry: 3 });
        scene.end().await;
    });
}

#[test]
fn no_head_yet_and_a_plain_key() {
    runtime().block_on(async {
        let mut log = with_plain_key();
        assert_eq!(log.plain_keys("forbidden", &member(1), &person(1)), 4);
        for (size, expected) in [
            (3, Counted::HostOnly),
            (4, Counted::Forbidden { entry: Some(4) }),
        ] {
            let scene = taken_over(log.from(1)[..size].to_vec()).await;
            let counted = stood(&scene.ledger(), &plain(2).public_key(), &m1(), &act(12));
            assert_eq!(counted.value, expected);
            assert_eq!(counted.head.size, size as u64);
            scene.end().await;
        }
    });
}
