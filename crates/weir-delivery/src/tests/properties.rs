//! The rules over every log, each one property test
//! (a-rule-over-every-input-is-one-property-test,
//! a-pattern-lives-in-code-that-agents-call): an earlier log and its
//! upgrade answer alike
//! (an-earlier-logs-positions-end-each-readers-unbroken-run), and a trim
//! of every complete delivery keeps each reader's position and the log's last
//! sequence number (a-trim-keeps-each-readers-position-and-the-logs-last-sequence-number).

use proptest::prelude::*;

use crate::{
    confirm, dispatch, pending, record, trim, upgrade, Confirmed, Dispatch, Dispatched,
    EarlierConfirmation, EarlierDelivery, Key, Known, Message, Reader, Record, Recorded, Time, Way,
};

const READERS: [&str; 3] = ["ops", "planner", "reviewer"];
const AT: &str = "2026-11-08T10:02:00-05:00";
const NOW: &str = "2026-11-12T09:00:00-05:00";

/// The readers a mask names, at least one.
fn readers(mask: u8) -> Vec<&'static str> {
    READERS
        .iter()
        .enumerate()
        .filter(|(place, _)| mask & (1 << place) != 0)
        .map(|(_, reader)| *reader)
        .collect()
}

/// The `n`th time after `AT`, a minute apart.
fn time(n: usize) -> String {
    format!("2026-11-08T{:02}:{:02}:00-05:00", 11 + n / 60, n % 60)
}

/// One record of an earlier log, by the place of its key among a few and
/// of its reader among `READERS`.
#[derive(Clone, Debug)]
enum Earlier {
    Delivery { key: usize, readers: u8, days: u8 },
    Dispatch { key: usize, reader: usize },
    Confirmation { key: usize, reader: usize },
    Known { reader: usize },
}

fn earlier() -> impl Strategy<Value = Earlier> {
    prop_oneof![
        3 => (0..6usize, 1..8u8, 1..8u8)
            .prop_map(|(key, readers, days)| Earlier::Delivery { key, readers, days }),
        2 => (0..6usize, 0..3usize).prop_map(|(key, reader)| Earlier::Dispatch { key, reader }),
        3 => (0..6usize, 0..3usize)
            .prop_map(|(key, reader)| Earlier::Confirmation { key, reader }),
        1 => (0..3usize).prop_map(|reader| Earlier::Known { reader }),
    ]
}

/// The records of an earlier log, in the order generated.
fn earlier_log(items: &[Earlier]) -> Vec<Record> {
    let key = |key: usize| Key::parse(&format!("place/7f3a/end/{key}")).unwrap();
    let reader = |reader: usize| Reader::parse(READERS[reader]).unwrap();
    items
        .iter()
        .enumerate()
        .map(|(n, item)| match *item {
            Earlier::Delivery {
                key: k,
                readers: mask,
                days,
            } => EarlierDelivery::read(
                key(k),
                readers(mask)
                    .into_iter()
                    .map(|name| Reader::parse(name).unwrap())
                    .collect(),
                Message::parse("m").unwrap(),
                Time::parse(AT, "recorded_at").unwrap(),
                Time::parse(
                    &format!("2026-11-{:02}T10:02:00-05:00", 8 + days),
                    "expires_at",
                )
                .unwrap(),
                "readers",
            )
            .unwrap()
            .into(),
            Earlier::Dispatch { key: k, reader: r } => Dispatch {
                key: key(k),
                reader: reader(r),
                by: Way::parse("notice").unwrap(),
                at: Time::parse(&time(n), "at").unwrap(),
            }
            .into(),
            Earlier::Confirmation { key: k, reader: r } => EarlierConfirmation {
                key: key(k),
                reader: reader(r),
                at: Time::parse(&time(n), "at").unwrap(),
            }
            .into(),
            Earlier::Known { reader: r } => Known {
                reader: reader(r),
                known_at: Time::parse(&time(n), "known_at").unwrap(),
            }
            .into(),
        })
        .collect()
}

/// One call a deliverer makes, by the place of its key among a few and of
/// its reader among `READERS`.
#[derive(Clone, Debug)]
enum Call {
    Record {
        key: usize,
        readers: u8,
    },
    Hand {
        key: usize,
        reader: usize,
        confirms: bool,
    },
    Confirm {
        key: usize,
        reader: usize,
    },
}

fn call() -> impl Strategy<Value = Call> {
    prop_oneof![
        3 => (0..8usize, 1..8u8).prop_map(|(key, readers)| Call::Record { key, readers }),
        2 => (0..8usize, 0..3usize, any::<bool>())
            .prop_map(|(key, reader, confirms)| Call::Hand { key, reader, confirms }),
        3 => (0..8usize, 0..3usize).prop_map(|(key, reader)| Call::Confirm { key, reader }),
    ]
}

/// The records the calls add, each made over the records before it; a
/// call refused, or one that adds nothing, adds nothing.
fn called(calls: &[Call]) -> Vec<Record> {
    let mut records: Vec<Record> = Vec::new();
    for (n, call) in calls.iter().enumerate() {
        let at = time(n);
        let add = match *call {
            Call::Record { key, readers: mask } => match record(
                &records,
                &format!("place/7f3a/end/{key}"),
                "m",
                &readers(mask),
                &at,
                86400,
            ) {
                Ok(Recorded::Add(add)) => add,
                _ => Vec::new(),
            },
            Call::Hand {
                key,
                reader,
                confirms,
            } => match dispatch(
                &records,
                &format!("place/7f3a/end/{key}"),
                READERS[reader],
                "notice",
                &at,
                confirms,
            ) {
                Ok(Dispatched::Add(add)) => add,
                _ => Vec::new(),
            },
            Call::Confirm { key, reader } => match confirm(
                &records,
                &format!("place/7f3a/end/{key}"),
                READERS[reader],
                &at,
            ) {
                Ok(Confirmed::Add(add)) => add,
                _ => Vec::new(),
            },
        };
        records.extend(add);
    }
    records
}

proptest! {
    #[test]
    fn an_earlier_log_and_its_upgrade_answer_alike(
        items in prop::collection::vec(earlier(), 0..24)
    ) {
        let records = earlier_log(&items);
        let upgraded = upgrade(&records).unwrap();
        prop_assert!(upgraded.iter().all(|record| !matches!(record, Record::Earlier(_))));
        prop_assert_eq!(pending(&upgraded, NOW).unwrap(), pending(&records, NOW).unwrap());
    }

    #[test]
    fn a_trim_keeps_each_position_and_the_last_sequence_number(
        calls in prop::collection::vec(call(), 0..32)
    ) {
        let records = called(&calls);
        let before = pending(&records, NOW).unwrap();
        let complete: Vec<&str> = before.complete.iter().map(Key::as_str).collect();
        let kept = trim(&records, &complete).unwrap();
        let after = pending(&kept, NOW).unwrap();
        prop_assert_eq!(&after.positions, &before.positions);
        prop_assert_eq!(after.last, before.last);
        prop_assert!(after.complete.is_empty(), "every complete delivery trimmed: {:?}", after.complete);
        prop_assert_eq!(&after.readers, &before.readers, "nothing pending is trimmed");
        let Ok(Recorded::Add(next)) = record(&kept, "place/7f3a/next", "m", &["ops"], NOW, 60)
        else {
            return Err(TestCaseError::fail("a delivery to add"));
        };
        let [Record::Delivery(next)] = next.as_slice() else {
            return Err(TestCaseError::fail(format!("{next:?}")));
        };
        prop_assert_eq!(next.sequence().get(), before.last + 1);
    }
}
