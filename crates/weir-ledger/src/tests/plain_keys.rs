//! The account's setting of persons' plain SSH keys: its answer at an entry,
//! its chain and its signature, a member's plain key registered only while
//! it allows one, the touch that each key event and each setting needs, and
//! each answer of a key that says whether the setting forbids it
//! (ledger-keys).

use serde_json::Value;
use ssh_key::PublicKey;

use super::keys::{data, fault_at, m, refusal, standing};
use super::log::{host, line, message, person, plain, Log, NAMESPACE, SETTINGS};
use super::{member, runtime, PREVIOUS};
use crate::events::v4;
use crate::keys::plain_keys_message;
use crate::{At, Fault, Part, PlainKeys, Principal};

/// A ledger of `m1`'s first key, a security key of the seed 1, at entry 1,
/// and a setting that allows plain keys at entry 2.
fn allowed() -> Log {
    let a = person(1);
    let mut log = Log::new();
    log.first_key(&member(1), &a);
    assert_eq!(log.plain_keys("allowed", &member(1), &a), 2);
    log
}

/// The ledger of [`allowed`] with `m1`'s plain key of the seed 2 registered
/// at entry 3.
fn with_plain_key() -> Log {
    let mut log = allowed();
    assert_eq!(log.member_key_v4(&member(1), &plain(2), &person(1)), 3);
    log
}

#[test]
fn a_ledger_with_no_setting() {
    runtime().block_on(async {
        let (a, b) = (person(1), person(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.member_key(&member(1), &b, &a);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let setting = ledger.plain_keys(At::Head).unwrap();
        assert_eq!(setting.value, PlainKeys::Forbidden { entry: None });
        assert_eq!((setting.head, setting.stale), (ledger.head(), None));
        scene.end().await;
    });
}

#[test]
fn the_setting_at_entries() {
    runtime().block_on(async {
        let a = person(1);
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.nothing();
        assert_eq!(log.plain_keys("allowed", &member(1), &a), 3);
        log.nothing();
        log.nothing();
        assert_eq!(log.plain_keys("forbidden", &member(1), &a), 6);
        log.nothing();
        let scene = log.taken().await;
        let ledger = scene.ledger();
        assert_eq!(ledger.head().size, 7);
        let at = |at| ledger.plain_keys(at).unwrap().value;
        assert_eq!(at(At::Entry(3)), PlainKeys::Forbidden { entry: None });
        assert_eq!(at(At::Entry(4)), PlainKeys::Allowed { entry: 3 });
        assert_eq!(at(At::Entry(6)), PlainKeys::Allowed { entry: 3 });
        assert_eq!(at(At::Head), PlainKeys::Forbidden { entry: Some(6) });
        let behind = ledger.plain_keys(At::Entry(8)).unwrap_err();
        assert_eq!((behind.asked, behind.head), (8, ledger.head()));
        scene.end().await;
    });
}

#[test]
fn a_setting_that_names_a_wrong_previous() {
    runtime().block_on(async {
        for named in [None, Some(PREVIOUS)] {
            let mut log = allowed();
            let last = log.last(SETTINGS);
            let args = log.plain_keys_args("forbidden", named, &member(1), &person(1));
            log.push_key(SETTINGS, "v4.PlainKeyPolicyChanged", args);
            let (why, words) = fault_at(&refusal(&log).await, 3, "v4.PlainKeyPolicyChanged");
            assert_eq!(
                why,
                Fault::Setting {
                    named: named.map(str::to_string),
                    last: Some(last.clone()),
                }
            );
            assert!(words.contains(&last), "{words}");
            assert!(
                words.contains(named.unwrap_or("names no previous setting")),
                "{words}"
            );
        }
    });
}

#[test]
fn a_setting_signed_over_another_setting() {
    runtime().block_on(async {
        let a = person(1);
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        let mut args = log.plain_keys_args("forbidden", None, &member(1), &a);
        args["setting"] = Value::from("allowed");
        log.push_key(SETTINGS, "v4.PlainKeyPolicyChanged", args);
        let (why, words) = fault_at(&refusal(&log).await, 2, "v4.PlainKeyPolicyChanged");
        assert!(
            matches!(&why, Fault::Signature { part: Part::Signature, signer, .. } if *signer == member(1)),
            "{why:?}"
        );
        assert!(words.contains("does not verify"), "{words}");
    });
}

#[test]
fn the_settings_message() {
    let domain = format!("sha256:{}", "d".repeat(64));
    let setting = |previous: Option<&str>| v4::PlainKeyPolicyChanged {
        at: super::at("09:30"),
        by: v4::Member(member(1)),
        previous: previous.map(|previous| v4::Digest(previous.to_string())),
        setting: v4::PlainKeyPolicyChangedSetting::Allowed,
        signature: v4::Sshsig(String::new()),
    };
    let lines = |previous: &str| {
        message(&[
            "timber-key/1",
            "plain-keys",
            &domain,
            "allowed",
            previous,
            &member(1),
        ])
    };
    assert_eq!(plain_keys_message(&domain, &setting(None)), lines(""));
    assert_eq!(
        plain_keys_message(&domain, &setting(Some(PREVIOUS))),
        lines(PREVIOUS)
    );
}

#[test]
fn a_plain_key_registered_while_allowed() {
    runtime().block_on(async {
        let (a, p) = (person(1), plain(2));
        let mut log = with_plain_key();
        assert_eq!(log.plain_keys("forbidden", &member(1), &a), 4);
        assert_eq!(log.revoke_member_key_v4(&member(1), &p, &a), 5);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let (a, p) = (data(&a.public_key()), data(&p.public_key()));
        let at_four = ledger.keys(&m(1), At::Entry(4)).unwrap().value;
        assert_eq!(standing(&at_four), [(a.clone(), 1), (p, 3)]);
        let head = ledger.keys(&m(1), At::Head).unwrap().value;
        assert_eq!(standing(&head), [(a, 1)]);
        scene.end().await;
    });
}

/// Asserts that the read of `log` is refused at the entry `number`, a
/// registration of `m1`'s plain key of the seed 2 that the setting at
/// `entry` forbids, and that its words hold `named`.
async fn assert_forbidden(log: &Log, number: i64, entry: Option<u64>, named: &str) {
    let (why, words) = fault_at(&refusal(log).await, number, "v4.MemberKeyRegistered");
    let key = line(&plain(2));
    assert_eq!(
        why,
        Fault::PlainForbidden {
            key: key.clone(),
            member: member(1),
            entry,
        }
    );
    for named in [key.as_str(), &member(1), named] {
        assert!(words.contains(named), "{words} names no {named}");
    }
}

#[test]
fn a_plain_key_registered_with_no_setting() {
    runtime().block_on(async {
        let a = person(1);
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        assert_eq!(log.member_key_v4(&member(1), &plain(2), &a), 2);
        assert_forbidden(&log, 2, None, "no entry allows plain keys").await;
    });
}

#[test]
fn a_plain_key_registered_after_an_entry_that_forbids_it() {
    runtime().block_on(async {
        let a = person(1);
        let mut log = allowed();
        assert_eq!(log.plain_keys("forbidden", &member(1), &a), 3);
        assert_eq!(log.member_key_v4(&member(1), &plain(2), &a), 4);
        assert_forbidden(&log, 4, Some(3), "entry 3 forbids plain keys").await;
    });
}

#[test]
fn a_machines_plain_key_where_plain_keys_are_forbidden() {
    runtime().block_on(async {
        let (a, d, h) = (person(1), plain(2), plain(3));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.machine_key("deploy", &d, 1, &member(1), &a);
        log.host_key(&host(1), &line(&h));
        let scene = log.taken().await;
        let ledger = scene.ledger();
        for (principal, key, entry) in [
            (Principal::Machine("deploy".to_string()), d, 2),
            (Principal::Host(host(1)), h, 3),
        ] {
            let keys = ledger.keys(&principal, At::Head).unwrap().value;
            assert_eq!(standing(&keys), [(data(&key.public_key()), entry)]);
            assert!(!keys[0].forbidden, "{principal}");
            let held = ledger.holder(&key.public_key(), At::Head).unwrap().value;
            assert!(!held.expect("a holder").forbidden, "{principal}");
        }
        scene.end().await;
    });
}

/// Asserts that the read of `log` is refused at entry 4, `event`, since no
/// touch signed it.
async fn assert_untouched(log: &Log, event: &str) {
    let (why, words) = fault_at(&refusal(log).await, 4, event);
    assert!(
        matches!(&why, Fault::Signature { part: Part::Signature, signer, .. } if *signer == member(1)),
        "{why:?}"
    );
    assert!(words.contains("no touch signed it"), "{words}");
}

#[test]
fn a_plain_key_signs_a_later_key() {
    runtime().block_on(async {
        let mut log = with_plain_key();
        log.member_key_v4(&member(1), &person(3), &plain(2));
        assert_untouched(&log, "v4.MemberKeyRegistered").await;
    });
}

#[test]
fn a_plain_key_signs_the_setting() {
    runtime().block_on(async {
        let mut log = with_plain_key();
        log.plain_keys("forbidden", &member(1), &plain(2));
        assert_untouched(&log, "v4.PlainKeyPolicyChanged").await;
    });
}

#[test]
fn a_plain_keys_possession_that_fails() {
    runtime().block_on(async {
        let (a, p) = (person(1), plain(2));
        let mut log = allowed();
        let mut args = log.member_key_args(&member(1), &p, &a);
        let holds = message(&["timber-key/1", "holds", &member(1), &line(&p)]);
        args["possession"] = Value::from(a.sign(NAMESPACE, &holds));
        log.push_key(&member(1), "v4.MemberKeyRegistered", args);
        let (why, words) = fault_at(&refusal(&log).await, 3, "v4.MemberKeyRegistered");
        assert!(
            matches!(
                &why,
                Fault::Signature {
                    part: Part::Possession,
                    ..
                }
            ),
            "{why:?}"
        );
        assert!(words.contains("possession"), "{words}");
    });
}

#[test]
fn a_plain_key_under_each_setting() {
    runtime().block_on(async {
        let (a, p) = (person(1), plain(2));
        let mut log = with_plain_key();
        assert_eq!(log.plain_keys("forbidden", &member(1), &a), 4);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        for (at, forbidden) in [(At::Entry(4), false), (At::Head, true)] {
            let keys = ledger.keys(&m(1), at).unwrap().value;
            assert_eq!(
                standing(&keys),
                [(data(&a.public_key()), 1), (data(&p.public_key()), 3)]
            );
            assert_eq!((keys[0].forbidden, keys[1].forbidden), (false, forbidden));
            let held = |key: &PublicKey| ledger.holder(key, at).unwrap().value.expect("a holder");
            assert!(!held(&a.public_key()).forbidden);
            assert_eq!(held(&p.public_key()).forbidden, forbidden);
        }
        scene.end().await;
    });
}
