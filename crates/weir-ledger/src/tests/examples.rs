//! The schema's examples of each signed key event, as weir builds their
//! messages (ledger-keys, "weir builds each key event's message as the
//! cloud does"): each example of the pinned copy is read through its
//! version's check, its message built through the fold's own builder in
//! the domain that its version's shared definitions name, and each
//! signature and possession verified under the key that it carries, a
//! signed first key's under the key that its event names.

use std::path::Path;

use serde_json::Value;
use ssh_key::PublicKey;

use super::ledger_folder;
use crate::events::Event;
use crate::keys::{
    first_key_message, holds_message, host_revoked_message, machine_registered_message,
    machine_revoked_message, registered_message, revoked_message, KeyEvent,
};
use crate::local::{
    made_message, owner_holds_message, owner_registered_message, owner_revoked_message, DomainEvent,
};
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

/// The JSON of `file` in the pinned copy's `stores/ledger`.
fn read(folder: &Path, file: &str) -> Value {
    let text = std::fs::read_to_string(folder.join(file)).expect("the pinned copy's file");
    serde_json::from_str(&text).expect("a JSON file")
}

/// The domains that the shared definitions of `version` name, in their
/// order: the account's alone in version 1, the account's and then a local
/// domain's in version 2, and a local domain's and then the account's in
/// version 4.
fn domains(folder: &Path, version: u32) -> Vec<String> {
    let shared = read(folder, &format!("v{version}/shared.schema.json"));
    digests(shared["$comment"].as_str().expect("a $comment"))
}

/// Verifies `signature` over `message` in `timber-key` under the key that
/// it carries, naming `what` where it fails.
fn verifies(what: &str, signature: &str, message: &[u8]) {
    let key = weir_sign::signing_key(signature).unwrap_or_else(|| panic!("{what} names no key"));
    weir_sign::verify("timber-key", &key, message, signature)
        .unwrap_or_else(|refusal| panic!("{what} does not verify: {refusal}"));
}

#[test]
fn the_schemas_examples() {
    let folder = ledger_folder();
    let first = domains(&folder, 1);
    let second = domains(&folder, 2);
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(second.len(), 2, "{second:?}");
    assert_eq!(second[0], first[0], "version 2's account is version 1's");
    let fourth = domains(&folder, 4);
    assert_eq!(fourth.len(), 2, "{fourth:?}");
    assert_eq!(fourth[1], first[0], "version 4's account is version 1's");
    let (account, local) = (&first[0], &second[1]);
    let mut checked = 0;
    for name in [
        "v1.MemberKeyRegistered",
        "v1.MemberKeyRevoked",
        "v1.HostKeyRevoked",
        "v2.MachineKeyRegistered",
        "v2.MachineKeyRevoked",
        "v4.FirstKeySigned",
    ] {
        let (version, file) = name.split_once('.').unwrap();
        let schema = read(&folder, &format!("{version}/{file}.schema.json"));
        let examples = schema["examples"].as_array().expect("examples");
        assert!(!examples.is_empty(), "{name} has no example");
        for (at, example) in examples.iter().enumerate() {
            let what = format!("{name}'s example {at}");
            let event = Event::read(name, example.clone())
                .unwrap_or_else(|refused| panic!("{what} is refused: {refused}"));
            let Classed::Key(event) = change_of(event) else {
                panic!("{what} is no key event");
            };
            match event {
                KeyEvent::FirstSigned(first) => {
                    let key = PublicKey::from_openssh(&first.key.0)
                        .unwrap_or_else(|error| panic!("{what}'s key does not read: {error}"));
                    weir_sign::verify(
                        "timber-key",
                        &key,
                        &first_key_message(account, &first),
                        &first.signature.0,
                    )
                    .unwrap_or_else(|refusal| panic!("{what} does not verify: {refusal}"));
                }
                KeyEvent::MemberRegistered(registered) => {
                    verifies(
                        &format!("{what}'s signature"),
                        &registered.signature,
                        &registered_message(account, &registered),
                    );
                    verifies(
                        &format!("{what}'s possession"),
                        &registered.possession,
                        &holds_message(&registered),
                    );
                }
                KeyEvent::MemberRevoked(revoked) => verifies(
                    &what,
                    &revoked.signature,
                    &revoked_message(account, &revoked),
                ),
                KeyEvent::HostRevoked(revoked) => {
                    let Some(signature) = &revoked.signature else {
                        assert!(revoked.by.0.starts_with("test-drives:"), "{what}");
                        continue;
                    };
                    verifies(
                        &what,
                        &signature.0,
                        &host_revoked_message(account, &revoked),
                    );
                }
                KeyEvent::MachineRegistered(registered) => {
                    let domain = if registered.by.0.starts_with("mbr-") {
                        account
                    } else {
                        local
                    };
                    verifies(
                        &what,
                        &registered.signature.0,
                        &machine_registered_message(domain, &registered),
                    );
                }
                KeyEvent::MachineRevoked(revoked) => verifies(
                    &what,
                    &revoked.signature.0,
                    &machine_revoked_message(account, &revoked),
                ),
                other => panic!("{what} is not of its kind: {other:?}"),
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 10, "each signed example");
}

/// Each example of a local domain's events, of version 2 and of version 4,
/// in the local domain that its version's shared definitions name.
#[test]
fn the_schemas_examples_of_a_local_domain() {
    let folder = ledger_folder();
    let second = domains(&folder, 2).remove(1);
    let fourth = domains(&folder, 4).remove(0);
    for (version, domain) in [("v2", second), ("v4", fourth)] {
        for file in [
            "LocalDomainMade",
            "LocalOwnerKeyRegistered",
            "LocalOwnerKeyRevoked",
        ] {
            let name = format!("{version}.{file}");
            let schema = read(&folder, &format!("{version}/{file}.schema.json"));
            let examples = schema["examples"].as_array().expect("examples");
            assert!(!examples.is_empty(), "{name} has no example");
            for example in examples {
                let event = Event::read(&name, example.clone())
                    .unwrap_or_else(|refused| panic!("{name}'s example is refused: {refused}"));
                let Classed::Domain(event) = change_of(event) else {
                    panic!("{name} is no event of a local domain");
                };
                match event {
                    DomainEvent::Made(made) => {
                        verifies(&name, &made.signature, &made_message(&made));
                    }
                    DomainEvent::Registered(further) => {
                        let signed = &further.signed;
                        let message = owner_registered_message(&domain, signed);
                        verifies(&name, &signed.signature, &message);
                        let holds = owner_holds_message(&domain, &signed.key);
                        verifies(&name, &further.possession, &holds);
                    }
                    DomainEvent::Revoked(signed) => {
                        let message = owner_revoked_message(&domain, &signed);
                        verifies(&name, &signed.signature, &message);
                    }
                }
            }
        }
    }
}
