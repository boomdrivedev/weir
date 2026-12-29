//! A member's first key and what vouches for it: their sign-in alone, for ten
//! minutes, or the key itself, which signed over this ledger's domain
//! (ledger-keys, "A first key says what vouches for it").

use serde_json::{json, Value};

use super::keys::{data, fault_at, m, refusal, standing};
use super::log::{passkey, person, Log, CREDENTIAL};
use super::{member, runtime, PREVIOUS};
use crate::{At, Fault, Part};

/// The event's name.
const FIRST: &str = "v1.FirstKeyRegistered";

/// A ledger of `m1`'s first key at entry 1 and, at entry 2, `m2`'s passkey of
/// the seed 2, for which `vouched_by` of the ledger so far stands.
fn second_member(vouched_by: impl FnOnce(&Log) -> Value) -> Log {
    let mut log = Log::new();
    log.first_key(&member(1), &person(1));
    let args = Log::first_key_args(&member(2), &passkey(2), vouched_by(&log));
    assert_eq!(log.push_key(&member(2), FIRST, args), 2);
    log
}

/// The `vouchedBy` of a sign-in at `signed_in`.
fn sign_in(signed_in: &str) -> Value {
    json!({"is": "sign_in", "signedIn": signed_in})
}

#[test]
fn a_first_key_signed_at_a_visit() {
    runtime().block_on(async {
        let (k, later) = (passkey(2), person(3));
        let mut log = Log::new();
        log.first_key(&member(1), &person(1));
        // Its sign-in is an hour old, and proves nothing here.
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

#[test]
fn a_first_key_ten_minutes_after_its_sign_in() {
    runtime().block_on(async {
        // The entry is of 09:00:00.
        let log = second_member(|_| sign_in("2026-12-14T08:50:00Z"));
        let scene = log.taken().await;
        let keys = scene.ledger().keys(&m(2), At::Head).unwrap().value;
        assert_eq!(standing(&keys), [(data(&passkey(2).public_key()), 2)]);
        scene.end().await;
    });
}

#[test]
fn a_first_key_more_than_ten_minutes_after_its_sign_in() {
    runtime().block_on(async {
        let signed_in = "2026-12-14T08:49:59Z";
        let log = second_member(|_| sign_in(signed_in));
        let (why, words) = fault_at(&refusal(&log).await, 2, FIRST);
        assert_eq!(
            why,
            Fault::SignInOld {
                signed_in: signed_in.to_string(),
                at: super::at("09:00"),
            }
        );
        assert!(words.contains("ten minutes"), "{words}");
    });
}

/// Asserts that the read of `log` is refused at entry 2 for the signature of
/// `m2`'s first key.
async fn assert_unsigned(log: &Log) {
    let (why, words) = fault_at(&refusal(log).await, 2, FIRST);
    assert!(
        matches!(&why, Fault::Signature { part: Part::Signature, signer, .. } if *signer == member(2)),
        "{why:?}"
    );
    assert!(words.contains("signature"), "{words}");
}

#[test]
fn a_first_key_signed_for_another_ledger() {
    runtime().block_on(async {
        let log = second_member(|_| Log::passkey_vouches(&member(2), PREVIOUS, &passkey(2)));
        assert_unsigned(&log).await;
    });
}

#[test]
fn a_first_key_that_another_key_signed() {
    runtime().block_on(async {
        let log = second_member(|log| Log::passkey_vouches(&member(2), &log.domain(), &person(1)));
        assert_unsigned(&log).await;
    });
}

#[test]
fn a_first_key_of_a_member_with_a_key() {
    runtime().block_on(async {
        for signed in [false, true] {
            let mut log = Log::new();
            log.first_key(&member(1), &person(1));
            let entry = if signed {
                log.first_key_signed(&member(1), &passkey(2))
            } else {
                log.first_key(&member(1), &passkey(2))
            };
            assert_eq!(entry, 2);
            let (why, words) = fault_at(&refusal(&log).await, 2, FIRST);
            assert_eq!(
                why,
                Fault::Chain {
                    principal: m(1),
                    named: None,
                    last: Some(log.digest(1)),
                }
            );
            assert!(words.contains("has key events already"), "{words}");
        }
    });
}
