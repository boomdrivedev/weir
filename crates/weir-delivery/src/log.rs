//! The log: a deliverer's records read once into what every call reads
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
//! a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records).
//! It holds the first delivery under each key, in sequence order
//! (a-second-record-under-a-held-key-returns-the-delivery-that-stands);
//! each reader's position, the highest sequence number of its confirmations; each
//! dispatch by its key and reader; each known name; and the log's last
//! sequence number, the highest sequence number a delivery or a confirmation holds, 0 where
//! none does. A log holding two deliveries under one sequence number and two keys
//! is refused, naming `sequence`.
//!
//! The earlier majors are read numbered in their order
//! (an-earlier-logs-positions-end-each-readers-unbroken-run): the first
//! `weir-delivery/1` under each key one past the highest sequence number of the
//! deliveries before it, and each reader's `weir-confirmation/1` records as
//! one position, at the last delivery of the unbroken run, from the first
//! delivery naming it in sequence order, that it confirmed, at the time of
//! that confirmation. A later `weir-confirmation/2` of the reader stands
//! over it.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use crate::calls::Refusal;
use crate::record::{Confirmation, Delivery, Dispatch, Earlier, Record};
use crate::text::{Key, Reader, Sequence};

/// What the current majors make of a record that is not written in them,
/// or that every call passes over (an-earlier-logs-positions-end-each-readers-unbroken-run).
enum Upgraded<'a> {
    /// A `weir-delivery/1` first under its key: the delivery under it,
    /// numbered.
    Numbered(&'a Key),
    /// A `weir-confirmation/1` its reader's position is read from: that
    /// position.
    Position(Confirmation),
    /// A record every call passes over: a later delivery under a held key,
    /// or a `weir-confirmation/1` that gives no position.
    Left,
}

/// A reader's run of confirmed deliveries in an earlier log, from the
/// first delivery naming it in sequence order: its last confirmed delivery's
/// place among the deliveries and its confirmation's place among the
/// records, where one is, and whether a delivery naming the reader came
/// that it had not confirmed, which ends the run.
#[derive(Default)]
struct Run {
    last: Option<(usize, usize)>,
    ended: bool,
}

/// A deliverer's records, read once.
pub(crate) struct Log<'a> {
    records: &'a [Record],
    /// The first delivery under each key, in sequence order.
    deliveries: Vec<Cow<'a, Delivery>>,
    /// Each key's place in `deliveries`.
    keys: HashMap<&'a Key, usize>,
    /// Each reader's position, with the place of the record it is read
    /// from, in the order of those places.
    positions: Vec<(usize, Cow<'a, Confirmation>)>,
    /// Each reader's place in `positions`.
    readers: HashMap<&'a Reader, usize>,
    /// Each dispatch by its key and reader, in the order added.
    dispatches: HashMap<(&'a Key, &'a Reader), Vec<&'a Dispatch>>,
    known: HashSet<&'a Reader>,
    last: u64,
    /// What the current majors make of each record, by its place, where
    /// they make other than the record.
    upgraded: HashMap<usize, Upgraded<'a>>,
}

impl<'a> Log<'a> {
    /// The log `records` hold; or a refusal naming `sequence` where two
    /// deliveries under two keys hold one sequence number, or where an earlier
    /// delivery's sequence number would pass the largest.
    pub(crate) fn read(records: &'a [Record]) -> Result<Log<'a>, Refusal> {
        let mut firsts: Vec<(&'a Key, Cow<'a, Delivery>)> = Vec::new();
        let mut held: HashSet<&'a Key> = HashSet::new();
        let mut highest: u64 = 0;
        let mut last: u64 = 0;
        let mut confirmed: HashMap<&'a Reader, (u64, usize)> = HashMap::new();
        let mut earlier: HashMap<(&'a Key, &'a Reader), usize> = HashMap::new();
        let mut dispatches: HashMap<(&'a Key, &'a Reader), Vec<&'a Dispatch>> = HashMap::new();
        let mut known = HashSet::new();
        let mut upgraded = HashMap::new();
        for (at, record) in records.iter().enumerate() {
            match record {
                Record::Delivery(delivery) => {
                    if held.insert(delivery.key()) {
                        highest = highest.max(delivery.sequence().get());
                        firsts.push((delivery.key(), Cow::Borrowed(delivery)));
                    } else {
                        upgraded.insert(at, Upgraded::Left);
                    }
                }
                Record::Earlier(Earlier::Delivery(delivery)) => {
                    if held.insert(delivery.key()) {
                        let sequence = Sequence::after(highest)?;
                        highest = sequence.get();
                        firsts.push((delivery.key(), Cow::Owned(delivery.numbered(sequence))));
                        upgraded.insert(at, Upgraded::Numbered(delivery.key()));
                    } else {
                        upgraded.insert(at, Upgraded::Left);
                    }
                }
                Record::Dispatch(dispatch) => dispatches
                    .entry((&dispatch.key, &dispatch.reader))
                    .or_default()
                    .push(dispatch),
                Record::Confirmation(confirmation) => {
                    let sequence = confirmation.sequence.get();
                    last = last.max(sequence);
                    match confirmed.get(&confirmation.reader) {
                        Some(&(standing, _)) if standing >= sequence => {}
                        _ => {
                            confirmed.insert(&confirmation.reader, (sequence, at));
                        }
                    }
                }
                Record::Earlier(Earlier::Confirmation(confirmation)) => {
                    earlier
                        .entry((&confirmation.key, &confirmation.reader))
                        .or_insert(at);
                    upgraded.insert(at, Upgraded::Left);
                }
                Record::Known(name) => {
                    known.insert(&name.reader);
                }
            }
        }
        firsts.sort_by_key(|(_, delivery)| delivery.sequence());
        for pair in firsts.windows(2) {
            let [(one, first), (other, second)] = pair else {
                unreachable!("a window of two")
            };
            if first.sequence() == second.sequence() {
                return Err(Refusal::new(
                    "sequence",
                    format!(
                        "`{one}` and `{other}` are both numbered {}, and a sequence number names one delivery",
                        first.sequence()
                    ),
                ));
            }
        }
        let keys = firsts
            .iter()
            .enumerate()
            .map(|(place, (key, _))| (*key, place))
            .collect();
        let mut candidates: Vec<(usize, Cow<'a, Confirmation>)> = Vec::new();
        let mut from_earlier: HashMap<&'a Reader, (u64, usize)> = HashMap::new();
        for (reader, at, position) in Log::earlier_positions(records, &firsts, &earlier) {
            from_earlier.insert(reader, (position.sequence.get(), at));
            upgraded.insert(at, Upgraded::Position(position.clone()));
            candidates.push((at, Cow::Owned(position)));
        }
        let mut positions: Vec<(usize, Cow<'a, Confirmation>)> = candidates
            .into_iter()
            .filter(|(at, position)| {
                let mine = (position.sequence.get(), *at);
                confirmed
                    .get(&position.reader)
                    .is_none_or(|&(sequence, place)| stands(mine, (sequence, place)))
            })
            .collect();
        for (reader, &(sequence, at)) in &confirmed {
            let standing = from_earlier
                .get(reader)
                .is_none_or(|&earlier| stands((sequence, at), earlier));
            if standing {
                let Record::Confirmation(confirmation) = &records[at] else {
                    unreachable!("a confirmation's place holds it")
                };
                positions.push((at, Cow::Borrowed(confirmation)));
            }
        }
        positions.sort_by_key(|(at, _)| *at);
        let readers = positions
            .iter()
            .enumerate()
            .map(|(place, (at, _))| (reader_at(records, *at), place))
            .collect();
        Ok(Log {
            records,
            deliveries: firsts.into_iter().map(|(_, delivery)| delivery).collect(),
            keys,
            positions,
            readers,
            dispatches,
            known,
            last: last.max(highest),
            upgraded,
        })
    }

    /// Each reader's position its `weir-confirmation/1` records give, with
    /// the place of the confirmation it is read from: the last delivery of
    /// its unbroken run of confirmed deliveries, from the first delivery
    /// naming it in sequence order, at the time of its confirmation
    /// (an-earlier-logs-positions-end-each-readers-unbroken-run).
    fn earlier_positions(
        records: &'a [Record],
        firsts: &[(&'a Key, Cow<'a, Delivery>)],
        earlier: &HashMap<(&'a Key, &'a Reader), usize>,
    ) -> Vec<(&'a Reader, usize, Confirmation)> {
        if earlier.is_empty() {
            return Vec::new();
        }
        let confirming: HashSet<&Reader> = earlier.keys().map(|(_, reader)| *reader).collect();
        let mut runs: HashMap<&Reader, Run> = HashMap::new();
        for (place, (key, delivery)) in firsts.iter().enumerate() {
            for reader in delivery.readers() {
                if !confirming.contains(reader) {
                    continue;
                }
                let run = runs.entry(reader).or_default();
                if !run.ended {
                    match earlier.get(&(*key, reader)) {
                        Some(&at) => run.last = Some((place, at)),
                        None => run.ended = true,
                    }
                }
            }
        }
        let mut positions: Vec<(&'a Reader, usize, Confirmation)> = runs
            .into_values()
            .filter_map(|run| run.last)
            .map(|(place, at)| {
                let Record::Earlier(Earlier::Confirmation(confirmation)) = &records[at] else {
                    unreachable!("an earlier confirmation's place holds it")
                };
                let delivery = &firsts[place].1;
                let position = Confirmation {
                    key: delivery.key().clone(),
                    sequence: delivery.sequence(),
                    reader: confirmation.reader.clone(),
                    at: confirmation.at.clone(),
                };
                (&confirmation.reader, at, position)
            })
            .collect();
        positions.sort_by_key(|(_, at, _)| *at);
        positions
    }

    /// The delivery under `key`, the first the records hold under it.
    pub(crate) fn delivery(&self, key: &Key) -> Option<&Delivery> {
        self.keys.get(key).map(|&place| &*self.deliveries[place])
    }

    /// The delivery under `key`, where `reader` is one of its readers; or a
    /// refusal naming `key` when no delivery is under it, or `reader` when
    /// the delivery does not name it.
    pub(crate) fn delivery_to(&self, key: &Key, reader: &Reader) -> Result<&Delivery, Refusal> {
        let delivery = self
            .delivery(key)
            .ok_or_else(|| Refusal::new("key", format!("no delivery is recorded under `{key}`")))?;
        if !delivery.readers().contains(reader) {
            return Err(Refusal::new(
                "reader",
                format!("`{reader}` is not a reader of `{key}`"),
            ));
        }
        Ok(delivery)
    }

    /// Every delivery, the first under each key, in sequence order.
    pub(crate) fn deliveries(&self) -> impl Iterator<Item = &Delivery> {
        self.deliveries.iter().map(|delivery| &**delivery)
    }

    /// Every delivery numbered after `after`, in sequence order.
    pub(crate) fn after(&self, after: u64) -> impl Iterator<Item = &Delivery> {
        let from = self
            .deliveries
            .partition_point(|delivery| delivery.sequence().get() <= after);
        self.deliveries[from..].iter().map(|delivery| &**delivery)
    }

    /// `reader`'s position, where the records hold one.
    pub(crate) fn position(&self, reader: &Reader) -> Option<&Confirmation> {
        self.readers
            .get(reader)
            .map(|&place| &*self.positions[place].1)
    }

    /// `reader`'s position where it lies at or after `delivery`: the reader
    /// has confirmed the delivery, or a later one.
    pub(crate) fn confirmed(&self, delivery: &Delivery, reader: &Reader) -> Option<&Confirmation> {
        self.position(reader)
            .filter(|position| position.sequence >= delivery.sequence())
    }

    /// Each reader's position, in the order its confirmation was added.
    pub(crate) fn positions(&self) -> impl Iterator<Item = &Confirmation> {
        self.positions.iter().map(|(_, position)| &**position)
    }

    /// Each dispatch of the delivery under `key` to `reader`, in the order
    /// added.
    pub(crate) fn dispatches<'s>(&'s self, key: &'s Key, reader: &'s Reader) -> &'s [&'a Dispatch] {
        let dispatches: &'s HashMap<(&'s Key, &'s Reader), Vec<&'a Dispatch>> = &self.dispatches;
        dispatches
            .get(&(key, reader))
            .map_or(&[], |found| found.as_slice())
    }

    /// Whether a `weir-known/1` record names `reader`.
    pub(crate) fn known(&self, reader: &Reader) -> bool {
        self.known.contains(reader)
    }

    /// The log's last sequence number: the highest sequence number a delivery or a
    /// confirmation of the records holds, 0 where none does.
    pub(crate) fn last(&self) -> u64 {
        self.last
    }

    /// The records in the current majors, in the order given, each with
    /// its place among the records (an-earlier-logs-positions-end-each-readers-unbroken-run):
    /// each `weir-delivery/1` first under its key as the delivery every
    /// call reads, numbered; each reader's position from its
    /// `weir-confirmation/1` records in the place of the confirmation it is
    /// read from; every record every call passes over left out; every
    /// other record as given.
    pub(crate) fn current(&self) -> impl Iterator<Item = (usize, Record)> + '_ {
        self.records
            .iter()
            .enumerate()
            .filter_map(|(at, record)| match self.upgraded.get(&at) {
                None => Some((at, record.clone())),
                Some(Upgraded::Left) => None,
                Some(Upgraded::Numbered(key)) => {
                    let delivery = self
                        .delivery(key)
                        .expect("a numbered delivery is the log's");
                    Some((at, delivery.clone().into()))
                }
                Some(Upgraded::Position(position)) => Some((at, position.clone().into())),
            })
    }

    /// Whether the record at `at` is its reader's position.
    pub(crate) fn is_position(&self, at: usize) -> bool {
        self.positions
            .binary_search_by_key(&at, |(place, _)| *place)
            .is_ok()
    }
}

/// Whether a position, by its sequence number and its record's place, stands over
/// another of its reader: the higher sequence number, and the first added where the
/// two are one.
fn stands(mine: (u64, usize), other: (u64, usize)) -> bool {
    mine.0 > other.0 || (mine.0 == other.0 && mine.1 <= other.1)
}

/// The reader the confirmation at `at` names, of either major.
fn reader_at(records: &[Record], at: usize) -> &Reader {
    match &records[at] {
        Record::Confirmation(confirmation) => &confirmation.reader,
        Record::Earlier(Earlier::Confirmation(confirmation)) => &confirmation.reader,
        _ => unreachable!("a position is read from a confirmation"),
    }
}
