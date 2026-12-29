//! Each member's role events, and what stands for each: a membership, which
//! gives a first role alone, or a member's signature (ledger-roles).

use serde_json::{json, Value};

use super::keys::{fault_at, refusal};
use super::log::{person, plain, Log, NAMESPACE};
use super::{at, member, runtime, PREVIOUS};
use crate::{Fault, Part};

const GRANTED: &str = "v1.RoleGranted";
const REMOVED: &str = "v1.RoleRemoved";

/// The `givenBy` of a membership.
fn membership() -> Value {
    json!({"is": "membership", "signedIn": at("07:00")})
}

/// A ledger of `m1`'s first key, of the seed 1, at entry 1 and their role
/// `owner`, which their membership gave, at entry 2.
fn owner() -> Log {
    let mut log = Log::new();
    log.first_key(&member(1), &person(1));
    assert_eq!(log.role(&member(1), "owner", membership()), 2);
    log
}

/// Asserts that the read of `log` is refused at the entry `number` of `event`
/// for the signature of `signer`, in words that hold `named`.
async fn assert_unsigned(log: &Log, number: i64, event: &str, signer: &str, named: &str) {
    let (why, words) = fault_at(&refusal(log).await, number, event);
    assert!(
        matches!(&why, Fault::Signature { part: Part::Signature, signer: of, .. } if of == signer),
        "{why:?}"
    );
    assert!(words.contains(named), "{words}");
}

#[test]
fn a_members_roles_one_after_another() {
    runtime().block_on(async {
        let (a, m1, m2, m3) = (person(1), member(1), member(2), member(3));
        let mut log = owner();
        // A first role by the membership, then a change, its end and a new
        // one, each by the owner; and a first role that the owner gives.
        assert_eq!(log.role(&m2, "member", membership()), 3);
        assert_eq!(log.grant(&m2, "reviewer", &m1, &a), 4);
        assert_eq!(log.remove_role(&m2, "reviewer", &m1, &a), 5);
        assert_eq!(log.grant(&m2, "member", &m1, &a), 6);
        assert_eq!(log.last_role(&m3), None);
        assert_eq!(log.grant(&m3, "member", &m1, &a), 7);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        assert_eq!((ledger.head().size, ledger.stop()), (7, None));
        scene.end().await;
    });
}

#[test]
fn a_membership_after_a_role_event_of_the_member() {
    runtime().block_on(async {
        let (a, m1, m2) = (person(1), member(1), member(2));
        let first = |log: &mut Log| log.role(&m2, "member", membership());
        let mut by_membership = owner();
        first(&mut by_membership);
        let mut by_member = owner();
        by_member.grant(&m2, "member", &m1, &a);
        let mut removed = owner();
        first(&mut removed);
        removed.remove_role(&m2, "member", &m1, &a);
        for mut log in [by_membership, by_member, removed] {
            let last = log.last_role(&m2).expect("a role event");
            let entry = log.role(&m2, "owner", membership());
            let number = i64::try_from(entry).unwrap();
            let (why, words) = fault_at(&refusal(&log).await, number, GRANTED);
            assert_eq!(
                why,
                Fault::FirstRole {
                    member: m2.clone(),
                    last: last.clone(),
                }
            );
            for named in ["only a first role", &m2, &last] {
                assert!(words.contains(named), "{words} names no {named}");
            }
        }
    });
}

#[test]
fn a_grant_that_names_a_wrong_previous() {
    runtime().block_on(async {
        let (a, m1, m2) = (person(1), member(1), member(2));
        // Of a member with a role event: none, and another digest. Of a
        // member with none: a digest.
        for (has, named) in [
            (true, None),
            (true, Some(PREVIOUS)),
            (false, Some(PREVIOUS)),
        ] {
            let mut log = owner();
            if has {
                log.role(&m2, "member", membership());
            }
            let last = log.last_role(&m2);
            let given_by = log.member_gives(&m2, "reviewer", named, &m1, &a);
            let number = i64::try_from(log.role(&m2, "reviewer", given_by)).unwrap();
            let (why, words) = fault_at(&refusal(&log).await, number, GRANTED);
            assert_eq!(
                why,
                Fault::RoleChain {
                    member: m2.clone(),
                    named: named.map(str::to_string),
                    last: last.clone(),
                }
            );
            let named = named.unwrap_or("names no previous role event");
            assert!(words.contains(named), "{words}");
            let last = last.unwrap_or_else(|| "has no role event".to_string());
            assert!(words.contains(&last), "{words}");
        }
    });
}

#[test]
fn a_removal_that_names_a_wrong_previous() {
    runtime().block_on(async {
        let (a, m1, m2) = (person(1), member(1), member(2));
        for has in [true, false] {
            let mut log = owner();
            if has {
                log.role(&m2, "member", membership());
            }
            let last = log.last_role(&m2);
            let args = log.remove_role_args(&m2, "member", PREVIOUS, &m1, &a);
            let number = i64::try_from(log.push_role(&m2, REMOVED, args)).unwrap();
            let (why, _) = fault_at(&refusal(&log).await, number, REMOVED);
            assert_eq!(
                why,
                Fault::RoleChain {
                    member: m2.clone(),
                    named: Some(PREVIOUS.to_string()),
                    last,
                }
            );
        }
    });
}

#[test]
fn a_grant_whose_signature_fails() {
    runtime().block_on(async {
        let (a, m1, m2) = (person(1), member(1), member(2));
        // Signed by a key that stands for nobody.
        let mut log = owner();
        log.grant(&m2, "member", &m1, &person(9));
        let none = "no key that stands for the member";
        assert_unsigned(&log, 3, GRANTED, &m1, none).await;
        // Signed over another role.
        let mut log = owner();
        let given_by = log.member_gives(&m2, "member", None, &m1, &a);
        log.role(&m2, "owner", given_by);
        assert_unsigned(&log, 3, GRANTED, &m1, "signature").await;
        // Signed by the owner's key, and said to be by another member.
        let mut log = owner();
        log.grant(&m2, "member", &member(3), &a);
        assert_unsigned(&log, 3, GRANTED, &member(3), none).await;
        // Signed as a key's event is.
        let mut log = owner();
        let mut given_by = log.member_gives(&m2, "member", None, &m1, &a);
        let signed = format!(
            "timber-grant/1\nrole-granted\n{}\n{m2}\nmember\n\n{m1}\n",
            log.domain()
        );
        given_by["signature"] = json!(a.sign(NAMESPACE, signed.as_bytes()));
        log.role(&m2, "member", given_by);
        assert_unsigned(&log, 3, GRANTED, &m1, "signature").await;
    });
}

#[test]
fn a_removal_whose_signature_fails() {
    runtime().block_on(async {
        let (m1, m2) = (member(1), member(2));
        let mut log = owner();
        log.role(&m2, "member", membership());
        log.remove_role(&m2, "member", &m1, &person(9));
        let none = "no key that stands for the member";
        assert_unsigned(&log, 4, REMOVED, &m1, none).await;
    });
}

#[test]
fn a_grant_by_a_key_that_does_not_stand() {
    runtime().block_on(async {
        let (a, b, m1, m2) = (person(1), person(2), member(1), member(2));
        // By a key revoked before it, and by one registered after it.
        let mut log = owner();
        log.member_key(&m1, &b, &a);
        assert_eq!(log.revoke_member_key(&m1, &a, &b), 4);
        assert_eq!(log.grant(&m2, "member", &m1, &a), 5);
        assert_unsigned(&log, 5, GRANTED, &m1, "signed it").await;
        let mut log = owner();
        assert_eq!(log.grant(&m2, "member", &m1, &b), 3);
        assert_eq!(log.member_key(&m1, &b, &a), 4);
        assert_unsigned(&log, 3, GRANTED, &m1, "signed it").await;
    });
}

#[test]
fn a_grant_that_no_touch_signed() {
    runtime().block_on(async {
        let (a, m1, m2) = (person(1), member(1), member(2));
        let mut log = owner();
        log.plain_keys("allowed", &m1, &a);
        log.member_key(&m1, &plain(2), &a);
        assert_eq!(log.grant(&m2, "member", &m1, &plain(2)), 5);
        assert_unsigned(&log, 5, GRANTED, &m1, "no touch signed it").await;
    });
}
