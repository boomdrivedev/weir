//! A member's first key that the key itself signed at a visit, checked under
//! that key over this ledger's domain (ledger-keys, "A signed first key
//! proves its own ledger").

use super::keys::{data, fault_at, m, refusal, standing};
use super::log::{passkey, person, Log, CREDENTIAL};
use super::{member, runtime, PREVIOUS};
use crate::{At, Fault, Part};

#[test]
fn a_first_key_signed_at_a_visit() {
    runtime().block_on(async {
        let (k, later) = (passkey(2), person(3));
        let mut log = Log::new();
        log.first_key(&member(1), &person(1));
        assert_eq!(log.first_key_signed(&member(2), &k), 2);
        assert_eq!(log.member_key(&member(2), &later, &k), 3);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let keys = ledger.keys(&m(2), At::Head).unwrap().value;
        assert_eq!(
            standing(&keys),
            [(data(&k.public_key()), 2), (data(&later.public_key()), 3)]
        );
        assert_eq!(keys[0].credential.as_deref(), Some(CREDENTIAL));
        assert_eq!(ledger.id(&m(2)), Some(log.digest(2)));
        scene.end().await;
    });
}

/// The refusal of `v4.FirstKeySigned` at entry 2 of `log`, which must be of
/// its `signature` by `m2`, and its words.
async fn unsigned(log: &Log) -> String {
    let (why, words) = fault_at(&refusal(log).await, 2, "v4.FirstKeySigned");
    assert!(
        matches!(&why, Fault::Signature { part: Part::Signature, signer, .. } if *signer == member(2)),
        "{why:?}"
    );
    assert!(words.contains("signature"), "{words}");
    words
}

#[test]
fn a_first_key_signed_for_another_ledger() {
    runtime().block_on(async {
        let k = passkey(2);
        let mut log = Log::new();
        log.first_key(&member(1), &person(1));
        let args = Log::first_key_signed_args(&member(2), &k, PREVIOUS, &k);
        log.push_key(&member(2), "v4.FirstKeySigned", args);
        let words = unsigned(&log).await;
        assert!(words.contains("fails: "), "{words}");
    });
}

#[test]
fn a_first_key_that_another_key_signed() {
    runtime().block_on(async {
        let (a, k) = (person(1), passkey(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        let args = Log::first_key_signed_args(&member(2), &k, &log.domain(), &a);
        log.push_key(&member(2), "v4.FirstKeySigned", args);
        unsigned(&log).await;
    });
}

#[test]
fn a_signed_first_key_of_a_member_with_a_key() {
    runtime().block_on(async {
        let mut log = Log::new();
        log.first_key(&member(1), &person(1));
        assert_eq!(log.first_key_signed(&member(1), &passkey(2)), 2);
        let (why, words) = fault_at(&refusal(&log).await, 2, "v4.FirstKeySigned");
        assert_eq!(
            why,
            Fault::Chain {
                principal: m(1),
                named: None,
                last: Some(log.digest(1)),
            }
        );
        assert!(words.contains("has key events already"), "{words}");
    });
}
