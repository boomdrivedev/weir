//! The schema's examples of each signed event of a key or a role, as weir
//! builds their messages (ledger-keys, "weir builds each key event's message
//! as the cloud does", and ledger-roles, "Each signed role event is checked
//! as the cloud signs it"): each example that the committed Rust holds is read through
//! its version's check, its message built through the fold's own builder in
//! the domain that the shared definitions name, and each signature and
//! possession verified under the key that it carries, a first key's own
//! signature under the key that its event names.

use serde_json::Value;
use ssh_key::PublicKey;

use super::examples_of;
use crate::events::{v1, Event};
use crate::keys::{
    first_key_message, holds_message, host_revoked_message, machine_registered_message,
    machine_revoked_message, registered_message, revoked_message, KeyEvent,
};
use crate::local::{
    made_message, owner_holds_message, owner_registered_message, owner_revoked_message, DomainEvent,
};
use crate::roles::{granted_message, removed_message, RoleEvent};
use crate::teams::{change_of, Classed};

/// Each digest `sha256:<64 hex>` that `text` names, in its order, each
/// once.
fn digests(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (at, _) in text.match_indices("sha256:") {
        let hex = &text[at + 7..];
        if hex.len() >= 64 && hex[..64].bytes().all(|b| b.is_ascii_hexdigit()) {
            let digest = text[at..at + 71].to_string();
            if !found.contains(&digest) {
                found.push(digest);
            }
        }
    }
    found
}

/// The domains that the shared definitions name, in their order: the
/// account's, then the local domain of an owner with security keys, then that
/// of an owner with plain keys.
fn domains() -> [String; 3] {
    let shared: Value =
        serde_json::from_str(v1::SCHEMA.shared.expect("shared definitions")).expect("a JSON file");
    let mut named = digests(shared["$comment"].as_str().expect("a $comment")).into_iter();
    std::array::from_fn(|_| named.next().expect("three domains"))
}

/// Verifies `signature` over `message` in `namespace` under the key that it
/// carries, naming `what` where it fails.
fn verifies(what: &str, namespace: &str, signature: &str, message: &[u8]) {
    let key = weir_sign::signing_key(signature).unwrap_or_else(|| panic!("{what} names no key"));
    weir_sign::verify(namespace, &key, message, signature)
        .unwrap_or_else(|refusal| panic!("{what} does not verify: {refusal}"));
}

/// Each example of the event `name`, with the words that name it.
fn read(name: &str) -> Vec<(String, Classed)> {
    let examples = examples_of(name);
    assert!(!examples.is_empty(), "{name} has no example");
    examples
        .into_iter()
        .enumerate()
        .map(|(at, example)| {
            let what = format!("{name}'s example {at}");
            let event = Event::read(name, example)
                .unwrap_or_else(|refused| panic!("{what} is refused: {refused}"));
            (what, change_of(event))
        })
        .collect()
}

#[test]
fn the_schemas_examples_of_keys() {
    const KEYS: &str = "timber-key";
    let [account, ..] = domains();
    let account = &account;
    let mut unsigned = 0;
    for name in [
        "v1.FirstKeyRegistered",
        "v1.MemberKeyRegistered",
        "v1.MemberKeyRevoked",
        "v1.HostKeyRevoked",
        "v1.MachineKeyRegistered",
        "v1.MachineKeyRevoked",
    ] {
        for (what, event) in read(name) {
            let Classed::Key(event) = event else {
                panic!("{what} is no key event");
            };
            match event {
                KeyEvent::First(first) => match &first.vouched_by {
                    v1::Voucher::SignIn { .. } => unsigned += 1,
                    v1::Voucher::Passkey { signature, .. } => {
                        let key = PublicKey::from_openssh(&first.key.0)
                            .unwrap_or_else(|error| panic!("{what}'s key does not read: {error}"));
                        let message = first_key_message(account, &first);
                        weir_sign::verify(KEYS, &key, &message, &signature.0)
                            .unwrap_or_else(|refusal| panic!("{what} does not verify: {refusal}"));
                    }
                },
                KeyEvent::MemberRegistered(registered) => {
                    let message = registered_message(account, &registered);
                    verifies(&what, KEYS, &registered.signature.0, &message);
                    let holds = holds_message(&registered);
                    verifies(&what, KEYS, &registered.possession.0, &holds);
                }
                KeyEvent::MemberRevoked(revoked) => {
                    let message = revoked_message(account, &revoked);
                    verifies(&what, KEYS, &revoked.signature.0, &message);
                }
                KeyEvent::HostRevoked(revoked) => {
                    let message = host_revoked_message(account, &revoked);
                    verifies(&what, KEYS, &revoked.removed_by.signature.0, &message);
                }
                KeyEvent::MachineRegistered(registered) => {
                    // A local domain's owner is named by the domain's digest.
                    let domain = if registered.by.0.starts_with("mbr-") {
                        account
                    } else {
                        &registered.by.0
                    };
                    let message = machine_registered_message(domain, &registered);
                    verifies(&what, KEYS, &registered.signature.0, &message);
                }
                KeyEvent::MachineRevoked(revoked) => {
                    let message = machine_revoked_message(account, &revoked);
                    verifies(&what, KEYS, &revoked.signature.0, &message);
                }
                other => panic!("{what} is not of its kind: {other:?}"),
            }
        }
    }
    assert_eq!(unsigned, 2, "the first keys that a sign-in vouches for");
}

#[test]
fn the_schemas_examples_of_roles() {
    const GRANTS: &str = "timber-grant";
    let [account, ..] = domains();
    let mut unsigned = 0;
    for name in ["v1.RoleGranted", "v1.RoleRemoved"] {
        for (what, event) in read(name) {
            match event {
                Classed::Role(RoleEvent::Granted(granted)) => match &granted.given_by {
                    v1::Giver::Membership { .. } => unsigned += 1,
                    v1::Giver::Member {
                        member,
                        previous,
                        signature,
                    } => {
                        let message = granted_message(
                            &account,
                            &granted.member.0,
                            &granted.role.0,
                            previous.as_deref(),
                            &member.0,
                        );
                        verifies(&what, GRANTS, &signature.0, &message);
                    }
                },
                Classed::Role(RoleEvent::Removed(removed)) => {
                    let message = removed_message(&account, &removed);
                    verifies(&what, GRANTS, &removed.signature.0, &message);
                }
                other => panic!("{what} is no role event: {other:?}"),
            }
        }
    }
    assert_eq!(unsigned, 2, "the roles that a membership gives");
}

/// Each example of a local domain's events, in the domain of the owner whose
/// key it is: a security key's or a plain key's.
#[test]
fn the_schemas_examples_of_a_local_domain() {
    const KEYS: &str = "timber-key";
    let [_, touched, plain] = domains();
    let domain_of = |key: &v1::PersonKey| {
        if key.0.starts_with("ssh-ed25519 ") {
            &plain
        } else {
            &touched
        }
    };
    for name in [
        "v1.LocalDomainMade",
        "v1.LocalOwnerKeyRegistered",
        "v1.LocalOwnerKeyRevoked",
    ] {
        for (what, event) in read(name) {
            let Classed::Domain(event) = event else {
                panic!("{what} is no event of a local domain");
            };
            match event {
                DomainEvent::Made(made) => {
                    verifies(&what, KEYS, &made.signature.0, &made_message(&made));
                }
                DomainEvent::Registered(further) => {
                    let domain = domain_of(&further.key);
                    let message = owner_registered_message(domain, &further);
                    verifies(&what, KEYS, &further.signature.0, &message);
                    let holds = owner_holds_message(domain, &further.key.0);
                    verifies(&what, KEYS, &further.possession.0, &holds);
                }
                DomainEvent::Revoked(revoked) => {
                    let message = owner_revoked_message(domain_of(&revoked.key), &revoked);
                    verifies(&what, KEYS, &revoked.signature.0, &message);
                }
            }
        }
    }
}
