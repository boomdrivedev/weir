//! A member's key events of versions 1 and 4, read in one form
//! (ledger-keys, "weir builds each key event's message as the cloud does"
//! and "Each principal's key events form its chain").

use serde_json::{json, Value};

use super::keys::{data, m, standing};
use super::log::{person, plain, Log, CREDENTIAL};
use super::{member, runtime};
use crate::events::Event;
use crate::keys::{holds_message, registered_message, revoked_message, KeyEvent};
use crate::teams::{change_of, Classed};
use crate::At;

/// The key event `name` of `args`, as the read classes it.
fn key_event(name: &str, args: &Value) -> KeyEvent {
    let event = Event::read(name, args.clone())
        .unwrap_or_else(|refused| panic!("{name} is refused: {refused}"));
    match change_of(event) {
        Classed::Key(event) => event,
        other => panic!("{name} is no key event: {other:?}"),
    }
}

#[test]
fn one_message_for_both_versions() {
    let (a, b) = (person(1), person(2));
    let mut log = Log::new();
    log.first_key(&member(1), &a);
    let domain = log.domain();
    let mut args = log.member_key_args(&member(1), &b, &a);
    args["credential"] = json!(CREDENTIAL);
    let registered = |name: &str| match key_event(name, &args) {
        KeyEvent::MemberRegistered(event) => {
            (registered_message(&domain, &event), holds_message(&event))
        }
        other => panic!("{name} registers no member's key: {other:?}"),
    };
    assert_eq!(
        registered("v1.MemberKeyRegistered"),
        registered("v4.MemberKeyRegistered")
    );
    let args = log.revoke_member_key_args(&member(1), &a.public_key(), &member(1), &a);
    let revoked = |name: &str| match key_event(name, &args) {
        KeyEvent::MemberRevoked(event) => revoked_message(&domain, &event),
        other => panic!("{name} revokes no member's key: {other:?}"),
    };
    assert_eq!(
        revoked("v1.MemberKeyRevoked"),
        revoked("v4.MemberKeyRevoked")
    );
}

#[test]
fn a_chain_over_two_versions() {
    runtime().block_on(async {
        let (a, b) = (person(1), person(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        assert_eq!(log.member_key_v4(&member(1), &b, &a), 2);
        assert_eq!(log.revoke_member_key(&member(1), &a, &b), 3);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let (a, b) = (data(&a.public_key()), data(&b.public_key()));
        let before = ledger.keys(&m(1), At::Entry(3)).unwrap().value;
        assert_eq!(standing(&before), [(a, 1), (b.clone(), 2)]);
        let head = ledger.keys(&m(1), At::Head).unwrap();
        assert_eq!(standing(&head.value), [(b, 2)]);
        assert_eq!(head.stale, None);
        scene.end().await;
    });
}

/// The version 4 forms take a plain key, whose line version 1's refuse.
#[test]
fn a_plain_key_is_of_version_4_alone() {
    let (a, p) = (person(1), plain(2));
    let mut log = Log::new();
    log.first_key(&member(1), &a);
    let args = log.member_key_args(&member(1), &p, &a);
    key_event("v4.MemberKeyRegistered", &args);
    assert!(Event::read("v1.MemberKeyRegistered", args).is_err());
}
