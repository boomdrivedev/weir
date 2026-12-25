//! `pending`: the deliveries pending for each reader, read from a store's
//! events and a time alone; and `read_after`, the deliveries after a
//! position of a reader with storage of its own
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
//! a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown,
//! an-answer-of-what-is-pending-says-whether-the-readers-name-is-known,
//! a-reader-with-storage-reads-the-log-after-its-position-through-read-after,
//! the-delivery-calls-are-functions-over-records-and-times).

use std::collections::HashMap;

use crate::calls::Refusal;
use crate::event::{Delivery, Handover, Numbered, Position};
use crate::log::Log;
use crate::text::{Key, Number, Reader, Time};

/// What `pending` gives: each reader with a delivery pending, every delivery
/// done, and each reader's position among each writer's deliveries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    /// Each reader with a delivery pending, in the order of the first
    /// delivery pending for it.
    pub readers: Vec<PendingReader>,
    /// The key of each delivery that every one of its readers confirmed: its
    /// position among the deliveries of that writer lies at or after it, or
    /// it confirmed that key alone. In number order.
    pub done: Vec<Key>,
    /// Each reader's position the events hold, one for each writer whose
    /// delivery it confirmed, by the number of the delivery its confirmation
    /// names, in the order its confirmation was added. A key confirmed alone,
    /// since two writers recorded it, gives none
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    pub positions: Vec<Position>,
}

/// One reader and every delivery naming it that it has not confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingReader {
    /// The reader, as its deliverer names it.
    pub reader: Reader,
    /// Whether a `weir-known/1` event names it: whether a reader has ever
    /// confirmed under this name
    /// (an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).
    pub known: bool,
    /// Every delivery naming it after its position among that delivery's
    /// writer's, in number order.
    pub deliveries: Vec<PendingDelivery>,
}

/// One delivery after a reader's position, expired or not
/// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingDelivery {
    /// Its number in the store's settled order.
    pub number: Number,
    /// Its writer: that of the first event under its key.
    pub writer: String,
    /// The delivery.
    pub delivery: Delivery,
    /// Whether the time asked at is at or after its `expires_at`
    /// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
    pub expired: bool,
    /// Each handover of it to this reader, in the order added.
    pub handovers: Vec<Handover>,
}

/// `pending`: every delivery naming each reader after that reader's position
/// among the deliveries of the same writer, expired at `now` or not, in
/// number order over all writers, each with its number, its writer and its
/// handovers to that reader, and whether the reader's name is known; every delivery done;
/// and each reader's position for each writer
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
/// A delivery of a writer none of whose deliveries the reader confirmed is
/// pending for it. So a delivery that settles before one the reader
/// confirmed stays pending where another writer wrote it. Where two writers
/// recorded one key, a confirmation of it takes that key alone, and leaves
/// each earlier delivery of either writer pending.
///
/// It counts each delivery at the number its store gives it
/// (a-reader-keeps-its-own-position), and reads the first delivery under
/// each key alone
/// (a-delivery-is-recorded-once-per-key-and-never-changes). It is refused
/// naming `now` when it is not a time, and `number` where the events'
/// numbers do not rise. It reads each event once and looks each reader's
/// position up by reader and writer, and each delivery's handovers by key and
/// reader, so its cost grows with the events, not with their square.
pub fn pending(events: &[Numbered], now: &str) -> Result<Pending, Refusal> {
    let now = Time::parse(now, "now")?;
    let log = Log::read(events)?;
    let mut readers: Vec<PendingReader> = Vec::new();
    let mut place: HashMap<&Reader, usize> = HashMap::new();
    let mut done = Vec::new();
    for held in log.deliveries() {
        let delivery = held.delivery;
        let mut every_reader_confirmed = true;
        for reader in delivery.readers() {
            if log.confirmed(&held, reader).is_some() {
                continue;
            }
            every_reader_confirmed = false;
            let pending = PendingDelivery {
                number: held.number,
                writer: held.writer.to_string(),
                delivery: delivery.clone(),
                expired: now.instant() >= delivery.expires_at().instant(),
                handovers: log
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
                        known: log.known(reader),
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
        positions: log.positions().to_vec(),
    })
}

/// What `read_after` gives: each delivery after a position, and the last
/// number, which a reader with storage of its own saves as its position
/// with its act on them
/// (a-reader-with-storage-reads-the-log-after-its-position-through-read-after).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadAfter {
    /// Each delivery numbered after the number given, naming the reader
    /// where one was given, in number order, each with its number and its
    /// writer.
    pub deliveries: Vec<Numbered<Delivery>>,
    /// The number of the last event given after the number given, or the
    /// number given where none lies after it.
    pub last: u64,
}

/// `read_after`: every delivery numbered after `after`, in number order,
/// each with its number and its writer, naming `reader` where one is given,
/// and the last number: that of the last event given after `after`, or
/// `after` where none lies after it. It is for a reader with storage of its own, which keeps
/// its position in its own store
/// (a-reader-with-storage-reads-the-log-after-its-position-through-read-after,
/// a-reader-keeps-its-own-position). That one position counts over the
/// deliveries of all writers, so `after` is a number no event can still
/// settle at or before, such as the last one the store's sync holds. It adds
/// nothing and holds no position. It reads the first delivery under each key
/// alone
/// (a-delivery-is-recorded-once-per-key-and-never-changes). It is refused
/// naming `reader` when the reader is out of its shape, and `number` where
/// the events' numbers do not rise.
pub fn read_after(
    events: &[Numbered],
    after: u64,
    reader: Option<&str>,
) -> Result<ReadAfter, Refusal> {
    let reader = reader.map(Reader::parse).transpose()?;
    let log = Log::read(events)?;
    let deliveries = log
        .after(after)
        .filter(|held| {
            reader
                .as_ref()
                .is_none_or(|reader| held.delivery.readers().contains(reader))
        })
        .map(|held| Numbered {
            number: held.number,
            writer: held.writer.to_string(),
            event: held.delivery.clone(),
        })
        .collect();
    Ok(ReadAfter {
        deliveries,
        last: log.last().max(after),
    })
}
