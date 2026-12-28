//! A log of two writers. A reader has one position for each writer, so a
//! delivery of one writer that settles before a confirmed one of the other
//! stays pending; and a key that both recorded is confirmed alone
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
//! a-delivery-is-recorded-once-per-key-and-never-changes,
//! a-prune-keeps-each-readers-position-and-the-logs-last-number).

use super::by;
use crate::{
    confirm, deliver, pending, prune, read_after, Confirmed, Delivered, Delivery, Event, Key,
    Message, Numbered, Pending, Position, Reader, Span, Time,
};

const AT: &str = "2026-11-08T10:02:00-05:00";
const CONFIRMED: &str = "2026-11-08T10:40:12-05:00";
const NOW: &str = "2026-11-08T12:00:00-05:00";

/// A delivery to `planner` under `key`.
fn delivery(key: &str) -> Event {
    Delivery::new(
        Key::parse(key).unwrap(),
        Message::parse("the change is written.").unwrap(),
        vec![Reader::parse("planner").unwrap()],
        Time::parse(AT, "at").unwrap(),
        Span::seconds(604800).unwrap(),
    )
    .unwrap()
    .into()
}

/// What `planner`'s confirmation of `key` adds to `events`.
fn confirming(events: &[Numbered], key: &str) -> Vec<Event> {
    match confirm(events, key, "planner", CONFIRMED).unwrap() {
        Confirmed::Add(add) => add,
        passed => panic!("{passed:?}"),
    }
}

/// `events` with `add` of the writer `local` after them.
fn commit(events: &mut Vec<Numbered>, add: Vec<Event>) {
    for event in add {
        let next = events.last().map_or(1, |last| last.number.get() + 1);
        events.push(by("local", next, event));
    }
}

fn asked(events: &[Numbered]) -> Pending {
    pending(events, NOW).unwrap()
}

/// The key and the number of each delivery pending for `planner`.
fn waiting(pending: &Pending) -> Vec<(&str, u64)> {
    pending
        .readers
        .iter()
        .flat_map(|reader| &reader.deliveries)
        .map(|waiting| (waiting.delivery.key().as_str(), waiting.number.get()))
        .collect()
}

fn done(pending: &Pending) -> Vec<&str> {
    pending.done.iter().map(Key::as_str).collect()
}

/// The writer, the number and the key of `position`.
fn said(position: &Position) -> (&str, u64, &str) {
    (
        position.writer.as_str(),
        position.number.get(),
        position.key.as_str(),
    )
}

fn positions(pending: &Pending) -> Vec<(&str, u64, &str)> {
    pending.positions.iter().map(said).collect()
}

#[test]
fn another_writers_delivery_before_a_confirmed_one() {
    let mut local = vec![by("local", 1, delivery("mine"))];
    let add = confirming(&local, "mine");
    commit(&mut local, add);
    assert!(waiting(&asked(&local)).is_empty());

    // The lead's outcome settles first, and the local events after it.
    let mut events = vec![by("lead", 1, delivery("outcome"))];
    commit(
        &mut events,
        local.into_iter().map(|numbered| numbered.event).collect(),
    );
    let before = asked(&events);
    assert_eq!(waiting(&before), [("outcome", 1)]);
    assert_eq!(before.readers[0].deliveries[0].writer, "lead");
    assert_eq!(done(&before), ["mine"]);
    assert_eq!(positions(&before), [("local", 2, "mine")]);

    let add = confirming(&events, "outcome");
    commit(&mut events, add);
    let after = asked(&events);
    assert!(waiting(&after).is_empty(), "{after:?}");
    assert_eq!(done(&after), ["outcome", "mine"]);
    assert_eq!(
        positions(&after),
        [("local", 2, "mine"), ("lead", 1, "outcome")],
        "one for each writer, in the order added"
    );
}

#[test]
fn a_key_that_two_writers_recorded() {
    let mut events = vec![
        by("lead", 1, delivery("early")),
        by("lead", 2, delivery("both")),
        by("local", 3, delivery("mine")),
        by("local", 4, delivery("both")),
    ];
    let add = confirming(&events, "both");
    commit(&mut events, add);
    let gave = asked(&events);
    assert_eq!(waiting(&gave), [("early", 1), ("mine", 3)]);
    assert_eq!(done(&gave), ["both"]);
    assert!(gave.positions.is_empty(), "it moves no position: {gave:?}");

    match confirm(&events, "both", "planner", NOW).unwrap() {
        Confirmed::AlreadyConfirmed(at) => {
            assert_eq!(said(&at), ("lead", 2, "both"));
            assert_eq!(at.at, Time::parse(CONFIRMED, "at").unwrap());
        }
        again => panic!("{again:?}"),
    }
    match deliver(&events, "both", "planner", "notice", NOW, true).unwrap() {
        Delivered::AlreadyConfirmed(at) => assert_eq!(said(&at), ("lead", 2, "both")),
        again => panic!("{again:?}"),
    }
    assert_eq!(prune(&events, &["both"]).unwrap().len(), 1);
    assert_eq!(prune(&events, &["early"]).unwrap_err().field, "keys");
}

#[test]
fn a_second_writer_after_the_confirmation() {
    let mut events = vec![
        by("local", 1, delivery("early")),
        by("local", 2, delivery("both")),
    ];
    let add = confirming(&events, "both");
    commit(&mut events, add);
    let before = asked(&events);
    assert_eq!(positions(&before), [("local", 2, "both")]);
    assert_eq!(done(&before), ["early", "both"]);
    events.push(by("lead", 9, delivery("both")));
    assert_eq!(asked(&events), before, "no position moves back");
}

/// A rebase can put the lead's record of a key before the local one that was
/// confirmed. The log no longer says which of the two the reader read, so the
/// confirmation takes that key alone.
#[test]
fn a_second_writer_put_before_the_confirmed_record() {
    let mut local = vec![
        by("local", 1, delivery("own")),
        by("local", 2, delivery("early")),
        by("local", 3, delivery("both")),
    ];
    for key in ["own", "both"] {
        let add = confirming(&local, key);
        commit(&mut local, add);
    }
    let before = asked(&local);
    assert!(waiting(&before).is_empty(), "{before:?}");
    assert_eq!(positions(&before), [("local", 3, "both")]);

    let mut events = vec![by("lead", 1, delivery("both"))];
    commit(
        &mut events,
        local.into_iter().map(|numbered| numbered.event).collect(),
    );
    let after = asked(&events);
    assert_eq!(waiting(&after), [("early", 3)]);
    assert_eq!(after.readers[0].deliveries[0].writer, "local");
    assert_eq!(done(&after), ["both", "own"]);
    assert_eq!(positions(&after), [("local", 2, "own")]);
}

#[test]
fn a_prune_while_another_writers_delivery_is_pending() {
    let mut events = vec![
        by("lead", 1, delivery("outcome")),
        by("local", 2, delivery("mine")),
    ];
    let add = confirming(&events, "mine");
    commit(&mut events, add);
    let pruned = prune(&events, &["mine"]).unwrap();
    assert_eq!(pruned.len(), 1);
    assert_eq!(
        (pruned[0].key.as_str(), pruned[0].number.get()),
        ("mine", 2)
    );
    let refused = prune(&events, &["mine", "outcome"]).unwrap_err();
    assert_eq!(refused.field, "keys");
    assert!(refused.reason.contains("`outcome`"), "{refused}");
    assert!(refused.reason.contains("`planner`"), "{refused}");
    assert_eq!(waiting(&asked(&events)), [("outcome", 1)]);
}

#[test]
fn a_read_after_a_number_over_two_writers() {
    let events = [
        by("lead", 1, delivery("outcome")),
        by("local", 2, delivery("mine")),
        by("lead", 3, delivery("later")),
    ];
    let read = read_after(&events, 1, Some("planner")).unwrap();
    let given: Vec<(&str, u64)> = read
        .deliveries
        .iter()
        .map(|numbered| (numbered.writer.as_str(), numbered.number.get()))
        .collect();
    assert_eq!(given, [("local", 2), ("lead", 3)]);
    assert_eq!(read.last, 3);
}
