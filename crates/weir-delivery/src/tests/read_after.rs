//! `read_after`, held to delivery-calls' "read_after gives a reader with
//! storage the deliveries after its position"
//! (a-reader-with-storage-reads-the-log-after-its-position-through-read-after,
//! a-reader-keeps-its-own-position).

use crate::{read_after, record, ReadAfter, Record, Recorded};

const AT: &str = "2026-11-08T10:02:00-05:00";

/// Deliveries numbered 1 and 3 for `planner` and 2 for `reviewer`.
fn log() -> Vec<Record> {
    let mut records = Vec::new();
    for (key, reader) in [("a", "planner"), ("b", "reviewer"), ("c", "planner")] {
        match record(&records, key, "m", &[reader], AT, 604800).unwrap() {
            Recorded::Add(add) => records.extend(add),
            held => panic!("{held:?}"),
        }
    }
    records
}

/// Each delivery `read_after` gave, by its key and sequence number.
fn given(read: &ReadAfter) -> Vec<(&str, u64)> {
    read.deliveries
        .iter()
        .map(|delivery| (delivery.key().as_str(), delivery.sequence().get()))
        .collect()
}

#[test]
fn a_read_after_a_position() {
    let records = log();
    let kept = records.clone();
    let read = read_after(&records, 1, Some("planner")).unwrap();
    assert_eq!(given(&read), [("c", 3)]);
    assert_eq!(read.last, 3);
    assert_eq!(records, kept, "it adds nothing");
    let refused = read_after(&records, 1, Some("planner ")).unwrap_err();
    assert_eq!(refused.field, "reader");
}

#[test]
fn a_read_after_a_position_for_every_reader() {
    let records = log();
    let read = read_after(&records, 1, None).unwrap();
    assert_eq!(given(&read), [("b", 2), ("c", 3)]);
    assert_eq!(read.last, 3);
    assert_eq!(given(&read_after(&records, 0, None).unwrap()).len(), 3);
    let none = read_after(&records, 3, None).unwrap();
    assert!(none.deliveries.is_empty());
    assert_eq!(none.last, 3);
    let empty = read_after(&[], 0, Some("planner")).unwrap();
    assert_eq!((empty.deliveries.len(), empty.last), (0, 0));
}
