//! `trim`, held to delivery-calls' "trim keeps each position and the
//! log's last sequence number" and "trim refuses a delivery not complete"
//! (a-trim-keeps-each-readers-position-and-the-logs-last-sequence-number,
//! a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).

use crate::{confirm, dispatch, pending, record, trim, Confirmed, Dispatched, Record, Recorded};

const AT: &str = "2026-11-08T10:02:00-05:00";
const LATER: &str = "2026-11-08T12:00:00-05:00";

/// `records` with a delivery for `readers` under `key` added.
fn recorded(records: &mut Vec<Record>, key: &str, readers: &[&str]) {
    match record(records, key, "m", readers, AT, 604800).unwrap() {
        Recorded::Add(add) => records.extend(add),
        held => panic!("{held:?}"),
    }
}

/// `records` with `reader`'s confirmation of `key` added.
fn confirmed(records: &mut Vec<Record>, key: &str, reader: &str, at: &str) {
    match confirm(records, key, reader, at).unwrap() {
        Confirmed::Add(add) => records.extend(add),
        passed => panic!("{passed:?}"),
    }
}

#[test]
fn a_trim_of_the_logs_last_delivery() {
    let mut records = Vec::new();
    for key in ["d1", "d2", "d3", "d4", "d5"] {
        recorded(&mut records, key, &["planner"]);
    }
    confirmed(&mut records, "d4", "planner", "2026-11-08T10:40:12-05:00");
    match dispatch(
        &records,
        "d5",
        "planner",
        "notice",
        "2026-11-08T10:41:00-05:00",
        false,
    )
    .unwrap()
    {
        Dispatched::Add(add) => records.extend(add),
        passed => panic!("{passed:?}"),
    }
    confirmed(&mut records, "d5", "planner", "2026-11-08T11:00:00-05:00");
    let before = pending(&records, LATER).unwrap();
    let kept = trim(&records, &["d5"]).unwrap();
    let left_out: Vec<String> = records
        .iter()
        .filter(|record| !kept.contains(record))
        .map(crate::json::write)
        .collect();
    assert_eq!(left_out.len(), 3, "{left_out:#?}");
    for (left, holds) in left_out.iter().zip([
        r#""weir-delivery/2", "key": "d5""#,
        r#""weir-confirmation/2", "key": "d4""#,
        r#""weir-handover/1", "key": "d5""#,
    ]) {
        assert!(left.contains(holds), "{left_out:#?}");
    }
    let kept_in_order: Vec<&Record> = records
        .iter()
        .filter(|record| kept.contains(record))
        .collect();
    assert_eq!(
        kept.iter().collect::<Vec<_>>(),
        kept_in_order,
        "in the order given"
    );
    let after = pending(&kept, LATER).unwrap();
    assert_eq!(after.positions, before.positions, "each position stays");
    assert_eq!(after.last, 5, "the last sequence number stays");
    let Recorded::Add(next) = record(&kept, "d6", "m", &["planner"], AT, 60).unwrap() else {
        panic!("a delivery to add");
    };
    let [Record::Delivery(next)] = next.as_slice() else {
        panic!("{next:?}");
    };
    assert_eq!(next.sequence().get(), 6);
}

#[test]
fn a_trim_of_a_delivery_a_reader_has_not_confirmed() {
    let mut records = Vec::new();
    recorded(&mut records, "place/7f3a/end/1", &["planner", "reviewer"]);
    recorded(&mut records, "place/7f3a/end/2", &["planner", "reviewer"]);
    confirmed(
        &mut records,
        "place/7f3a/end/1",
        "reviewer",
        "2026-11-08T10:40:12-05:00",
    );
    confirmed(
        &mut records,
        "place/7f3a/end/2",
        "planner",
        "2026-11-08T10:41:00-05:00",
    );
    let refused = trim(&records, &["place/7f3a/end/2"]).unwrap_err();
    assert_eq!(refused.field, "keys", "{refused}");
    assert!(refused.reason.contains("place/7f3a/end/2"), "{refused}");
    assert!(refused.reason.contains("`reviewer`"), "{refused}");
    for (key, says) in [
        ("place/0000/end/1", "place/0000/end/1"),
        ("place/7f3a/end/1 ", "place/7f3a/end/1 "),
    ] {
        let refused = trim(&records, &[key]).unwrap_err();
        assert_eq!(refused.field, "keys", "{refused}");
        assert!(refused.reason.contains(says), "{refused}");
    }
    assert!(trim(&records, &["place/7f3a/end/1"]).is_ok(), "complete");
}
