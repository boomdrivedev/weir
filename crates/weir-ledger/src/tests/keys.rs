//! Each principal's keys, read from the key events under the copy's head
//! and checked again as every copy checks them (ledger-keys): the digests
//! of a copy, the keys and holders at entries, the rule of the pure fold
//! of key steps and settings as one property test, and each refusal of an event that
//! does not fold (a-rule-over-every-input-is-one-property-test).

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ed25519_dalek::{Signer as _, SigningKey};
use proptest::prelude::*;
use serde_json::json;
use ssh_key::public::{Ed25519PublicKey, KeyData};
use ssh_key::PublicKey;

use serde_json::Value;

use super::log::{host, line, line_of, person, plain, Log, CODE, NAMESPACE};
use super::{at, made, member, runtime, team};
use crate::keys::{Change, Keys, Step};
use crate::{At, Fault, Held, Part, PlainKeys, Principal, StandingKey, Unread};

/// The member `m<n>` as a principal.
pub(super) fn m(n: u32) -> Principal {
    Principal::Member(member(n))
}

/// Each of `keys` by its key data and its registration's entry.
pub(super) fn standing(keys: &[StandingKey]) -> Vec<(KeyData, u64)> {
    keys.iter()
        .map(|standing| (standing.key.key_data().clone(), standing.registered))
        .collect()
}

/// The key data of `key`.
pub(super) fn data(key: &PublicKey) -> KeyData {
    key.key_data().clone()
}

#[test]
fn the_digests_of_a_copy() {
    runtime().block_on(async {
        let a = person(1);
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.machine_key("deploy", &plain(2), 1, &member(1), &a);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let (first, second) = (log.digest(1), log.digest(2));
        assert_ne!(first, second);
        assert_eq!(ledger.domain(), Some(first.as_str()));
        assert_eq!(ledger.id(&m(1)), Some(first));
        assert_eq!(
            ledger.id(&Principal::Machine("deploy".to_string())),
            Some(second)
        );
        scene.end().await;
    });
}

/// The ledger of "Keys at entries": a member's first key A at entry 1, a
/// later key B at entry 3 and A's revocation at entry 6, with events of no
/// key between them, and its two keys.
fn keys_at_entries_log() -> (Log, PublicKey, PublicKey) {
    let (a, b) = (person(1), person(2));
    let mut log = Log::new();
    log.first_key(&member(1), &a);
    log.nothing();
    log.member_key(&member(1), &b, &a);
    log.nothing();
    log.nothing();
    log.revoke_member_key(&member(1), &a, &b);
    log.nothing();
    assert_eq!(log.len(), 7);
    (log, a.public_key(), b.public_key())
}

#[test]
fn keys_at_entries() {
    runtime().block_on(async {
        let (log, a, b) = keys_at_entries_log();
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let at = |entry| standing(&ledger.keys(&m(1), At::Entry(entry)).unwrap().value);
        assert_eq!(at(2), [(data(&a), 1)]);
        assert_eq!(at(4), [(data(&a), 1), (data(&b), 3)]);
        assert_eq!(at(7), [(data(&b), 3)]);
        let head = ledger.keys(&m(1), At::Head).unwrap();
        assert_eq!(standing(&head.value), [(data(&b), 3)]);
        assert_eq!(head.head, ledger.head());
        assert_eq!(head.stale, None);
        scene.end().await;
    });
}

#[test]
fn holders_of_the_keys_at_entries() {
    runtime().block_on(async {
        let (log, a, b) = keys_at_entries_log();
        let scene = log.taken().await;
        let ledger = scene.ledger();
        assert_eq!(
            ledger.holder(&b, At::Entry(4)).unwrap().value,
            Some(Held {
                principal: m(1),
                registered: 3,
                revoked: None,
                forbidden: false,
            })
        );
        assert_eq!(
            ledger.holder(&a, At::Entry(7)).unwrap().value,
            Some(Held {
                principal: m(1),
                registered: 1,
                revoked: Some(6),
                forbidden: false,
            })
        );
        let never = person(9).public_key();
        assert_eq!(ledger.holder(&never, At::Head).unwrap().value, None);
        scene.end().await;
    });
}

/// A drawn step of the pure fold.
#[derive(Debug, Clone)]
enum Drawn {
    /// A key step: its principal, its key and whether it revokes.
    Key {
        principal: usize,
        key: u8,
        revokes: bool,
    },
    /// A setting of plain keys, and whether it allows them.
    Setting { allowed: bool },
}

fn drawn() -> impl Strategy<Value = Drawn> {
    prop_oneof![
        3 => (0usize..3, 1u8..=4, proptest::bool::weighted(0.4)).prop_map(
            |(principal, key, revokes)| Drawn::Key {
                principal,
                key,
                revokes,
            }
        ),
        1 => any::<bool>().prop_map(|allowed| Drawn::Setting { allowed }),
    ]
}

/// The principals that the property's steps draw from, the member first.
fn principals() -> [Principal; 3] {
    [
        m(1),
        Principal::Machine("deploy".to_string()),
        Principal::Host("hst-1".to_string()),
    ]
}

/// The place of the member in [`principals`].
const MEMBER: usize = 0;

/// Whether the property's key `seed` is a plain key: 1 and 2 are, and 3 and
/// 4 are security keys.
fn is_plain(seed: u8) -> bool {
    seed <= 2
}

/// The property's key `seed`.
fn drawn_key(seed: u8) -> PublicKey {
    if is_plain(seed) {
        plain(seed).public_key()
    } else {
        person(seed).public_key()
    }
}

/// The last of `settings`, each its entry and whether it allows plain keys,
/// that comes before `entry`.
fn setting_before(settings: &[(u64, bool)], entry: u64) -> PlainKeys {
    match settings.iter().filter(|(at, _)| *at < entry).max() {
        Some((at, true)) => PlainKeys::Allowed { entry: *at },
        Some((at, false)) => PlainKeys::Forbidden { entry: Some(*at) },
        None => PlainKeys::Forbidden { entry: None },
    }
}

proptest! {
    /// For every sequence of key steps and settings, the fold refuses
    /// exactly a registration of a key that it took before, a registration
    /// of a member's plain key where the last setting before it is not
    /// `allowed`, and a revocation of a key that does not stand for its
    /// principal. Of the steps that it takes, a key stands for its principal
    /// at an entry exactly where its registration comes before the entry and
    /// no revocation of it does, its holder is the principal of its
    /// registration before the entry, with its revocation before the entry,
    /// and each is forbidden exactly where it is a member's plain key and
    /// the last setting before the entry is not `allowed`.
    #[test]
    fn any_sequence_of_keys_and_settings(steps in proptest::collection::vec(drawn(), 0..16)) {
        let principals = principals();
        let mut keys = Keys::default();
        // Each key step taken: its entry, its principal, its key and whether
        // it revokes.
        let mut taken: Vec<(u64, usize, u8, bool)> = Vec::new();
        // Each setting: its entry and whether it allows plain keys.
        let mut settings: Vec<(u64, bool)> = Vec::new();
        for (at, step) in steps.iter().enumerate() {
            let entry = at as u64 + 1;
            let (of, seed, revokes) = match step {
                Drawn::Setting { allowed } => {
                    keys.set(entry, *allowed);
                    settings.push((entry, *allowed));
                    continue;
                }
                Drawn::Key { principal, key, revokes } => (*principal, *key, *revokes),
            };
            let registered = taken
                .iter()
                .find(|(_, _, key, revokes)| *key == seed && !revokes);
            let revoked = taken.iter().any(|(_, _, key, revokes)| *key == seed && *revokes);
            let allowed = matches!(setting_before(&settings, entry), PlainKeys::Allowed { .. });
            let refused_by_rule = if revokes {
                !matches!(registered, Some((_, principal, _, _)) if *principal == of) || revoked
            } else {
                registered.is_some() || (of == MEMBER && is_plain(seed) && !allowed)
            };
            let change = if revokes {
                Change::Revoked
            } else {
                Change::Registered { credential: None }
            };
            let folded = keys.step(Step {
                entry,
                principal: principals[of].clone(),
                key: drawn_key(seed),
                change,
            });
            prop_assert_eq!(folded.is_err(), refused_by_rule, "step {}: {:?}", entry, step);
            if folded.is_ok() {
                taken.push((entry, of, seed, revokes));
            }
        }
        for entry in 0..=steps.len() as u64 + 1 {
            let setting = setting_before(&settings, entry);
            prop_assert_eq!(keys.plain_keys(entry), setting);
            let forbids = |of: usize, seed: u8| {
                of == MEMBER && is_plain(seed) && !matches!(setting, PlainKeys::Allowed { .. })
            };
            for (of, principal) in principals.iter().enumerate() {
                let expected: Vec<StandingKey> = taken
                    .iter()
                    .filter(|(at, by, _, revokes)| *at < entry && *by == of && !revokes)
                    .filter(|(_, _, seed, _)| {
                        !taken.iter().any(|(at, by, other, revokes)| {
                            *revokes && *at < entry && *by == of && other == seed
                        })
                    })
                    .map(|(at, _, seed, _)| StandingKey {
                        key: drawn_key(*seed),
                        registered: *at,
                        credential: None,
                        forbidden: forbids(of, *seed),
                    })
                    .collect();
                prop_assert_eq!(keys.standing(principal, entry), expected);
            }
            for seed in 1..=4u8 {
                let registration = taken
                    .iter()
                    .find(|(at, _, of, revokes)| *of == seed && !revokes && *at < entry);
                let expected = registration.map(|(registered, by, _, _)| Held {
                    principal: principals[*by].clone(),
                    registered: *registered,
                    revoked: taken
                        .iter()
                        .find(|(at, _, of, revokes)| *of == seed && *revokes && *at < entry)
                        .map(|(at, _, _, _)| *at),
                    forbidden: forbids(*by, seed),
                });
                prop_assert_eq!(keys.holder(&data(&drawn_key(seed)), entry), expected);
            }
        }
    }
}

#[test]
fn a_key_line_is_compared_by_its_key() {
    let key = person(1).public_key();
    let mut commented = key.clone();
    commented.set_comment("a comment");
    assert_ne!(line(&person(1)), commented.to_openssh().unwrap());
    let mut keys = Keys::default();
    keys.step(Step {
        entry: 1,
        principal: m(1),
        key: commented,
        change: Change::Registered { credential: None },
    })
    .unwrap();
    assert!(keys.holder(key.key_data(), 2).is_some());
}

/// The refusal of the read of a copy that took the head over `log`.
pub(super) async fn refusal(log: &Log) -> Unread {
    let scene = log.taken().await;
    let unread = scene.read().expect_err("the copy is refused whole");
    scene.end().await;
    unread
}

/// Asserts that `unread` refuses the copy whole at the entry `number` of
/// `event`, for `why`, and that its words name each of `named`.
fn assert_entry(unread: &Unread, number: i64, event: &str, why: &Fault, named: &[&str]) {
    assert_eq!(
        unread,
        &Unread::Entry {
            number,
            event: event.to_string(),
            why: why.clone(),
        }
    );
    let words = unread.to_string();
    assert!(words.contains("no team, no key and no head"), "{words}");
    for named in [format!("`{number}`"), format!("`{event}`")]
        .iter()
        .map(String::as_str)
        .chain(named.iter().copied())
    {
        assert!(words.contains(named), "{words} names no {named}");
    }
}

/// A `v3.TeamMade` of `release`, so that a refusal is seen to take the
/// teams too.
fn release() -> Value {
    made(&team(1), "release", &at("09:00"))
}

#[test]
fn a_wrong_previous() {
    runtime().block_on(async {
        let (a, b) = (person(1), person(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.push("v3.TeamMade", release());
        let (first, other) = (log.digest(1), log.digest(2));
        log.set_last(&member(1), &other);
        assert_eq!(log.member_key(&member(1), &b, &a), 3);
        let unread = refusal(&log).await;
        let why = Fault::Chain {
            principal: m(1),
            named: Some(other.clone()),
            last: Some(first),
        };
        assert_entry(&unread, 3, "v1.MemberKeyRegistered", &why, &[&other]);
    });
}

#[test]
fn a_second_first_key() {
    runtime().block_on(async {
        let mut log = Log::new();
        log.first_key(&member(1), &person(1));
        log.first_key(&member(1), &person(2));
        let unread = refusal(&log).await;
        let why = Fault::Chain {
            principal: m(1),
            named: None,
            last: Some(log.digest(1)),
        };
        assert_entry(
            &unread,
            2,
            "v1.FirstKeyRegistered",
            &why,
            &["has key events already"],
        );
    });
}

#[test]
fn a_key_registered_for_a_second_member() {
    runtime().block_on(async {
        let (a, k, c) = (person(1), person(2), person(3));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        assert_eq!(log.member_key(&member(1), &k, &a), 2);
        log.first_key(&member(2), &c);
        assert_eq!(log.member_key(&member(2), &k, &c), 4);
        let unread = refusal(&log).await;
        let why = Fault::HeldAlready {
            key: line(&k),
            holder: m(1),
        };
        assert_entry(
            &unread,
            4,
            "v1.MemberKeyRegistered",
            &why,
            &[&line(&k), &member(1)],
        );
    });
}

#[test]
fn a_revocation_of_a_key_never_held() {
    runtime().block_on(async {
        let (a, x) = (person(1), person(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        assert_eq!(log.revoke_member_key(&member(1), &x, &a), 2);
        let unread = refusal(&log).await;
        let why = Fault::NotHeld {
            key: line(&x),
            principal: m(1),
        };
        assert_entry(&unread, 2, "v1.MemberKeyRevoked", &why, &[&line(&x)]);
    });
}

#[test]
fn a_machines_keys() {
    runtime().block_on(async {
        let (a, d) = (person(1), plain(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.nothing();
        assert_eq!(log.machine_key("deploy", &d, 2, &member(1), &a), 3);
        log.nothing();
        assert_eq!(log.revoke_machine_key("deploy", &d, 4, &member(1), &a), 5);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let deploy = Principal::Machine("deploy".to_string());
        let at_four = ledger.keys(&deploy, At::Entry(4)).unwrap().value;
        assert_eq!(standing(&at_four), [(data(&d.public_key()), 3)]);
        assert_eq!(ledger.keys(&deploy, At::Head).unwrap().value, []);
        scene.end().await;
    });
}

#[test]
fn a_head_that_is_not_its_entrys_digest() {
    runtime().block_on(async {
        let a = person(1);
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.nothing();
        let mut args = log.machine_key_args("deploy", &plain(2), 2, &member(1), &a);
        let wrong = log.digest(1);
        args["head"] = Value::from(wrong.clone());
        assert_eq!(log.push_key("deploy", "v2.MachineKeyRegistered", args), 3);
        let unread = refusal(&log).await;
        let why = Fault::MachineHead {
            size: 2,
            head: wrong.clone(),
        };
        assert_entry(
            &unread,
            3,
            "v2.MachineKeyRegistered",
            &why,
            &["size 2", &wrong],
        );
    });
}

#[test]
fn a_size_that_does_not_come_before_its_event() {
    runtime().block_on(async {
        let a = person(1);
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.nothing();
        let mut args = log.machine_key_args("deploy", &plain(2), 2, &member(1), &a);
        args["size"] = Value::from(3);
        assert_eq!(log.push_key("deploy", "v2.MachineKeyRegistered", args), 3);
        let unread = refusal(&log).await;
        let why = Fault::MachineHead {
            size: 3,
            head: log.digest(2),
        };
        assert_entry(&unread, 3, "v2.MachineKeyRegistered", &why, &["size 3"]);
    });
}

/// The fault of `unread`, which refuses the entry `number` of `event`, and
/// its words, which name the entry and the event.
pub(super) fn fault_at(unread: &Unread, number: i64, event: &str) -> (Fault, String) {
    let Unread::Entry {
        number: at,
        event: of,
        why,
    } = unread
    else {
        panic!("the read was not refused at an entry: {unread:?}");
    };
    assert_eq!((*at, of.as_str()), (number, event));
    let words = unread.to_string();
    for named in [format!("`{number}`"), format!("`{event}`")] {
        assert!(words.contains(&named), "{words} names no {named}");
    }
    (why.clone(), words)
}

#[test]
fn a_signature_that_fails() {
    runtime().block_on(async {
        let (a, b) = (person(1), person(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.member_key(&member(1), &b, &a);
        let mut args = log.revoke_member_key_args(&member(1), &b.public_key(), &member(1), &a);
        args["signature"] = Value::from(a.sign(NAMESPACE, b"another message\n"));
        assert_eq!(log.push_key(&member(1), "v1.MemberKeyRevoked", args), 3);
        let unread = refusal(&log).await;
        let (why, words) = fault_at(&unread, 3, "v1.MemberKeyRevoked");
        assert!(
            matches!(&why, Fault::Signature { part: Part::Signature, signer, .. } if *signer == member(1)),
            "{why:?}"
        );
        assert!(words.contains("signature") && words.contains("fails"), "{words}");
    });
}

#[test]
fn a_signature_by_another_members_key() {
    runtime().block_on(async {
        let (a, c, k) = (person(1), person(2), person(3));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.first_key(&member(2), &c);
        assert_eq!(log.member_key(&member(2), &k, &a), 3);
        let unread = refusal(&log).await;
        let (why, words) = fault_at(&unread, 3, "v1.MemberKeyRegistered");
        assert!(
            matches!(&why, Fault::Signature { part: Part::Signature, signer, .. } if *signer == member(2)),
            "{why:?}"
        );
        let named = format!("no key that stands for the member `{}` signed it", member(2));
        assert!(words.contains(&named), "{words}");
    });
}

#[test]
fn a_host_removed_by_a_member_with_no_signature() {
    runtime().block_on(async {
        let a = person(1);
        let key = line(&plain(7));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.host_key(&host(1), &key);
        let args = log.revoke_host_key_args(&host(1), &key, &member(1), None);
        assert_eq!(log.push_key(&host(1), "v1.HostKeyRevoked", args), 3);
        let unread = refusal(&log).await;
        let (why, words) = fault_at(&unread, 3, "v1.HostKeyRevoked");
        assert_eq!(why, Fault::Unsigned { by: member(1) });
        assert!(words.contains("unsigned"), "{words}");
    });
}

#[test]
fn a_possession_that_fails() {
    runtime().block_on(async {
        let (a, k, other) = (person(1), person(2), person(3));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        let mut args = log.member_key_args(&member(1), &k, &a);
        let holds = format!("timber-key/1\nholds\n{}\n{}\n", member(1), line(&k));
        args["possession"] = Value::from(other.sign(NAMESPACE, holds.as_bytes()));
        assert_eq!(log.push_key(&member(1), "v1.MemberKeyRegistered", args), 2);
        let unread = refusal(&log).await;
        let (why, words) = fault_at(&unread, 2, "v1.MemberKeyRegistered");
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

/// RFC 8032's first test key, whose private half the RFC publishes.
const RFC_8032_SECRET: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
    0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];

/// The origin that the tests' statements bind.
const ORIGIN: &str = "https://cloud.example";

/// The attach code's digest that the tests' attach statements bind.
const CODE_DIGEST: &str = "sha256:85bd7254a391e33fcc25fb2d7a9a3db401ad257d0f107b2f77a73afb41abd7f9";

/// The OpenSSH line of the Ed25519 key `key`.
fn host_line(key: &SigningKey) -> String {
    let data = KeyData::Ed25519(Ed25519PublicKey(key.verifying_key().to_bytes()));
    line_of(&PublicKey::new(data, ""))
}

/// The `signed` of an attach of the host key `key` at [`ORIGIN`], signed by
/// `signer` under the word `example`, its context built here byte by byte:
/// `example.v1 attach`, then the origin, the code's digest and the key's
/// 32 bytes, each after a NUL byte.
fn attach_signed(key: &SigningKey, signer: &SigningKey) -> Value {
    let mut context = b"example.v1 attach".to_vec();
    for field in [
        ORIGIN.as_bytes(),
        CODE_DIGEST.as_bytes(),
        key.verifying_key().as_bytes(),
    ] {
        context.push(0);
        context.extend_from_slice(field);
    }
    let signature = URL_SAFE_NO_PAD.encode(signer.sign(&context).to_bytes());
    json!({"call": "attach", "origin": ORIGIN, "digest": CODE_DIGEST, "signature": signature})
}

/// The arguments of a `v3.HostKeyRegistered` of `host`'s key `key`, signed
/// as `signed`, after the host's last key event where it has one.
fn signed_host_key(log: &Log, host: &str, key: &SigningKey, signed: Value) -> Value {
    let mut args = json!({
        "host": host,
        "key": host_line(key),
        "code": CODE,
        "by": member(1),
        "signed": signed,
        "at": at("16:00"),
    });
    if log.has_key_events(host) {
        args["previous"] = Value::from(log.last(host));
    }
    args
}

#[test]
fn a_hosts_signed_registration_of_its_key() {
    runtime().block_on(async {
        let k = SigningKey::from_bytes(&RFC_8032_SECRET);
        let mut log = Log::new();
        log.first_key(&member(1), &person(1));
        assert_eq!(log.host_key(&host(1), &host_line(&k)), 2);
        let args = signed_host_key(&log, &host(1), &k, attach_signed(&k, &k));
        assert_eq!(log.push_key(&host(1), "v3.HostKeyRegistered", args), 3);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let keys = ledger
            .keys(&Principal::Host(host(1)), At::Head)
            .unwrap()
            .value;
        let key = PublicKey::from_openssh(&host_line(&k)).unwrap();
        assert_eq!(standing(&keys), [(data(&key), 2)]);
        scene.end().await;
    });
}

#[test]
fn a_statement_signed_by_another_key() {
    runtime().block_on(async {
        let k = SigningKey::from_bytes(&RFC_8032_SECRET);
        let other = SigningKey::from_bytes(&[9; 32]);
        let mut log = Log::new();
        log.first_key(&member(1), &person(1));
        let args = signed_host_key(&log, &host(1), &k, attach_signed(&k, &other));
        assert_eq!(log.push_key(&host(1), "v3.HostKeyRegistered", args), 2);
        let unread = refusal(&log).await;
        let (why, words) = fault_at(&unread, 2, "v3.HostKeyRegistered");
        assert!(matches!(&why, Fault::Statement { .. }), "{why:?}");
        assert!(words.contains("statement"), "{words}");
    });
}
