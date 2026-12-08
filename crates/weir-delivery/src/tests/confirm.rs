//! `confirm` returns the confirmation to commit, naming its delivery by key
//! and holding no number, moves a reader's position forward only, and
//! refuses a key or a reader the events do not hold
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
//! a-deliverys-records-name-four-formats,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown,
//! an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).

use super::commit;
use crate::{confirm, pending, record, Confirmed, Event, Numbered, Recorded};

const KEY: &str = "place/7f3a/end/2";
const AT: &str = "2026-11-08T10:02:00-05:00";
const CONFIRMED_AT: &str = "2026-11-08T10:40:12-05:00";

/// `events` with a delivery for `readers` under `key` committed, recorded
/// at `AT` and expiring a day on.
fn with(mut events: Vec<Numbered>, key: &str, readers: &[&str]) -> Vec<Numbered> {
    match record(&events, key, "construct ended.", readers, AT, 86400).unwrap() {
        Recorded::Add(delivery) => commit(&mut events, [delivery.into()]),
        held => panic!("{held:?}"),
    }
    events
}

/// A delivery for `readers` under `KEY`, numbered 1.
fn recorded(readers: &[&str]) -> Vec<Numbered> {
    with(Vec::new(), KEY, readers)
}

fn added(confirmed: Confirmed) -> Vec<Event> {
    match confirmed {
        Confirmed::Add(events) => events,
        passed => panic!("{passed:?}"),
    }
}

#[test]
fn a_reader_confirms_by_its_key() {
    let mut events = with(
        recorded(&["reviewer"]),
        "place/7f3a/end/3",
        &["planner", "reviewer"],
    );
    let add = added(confirm(&events, "place/7f3a/end/3", "planner", CONFIRMED_AT).unwrap());
    let [Event::Confirmation(confirmation), Event::Known(known)] = add.as_slice() else {
        panic!("{add:?}");
    };
    assert_eq!(add[0].format(), "weir-confirmation/3");
    assert_eq!(
        (
            confirmation.key.as_str(),
            confirmation.reader.as_str(),
            confirmation.at.as_str()
        ),
        ("place/7f3a/end/3", "planner", CONFIRMED_AT)
    );
    assert_eq!(
        (known.reader.as_str(), known.known_at.as_str()),
        ("planner", CONFIRMED_AT)
    );
    let before = events.clone();
    commit(&mut events, add.clone());
    let pending = pending(&events, CONFIRMED_AT).unwrap();
    let positions: Vec<(&str, u64)> = pending
        .positions
        .iter()
        .map(|position| (position.reader.as_str(), position.number.get()))
        .collect();
    assert_eq!(positions, [("planner", 2)], "`planner`'s position at 2");
    let mut known_before = before;
    commit(&mut known_before, [add[1].clone()]);
    let again = added(confirm(&known_before, KEY, "reviewer", CONFIRMED_AT).unwrap());
    assert_eq!(again.len(), 2, "`reviewer` is not yet known");
    let add = added(confirm(&known_before, "place/7f3a/end/3", "planner", CONFIRMED_AT).unwrap());
    assert!(
        matches!(add.as_slice(), [Event::Confirmation(_)]),
        "a name known adds no weir-known/1: {add:?}"
    );
}

#[test]
fn a_confirmation_at_or_before_the_position() {
    let mut events = with(recorded(&["planner"]), "place/7f3a/end/3", &["planner"]);
    let moved_at = "2026-11-08T11:00:00-05:00";
    let add = added(confirm(&events, "place/7f3a/end/3", "planner", moved_at).unwrap());
    commit(&mut events, add);
    for key in [KEY, "place/7f3a/end/3"] {
        let Confirmed::AlreadyConfirmed(position) =
            confirm(&events, key, "planner", "2026-11-09T08:00:00-05:00").unwrap()
        else {
            panic!("the position lies at or past `{key}`");
        };
        assert_eq!(
            (
                position.reader.as_str(),
                position.number.get(),
                position.key.as_str(),
                position.at.as_str()
            ),
            ("planner", 2, "place/7f3a/end/3", moved_at),
            "where the position is, by `{key}`"
        );
    }
}

#[test]
fn a_confirmation_of_a_key_no_delivery_is_under() {
    let events = recorded(&["planner"]);
    let refused = confirm(&events, "place/0000/end/1", "planner", CONFIRMED_AT).unwrap_err();
    assert_eq!(refused.field, "key");
    assert!(refused.reason.contains("place/0000/end/1"), "{refused}");
}

#[test]
fn a_confirmation_by_a_reader_not_named() {
    let events = recorded(&["planner"]);
    let refused = confirm(&events, KEY, "stranger", CONFIRMED_AT).unwrap_err();
    assert_eq!(refused.field, "reader");
    assert!(refused.reason.contains("stranger"), "{refused}");
    let out_of_shape = confirm(&events, KEY, "planner", "2026-11-08T10:40:12").unwrap_err();
    assert_eq!(out_of_shape.field, "at");
}

#[test]
fn an_expired_delivery_confirmed() {
    let mut events = recorded(&["planner"]);
    let late = "2026-11-12T09:00:00-05:00";
    assert!(pending(&events, late).unwrap().readers[0].deliveries[0].expired);
    let add = added(confirm(&events, KEY, "planner", late).unwrap());
    commit(&mut events, add);
    let pending = pending(&events, late).unwrap();
    assert!(pending.readers.is_empty(), "{pending:?}");
    assert_eq!(pending.done.len(), 1);
}
