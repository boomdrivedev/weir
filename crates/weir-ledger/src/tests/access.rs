//! The entries of a drive's access: the message that each one's signer signs,
//! held to the text that the cloud's own test holds, and the entries that the
//! read passes over (ledger-drive-access).

use serde_json::{json, Value};

use super::examples_of;
use super::keys::{fault_at, refusal};
use super::log::{message, person, Log, GRANTS};
use super::{member, runtime, team};
use crate::access::{granted_message, removed_message, AccessEvent};
use crate::events::Event;
use crate::teams::{change_of, Classed};
use crate::{AccessFault, Fault, Part, PassedOver, Principal};

const GRANTED: &str = "v1.DriveAccessGranted";
const REMOVED: &str = "v1.DriveAccessRemoved";

/// The domain of the schema's examples.
const DOMAIN: &str = "sha256:b79633cacba3e9fba12465963784d2b9013a8d95c14ab79dc3334b3b556ba6ef";
/// The drive of the schema's examples.
const DRIVE: &str = "0bc8f58a-dcdf-80a9-974d-71196d4a35ed";
/// The owner who signs each of them.
const OWNER: &str = "mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b";
/// The key that signs each of them.
const KEY: &str = "sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAINc/DkMYC3AZHDZAETDXRrpkFWthmeBzwsGaD1YzhzfdAAAABHNzaDo=";

/// What the messages of the schema's examples hold beside the domain, the
/// drive and the owner, in the order of the drive's chain, as the cloud's test
/// commits them: the entry's kind, whom it names by their kind and their id,
/// and the lines between the id and the signer.
const EXAMPLES: [(&str, &str, &str, &[&str]); 5] = [
    (
        "drive-access-granted",
        "team",
        "team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304",
        &["member", ""],
    ),
    (
        "drive-access-granted",
        "member",
        "mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8",
        &[
            "operator",
            "sha256:17dfebbb0589191e2592d37b80004679cd0aed4f710d35fadc3a697537abc21f",
        ],
    ),
    (
        "drive-access-granted",
        "member",
        "mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8",
        &[
            "reviewer",
            "sha256:9e75d6f970c8536cd76ac3a57b45eb1ad08614183dcb7ffd18a0b1aa374c4b0f",
        ],
    ),
    (
        "drive-access-granted",
        "guest",
        "mbr-f83b23a4-eee4-4621-ba89-9819b47b7611",
        &[
            "viewer",
            "sha256:7aa915bb0b7fd44647ec8579d62808c8935dcd043bf78307340e3abf1a15630a",
        ],
    ),
    (
        "drive-access-removed",
        "team",
        "team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304",
        &["sha256:a5609fe3d965b6a26242e345e0f6cc5142c15251878d92dd07df40b4901eaba7"],
    ),
];

/// The lines of an example's message with the first line `version` and the
/// line of the kind `is`, or with no such line.
fn text(version: &str, is: Option<&str>, example: usize) -> Vec<u8> {
    let (kind, _, id, rest) = EXAMPLES[example];
    let mut lines = vec![version, kind, DOMAIN, DRIVE];
    lines.extend(is);
    lines.push(id);
    lines.extend(rest);
    lines.push(OWNER);
    message(&lines)
}

/// Each example of the two events, in the order of the drive's chain, as the
/// message that weir builds of it and its signature.
fn built() -> Vec<(Vec<u8>, String)> {
    [GRANTED, REMOVED]
        .into_iter()
        .flat_map(|name| {
            examples_of(name).into_iter().map(move |example| {
                let event = Event::read(name, example)
                    .unwrap_or_else(|refused| panic!("{name}'s example is refused: {refused}"));
                match change_of(event) {
                    Classed::Access(AccessEvent::Granted(granted)) => {
                        (granted_message(DOMAIN, &granted), granted.signature.0)
                    }
                    Classed::Access(AccessEvent::Removed(removed)) => {
                        (removed_message(DOMAIN, &removed), removed.signature.0)
                    }
                    other => panic!("{name}'s example is no drive's access: {other:?}"),
                }
            })
        })
        .collect()
}

#[test]
fn the_messages_of_the_examples() {
    let key = ssh_key::PublicKey::from_openssh(KEY).unwrap();
    let built = built();
    assert_eq!(built.len(), EXAMPLES.len());
    for (at, (message, signature)) in built.iter().enumerate() {
        let is = EXAMPLES[at].1;
        assert_eq!(
            String::from_utf8_lossy(message),
            String::from_utf8_lossy(&text("timber-grant/2", Some(is), at)),
            "example {at}"
        );
        weir_sign::verify(GRANTS, &key, message, signature)
            .unwrap_or_else(|refusal| panic!("example {at} does not verify: {refusal}"));
    }
}

#[test]
fn another_message_under_an_examples_signature() {
    let key = ssh_key::PublicKey::from_openssh(KEY).unwrap();
    for (at, (_, signature)) in built().iter().enumerate() {
        let is = EXAMPLES[at].1;
        let another = if is == "guest" { "member" } else { "guest" };
        for message in [
            text("timber-grant/1", None, at),
            text("timber-grant/2", None, at),
            text("timber-grant/1", Some(is), at),
            text("timber-grant/2", Some(another), at),
        ] {
            assert!(
                weir_sign::verify(GRANTS, &key, &message, signature).is_err(),
                "example {at} verifies over {}",
                String::from_utf8_lossy(&message)
            );
        }
    }
}

/// `n` named as a member.
fn as_member(n: u32) -> Value {
    json!({"is": "member", "member": member(n)})
}

/// `n` named as a guest.
fn as_guest(n: u32) -> Value {
    json!({"is": "guest", "member": member(n)})
}

/// A ledger of the owner `m1`'s first key and role, and of `m2`'s role
/// `member`, in four entries with the start of the drive.
fn ledger() -> Log {
    let (a, m1) = (person(1), member(1));
    let mut log = Log::new();
    log.first_key(&m1, &a);
    log.role(
        &m1,
        "owner",
        json!({"is": "membership", "signedIn": super::at("07:00")}),
    );
    log.grant(&member(2), "member", &m1, &a);
    assert_eq!(log.nothing(), 4);
    log
}

/// What the read of `log` passes over. It reads every entry, and `m1`'s key
/// stands at its head.
async fn passed_over(log: &Log) -> Vec<PassedOver> {
    let scene = log.taken().await;
    let ledger = scene.ledger();
    assert_eq!((ledger.head().size, ledger.stop()), (log.len(), None));
    let principal = Principal::Member(member(1));
    let keys = ledger.keys(&principal, crate::At::Head).unwrap().value;
    assert_eq!(keys.len(), 1);
    let passed = ledger.passed_over().to_vec();
    scene.end().await;
    passed
}

/// The entry `entry` of `event`, passed over for `why`.
fn passed(entry: u64, event: &str, why: AccessFault) -> PassedOver {
    PassedOver {
        entry,
        event: event.to_string(),
        why,
    }
}

#[test]
fn entries_that_name_each_as_what_they_are() {
    runtime().block_on(async {
        let (a, m1) = (person(1), member(1));
        let mut log = ledger();
        for to in [
            as_member(2),
            as_guest(3),
            json!({"is": "team", "team": team(1)}),
        ] {
            log.access(&to, Some("viewer"), &m1, &a);
            log.access(&to, None, &m1, &a);
        }
        assert_eq!(passed_over(&log).await, []);
    });
}

#[test]
fn a_member_who_holds_no_role() {
    runtime().block_on(async {
        let (a, m1, m2) = (person(1), member(1), member(2));
        let mut log = ledger();
        // One who never had a role, and one whose role was removed: the grant
        // and the removal alike.
        log.access(&as_member(3), Some("viewer"), &m1, &a);
        log.access(&as_member(2), Some("viewer"), &m1, &a);
        log.remove_role(&m2, "member", &m1, &a);
        log.access(&as_member(2), Some("viewer"), &m1, &a);
        log.access(&as_member(2), None, &m1, &a);
        // A role given again.
        log.grant(&m2, "member", &m1, &a);
        log.access(&as_member(2), Some("viewer"), &m1, &a);
        let no_role = |n| AccessFault::NoRole { member: member(n) };
        let found = passed_over(&log).await;
        assert_eq!(
            found,
            [
                passed(5, GRANTED, no_role(3)),
                passed(8, GRANTED, no_role(2)),
                passed(9, REMOVED, no_role(2)),
            ]
        );
        assert_eq!(
            found[1].to_string(),
            format!("entry 8, `{GRANTED}`, counts for nothing: its member `{m2}` holds no role in the ledger")
        );
    });
}

#[test]
fn a_guest_who_holds_a_role() {
    runtime().block_on(async {
        let (a, m1, m2) = (person(1), member(1), member(2));
        let mut log = ledger();
        log.access(&as_guest(2), Some("viewer"), &m1, &a);
        log.access(&as_guest(2), None, &m1, &a);
        // Once their role is removed, the owner names them a guest on purpose.
        log.remove_role(&m2, "member", &m1, &a);
        log.access(&as_guest(2), Some("viewer"), &m1, &a);
        let has_role = || AccessFault::HasRole { member: m2.clone() };
        let found = passed_over(&log).await;
        assert_eq!(
            found,
            [
                passed(5, GRANTED, has_role()),
                passed(6, REMOVED, has_role()),
            ]
        );
        assert!(found[0].to_string().contains("so they are no guest"));
    });
}

#[test]
fn a_grant_signed_for_a_member_and_written_for_a_guest() {
    runtime().block_on(async {
        let (a, m1, m2) = (person(1), member(1), member(2));
        let mut log = ledger();
        let mut args = log.access_args(&as_member(2), Some("viewer"), &m1, &a);
        log.remove_role(&m2, "member", &m1, &a);
        args["to"] = as_guest(2);
        log.push(GRANTED, args);
        // Signed by a key that stands for nobody.
        log.access(&as_guest(3), Some("viewer"), &m1, &person(9));
        let found = passed_over(&log).await;
        let entries: Vec<u64> = found.iter().map(|passed| passed.entry).collect();
        assert_eq!(entries, [6, 7]);
        for passed in found {
            assert!(
                matches!(
                    &passed.why,
                    AccessFault::Signature(Fault::Signature { part: Part::Signature, signer, .. })
                        if *signer == m1
                ),
                "{passed:?}"
            );
        }
    });
}

#[test]
fn a_receiver_that_is_a_bare_id() {
    runtime().block_on(async {
        let (a, m1) = (person(1), member(1));
        for to in [json!(member(2)), json!(team(1))] {
            let mut log = ledger();
            let mut args = log.access_args(&as_member(2), Some("viewer"), &m1, &a);
            args["to"] = to;
            let number = i64::try_from(log.push(GRANTED, args)).unwrap();
            let (why, _) = fault_at(&refusal(&log).await, number, GRANTED);
            assert!(matches!(why, Fault::Refused(_)), "{why:?}");
        }
    });
}
