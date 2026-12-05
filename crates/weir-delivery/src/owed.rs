//! `owed`: what each reader is owed, read from a store's records and a
//! time alone
//! (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown,
//! an-answer-of-what-is-owed-says-whether-the-readers-name-is-known,
//! the-delivery-calls-are-functions-over-records-and-times).

use std::collections::HashMap;

use crate::calls::Refusal;
use crate::feed::Feed;
use crate::record::{Confirmation, Delivery, Handover, Record};
use crate::text::{Key, Reader, Time};

/// What `owed` gives: each reader owed a delivery past its position, every
/// delivery done, each reader's position and the feed's last number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owed {
    /// Each reader owed a delivery, in the order of the first delivery
    /// owed to it.
    pub readers: Vec<ReaderOwed>,
    /// The key of each delivery every one of whose readers has its
    /// position at or past it, in number order.
    pub done: Vec<Key>,
    /// Each reader's position the records hold, its `weir-confirmation/2`,
    /// in the order its confirmation was added
    /// (a-deliverys-number-and-its-readers-position-are-written-in-its-records).
    pub positions: Vec<Confirmation>,
    /// The feed's last number: the highest number a delivery or a
    /// confirmation of the records holds, 0 where none does.
    pub last: u64,
}

/// One reader and every delivery naming it past its position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReaderOwed {
    /// The reader, as its deliverer names it.
    pub reader: Reader,
    /// Whether a `weir-known/1` record names it: whether a reader has ever
    /// confirmed under this name
    /// (an-answer-of-what-is-owed-says-whether-the-readers-name-is-known).
    pub known: bool,
    /// Every delivery naming it past its position, in number order.
    pub deliveries: Vec<OwedDelivery>,
}

/// One delivery past a reader's position, owed or expired
/// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwedDelivery {
    /// The delivery, numbered, as every call reads it.
    pub delivery: Delivery,
    /// Whether the time asked at is at or past its `expires_at`
    /// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
    pub expired: bool,
    /// Each hand-over of it to this reader, in the order added.
    pub handovers: Vec<Handover>,
}

/// `owed`: every delivery naming each reader past that reader's position,
/// owed or expired at `now`, in number order, with its hand-overs to that
/// reader and whether the reader's name is known; every delivery done;
/// each reader's position; and the feed's last number. A reader with no
/// position is owed every delivery naming it, and nothing past a reader's
/// position is left out
/// (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
/// It reads the first delivery under each key alone
/// (a-second-record-under-a-held-key-returns-the-delivery-that-stands),
/// and the earlier majors numbered in their order
/// (an-earlier-feeds-positions-end-each-readers-unbroken-run). It is
/// refused naming `now` when it is not a time, and `number` where the
/// records hold two deliveries under one number and two keys. It reads
/// each record once and looks each reader's position and each delivery's
/// hand-overs up by key and reader, so its cost grows with the records, not
/// with their square.
pub fn owed(records: &[Record], now: &str) -> Result<Owed, Refusal> {
    let now = Time::parse(now, "now")?;
    let feed = Feed::read(records)?;
    let mut readers: Vec<ReaderOwed> = Vec::new();
    let mut place: HashMap<&Reader, usize> = HashMap::new();
    let mut done = Vec::new();
    for delivery in feed.deliveries() {
        let mut every_reader_passed = true;
        for reader in delivery.readers() {
            if feed.passed(delivery, reader).is_some() {
                continue;
            }
            every_reader_passed = false;
            let owed = OwedDelivery {
                delivery: delivery.clone(),
                expired: now.instant() >= delivery.expires_at().instant(),
                handovers: feed
                    .handovers(delivery.key(), reader)
                    .iter()
                    .map(|handover| (*handover).clone())
                    .collect(),
            };
            match place.get(reader) {
                Some(&at) => readers[at].deliveries.push(owed),
                None => {
                    place.insert(reader, readers.len());
                    readers.push(ReaderOwed {
                        reader: reader.clone(),
                        known: feed.known(reader),
                        deliveries: vec![owed],
                    });
                }
            }
        }
        if every_reader_passed {
            done.push(delivery.key().clone());
        }
    }
    Ok(Owed {
        readers,
        done,
        positions: feed.positions().cloned().collect(),
        last: feed.last(),
    })
}
