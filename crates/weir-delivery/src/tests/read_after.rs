//! `read_after` gives a reader with storage of its own the deliveries after
//! its position, each at its store's number, and the last number
//! (a-reader-with-storage-reads-the-log-after-its-position-through-read-after,
//! a-reader-keeps-its-own-position).

use super::{at as numbered_at, commit};
use crate::{read_after, record, Known, Numbered, ReadAfter, Reader, Recorded, Time};

const AT: &str = "2026-11-08T10:02:00-05:00";

/// Deliveries numbered 1 and 3 for `planner` and 2 for `reviewer`.
fn log() -> Vec<Numbered> {
    let mut events = Vec::new();
    for (key, reader) in [("a", "planner"), ("b", "reviewer"), ("c", "planner")] {
        match record(&events, key, "m", &[reader], AT, 604800).unwrap() {
            Recorded::Add(delivery) => commit(&mut events, [delivery.into()]),
            held => panic!("{held:?}"),
        }
    }
    events
}

/// Each delivery `read_after` gave, by its key and number.
fn given(read: &ReadAfter) -> Vec<(&str, u64)> {
    read.deliveries
        .iter()
        .map(|delivery| (delivery.event.key().as_str(), delivery.number.get()))
        .collect()
}

#[test]
fn a_read_after_a_position() {
    let events = log();
    let kept = events.clone();
    let read = read_after(&events, 1, Some("planner")).unwrap();
    assert_eq!(given(&read), [("c", 3)]);
    assert_eq!(read.last, 3);
    assert_eq!(events, kept, "it adds nothing");
    let refused = read_after(&events, 1, Some("planner ")).unwrap_err();
    assert_eq!(refused.field, "reader");
}

#[test]
fn a_read_after_a_position_for_every_reader() {
    let events = log();
    let read = read_after(&events, 1, None).unwrap();
    assert_eq!(given(&read), [("b", 2), ("c", 3)]);
    assert_eq!(read.last, 3);
    assert_eq!(given(&read_after(&events, 0, None).unwrap()).len(), 3);
    let empty = read_after(&[], 0, Some("planner")).unwrap();
    assert_eq!((empty.deliveries.len(), empty.last), (0, 0));
}

#[test]
fn a_read_after_the_last_event() {
    let mut events = log();
    let read = read_after(&events, 3, Some("planner")).unwrap();
    assert!(read.deliveries.is_empty(), "{read:?}");
    assert_eq!(read.last, 3, "the number given");
    assert_eq!(read_after(&events, 8, None).unwrap().last, 8);
    events.push(numbered_at(
        7,
        Known {
            reader: Reader::parse("planner").unwrap(),
            known_at: Time::parse(AT, "known_at").unwrap(),
        },
    ));
    let read = read_after(&events, 3, Some("planner")).unwrap();
    assert!(read.deliveries.is_empty(), "{read:?}");
    assert_eq!(read.last, 7, "the last event given after it, of any name");
}
