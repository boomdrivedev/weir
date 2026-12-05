//! `pending`: the deliveries pending for each reader, read from a store's
//! records and a time alone
//! (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown,
//! an-answer-of-what-is-owed-says-whether-the-readers-name-is-known,
//! the-delivery-calls-are-functions-over-records-and-times).

use std::collections::HashMap;

use crate::calls::Refusal;
use crate::feed::Feed;
use crate::record::{Confirmation, Delivery, Handover, Record};
use crate::text::{Key, Reader, Time};

/// What `pending` gives: each reader with a delivery pending after its
/// position, every delivery done, each reader's position and the feed's last
/// number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    /// Each reader with a delivery pending, in the order of the first
    /// delivery pending for it.
    pub readers: Vec<PendingReader>,
    /// The key of each delivery every one of whose readers has its
    /// position at or after it, in number order.
    pub done: Vec<Key>,
    /// Each reader's position the records hold, its `weir-confirmation/2`,
    /// in the order its confirmation was added
    /// (a-deliverys-number-and-its-readers-position-are-written-in-its-records).
    pub positions: Vec<Confirmation>,
    /// The feed's last number: the highest number a delivery or a
    /// confirmation of the records holds, 0 where none does.
    pub last: u64,
}

/// One reader and every delivery naming it after its position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingReader {
    /// The reader, as its deliverer names it.
    pub reader: Reader,
    /// Whether a `weir-known/1` record names it: whether a reader has ever
    /// confirmed under this name
    /// (an-answer-of-what-is-owed-says-whether-the-readers-name-is-known).
    pub known: bool,
    /// Every delivery naming it after its position, in number order.
    pub deliveries: Vec<PendingDelivery>,
}

/// One delivery after a reader's position, expired or not
/// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingDelivery {
    /// The delivery, numbered, as every call reads it.
    pub delivery: Delivery,
    /// Whether the time asked at is at or after its `expires_at`
    /// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
    pub expired: bool,
    /// Each hand-over of it to this reader, in the order added.
    pub handovers: Vec<Handover>,
}

/// `pending`: every delivery naming each reader after that reader's position,
/// expired at `now` or not, in number order, with its hand-overs to that
/// reader and whether the reader's name is known; every delivery done;
/// each reader's position; and the feed's last number. Every delivery
/// naming a reader with no position is pending for it, and nothing after a
/// reader's position is left out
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
pub fn pending(records: &[Record], now: &str) -> Result<Pending, Refusal> {
    let now = Time::parse(now, "now")?;
    let feed = Feed::read(records)?;
    let mut readers: Vec<PendingReader> = Vec::new();
    let mut place: HashMap<&Reader, usize> = HashMap::new();
    let mut done = Vec::new();
    for delivery in feed.deliveries() {
        let mut every_reader_confirmed = true;
        for reader in delivery.readers() {
            if feed.confirmed(delivery, reader).is_some() {
                continue;
            }
            every_reader_confirmed = false;
            let pending = PendingDelivery {
                delivery: delivery.clone(),
                expired: now.instant() >= delivery.expires_at().instant(),
                handovers: feed
                    .handovers(delivery.key(), reader)
                    .iter()
                    .map(|handover| (*handover).clone())
                    .collect(),
            };
            match place.get(reader) {
                Some(&at) => readers[at].deliveries.push(pending),
                None => {
                    place.insert(reader, readers.len());
                    readers.push(PendingReader {
                        reader: reader.clone(),
                        known: feed.known(reader),
                        deliveries: vec![pending],
                    });
                }
            }
        }
        if every_reader_confirmed {
            done.push(delivery.key().clone());
        }
    }
    Ok(Pending {
        readers,
        done,
        positions: feed.positions().cloned().collect(),
        last: feed.last(),
    })
}

/// What `read_after` gives: each delivery after a position, and the feed's last
/// number, which a reader with storage of its own saves as its position
/// with its act on them
/// (a-reader-with-storage-reads-its-feed-through-read-after).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadAfter {
    /// Each delivery numbered after the position given, naming the reader
    /// where one was given, in number order, numbered as every call reads
    /// it.
    pub deliveries: Vec<Delivery>,
    /// The feed's last number: the highest number a delivery or a
    /// confirmation of the records holds, 0 where none does.
    pub last: u64,
}

/// `read_after`: every delivery numbered after `after`, in number order, naming
/// `reader` where one is given, and the feed's last number, for a reader
/// with storage of its own, which keeps its position in its own store
/// (a-reader-with-storage-reads-its-feed-through-read-after,
/// a-reader-keeps-its-own-position). It adds nothing and holds no
/// position. It reads the first delivery under each key alone, and the
/// earlier majors numbered in their order
/// (an-earlier-feeds-positions-end-each-readers-unbroken-run). It is
/// refused naming `reader` when the reader is out of its shape, and
/// `number` where the records hold two deliveries under one number and
/// two keys.
pub fn read_after(
    records: &[Record],
    after: u64,
    reader: Option<&str>,
) -> Result<ReadAfter, Refusal> {
    let reader = reader.map(Reader::parse).transpose()?;
    let feed = Feed::read(records)?;
    let deliveries = feed
        .after(after)
        .filter(|delivery| {
            reader
                .as_ref()
                .is_none_or(|reader| delivery.readers().contains(reader))
        })
        .cloned()
        .collect();
    Ok(ReadAfter {
        deliveries,
        last: feed.last(),
    })
}
