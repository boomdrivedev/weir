//! The events a call is given, read once into what every call reads. The
//! crate keeps no log of its own: each event is counted at the number its
//! store gives it, whatever numbers lie between
//! (a-reader-keeps-its-own-position, a-deliverys-records-name-four-formats).
//! Events whose numbers do not rise in the order given are refused, naming
//! `number`.
//!
//! It holds the first delivery under each key in the store's order, a later
//! one under that key passed over
//! (a-delivery-is-recorded-once-per-key-and-never-changes,
//! a-second-record-under-a-held-key-returns-the-delivery-that-stands); each
//! reader's position, the highest number among the deliveries its
//! confirmations name by key, where the delivery lies before the
//! confirmation and names its reader, any other confirmation passed over
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position);
//! each handover by its key and reader; each known name; and the number of
//! the last event given.

use std::collections::{HashMap, HashSet};

use crate::calls::Refusal;
use crate::event::{Confirmation, Delivery, Event, Handover, Numbered, Position};
use crate::text::{Key, Number, Reader};

/// The events a call is given, read once.
pub(crate) struct Log<'a> {
    /// The first delivery under each key, with its number, in number order.
    deliveries: Vec<(Number, &'a Delivery)>,
    /// Each key's place in `deliveries`.
    keys: HashMap<&'a Key, usize>,
    /// Each reader's position, in the order its confirmation was added.
    positions: Vec<Position>,
    /// Each reader's place in `positions`.
    readers: HashMap<&'a Reader, usize>,
    /// Each handover by its key and reader, in the order added.
    handovers: HashMap<(&'a Key, &'a Reader), Vec<&'a Handover>>,
    known: HashSet<&'a Reader>,
    /// The number of the last event given, 0 where none is.
    last: u64,
}

/// A reader's standing confirmation: the number of the delivery it names,
/// its own number, and the confirmation.
type Standing<'a> = (Number, Number, &'a Confirmation);

impl<'a> Log<'a> {
    /// What `events` hold; or a refusal naming `number` where a number does
    /// not rise past the one before it.
    pub(crate) fn read(events: &'a [Numbered]) -> Result<Log<'a>, Refusal> {
        let mut before: Option<Number> = None;
        let mut deliveries: Vec<(Number, &'a Delivery)> = Vec::new();
        let mut keys: HashMap<&'a Key, usize> = HashMap::new();
        let mut standing: HashMap<&'a Reader, Standing<'a>> = HashMap::new();
        let mut handovers: HashMap<(&'a Key, &'a Reader), Vec<&'a Handover>> = HashMap::new();
        let mut known = HashSet::new();
        for Numbered { number, event } in events {
            let number = *number;
            if let Some(previous) = before {
                if number <= previous {
                    return Err(Refusal::new(
                        "number",
                        format!(
                            "{number} follows {previous}, and a store's numbers rise in its order"
                        ),
                    ));
                }
            }
            before = Some(number);
            match event {
                Event::Delivery(delivery) => {
                    if !keys.contains_key(delivery.key()) {
                        keys.insert(delivery.key(), deliveries.len());
                        deliveries.push((number, delivery));
                    }
                }
                Event::Handover(handover) => handovers
                    .entry((&handover.key, &handover.reader))
                    .or_default()
                    .push(handover),
                Event::Confirmation(confirmation) => {
                    let Some(&place) = keys.get(&confirmation.key) else {
                        continue;
                    };
                    let (delivered, delivery) = deliveries[place];
                    if !delivery.readers().contains(&confirmation.reader) {
                        continue;
                    }
                    match standing.get(&confirmation.reader) {
                        Some(&(at, _, _)) if at >= delivered => {}
                        _ => {
                            standing
                                .insert(&confirmation.reader, (delivered, number, confirmation));
                        }
                    }
                }
                Event::Known(name) => {
                    known.insert(&name.reader);
                }
            }
        }
        let mut standing: Vec<(&'a Reader, Standing<'a>)> = standing.into_iter().collect();
        standing.sort_by_key(|(_, (_, added, _))| *added);
        let readers = standing
            .iter()
            .enumerate()
            .map(|(place, (reader, _))| (*reader, place))
            .collect();
        let positions = standing
            .into_iter()
            .map(|(_, (number, _, confirmation))| Position {
                reader: confirmation.reader.clone(),
                number,
                key: confirmation.key.clone(),
                at: confirmation.at.clone(),
            })
            .collect();
        Ok(Log {
            deliveries,
            keys,
            positions,
            readers,
            handovers,
            known,
            last: before.map_or(0, Number::get),
        })
    }

    /// The delivery under `key`, the first under it in the store's order,
    /// with its number.
    pub(crate) fn delivery(&self, key: &Key) -> Option<(Number, &'a Delivery)> {
        self.keys.get(key).map(|&place| self.deliveries[place])
    }

    /// The delivery under `key`, with its number, where `reader` is one of
    /// its readers; or a refusal naming `key` when no delivery is under it,
    /// or `reader` when the delivery does not name it.
    pub(crate) fn delivery_to(
        &self,
        key: &Key,
        reader: &Reader,
    ) -> Result<(Number, &'a Delivery), Refusal> {
        let (number, delivery) = self
            .delivery(key)
            .ok_or_else(|| Refusal::new("key", format!("no delivery is recorded under `{key}`")))?;
        if !delivery.readers().contains(reader) {
            return Err(Refusal::new(
                "reader",
                format!("`{reader}` is not a reader of `{key}`"),
            ));
        }
        Ok((number, delivery))
    }

    /// Every delivery, the first under each key, with its number, in number
    /// order.
    pub(crate) fn deliveries(&self) -> impl Iterator<Item = (Number, &'a Delivery)> + '_ {
        self.deliveries.iter().copied()
    }

    /// Every delivery numbered after `after`, with its number, in number
    /// order.
    pub(crate) fn after(&self, after: u64) -> impl Iterator<Item = (Number, &'a Delivery)> + '_ {
        let from = self
            .deliveries
            .partition_point(|(number, _)| number.get() <= after);
        self.deliveries[from..].iter().copied()
    }

    /// `reader`'s position, where the events hold one.
    pub(crate) fn position(&self, reader: &Reader) -> Option<&Position> {
        self.readers
            .get(reader)
            .map(|&place| &self.positions[place])
    }

    /// `reader`'s position where it lies at or after the delivery numbered
    /// `number`: the reader has confirmed that delivery, or a later one.
    pub(crate) fn confirmed(&self, number: Number, reader: &Reader) -> Option<&Position> {
        self.position(reader)
            .filter(|position| position.number >= number)
    }

    /// Each reader's position, in the order its confirmation was added.
    pub(crate) fn positions(&self) -> &[Position] {
        &self.positions
    }

    /// Each handover of the delivery under `key` to `reader`, in the order
    /// added.
    pub(crate) fn handovers<'s>(&'s self, key: &'s Key, reader: &'s Reader) -> &'s [&'a Handover] {
        let handovers: &'s HashMap<(&'s Key, &'s Reader), Vec<&'a Handover>> = &self.handovers;
        handovers
            .get(&(key, reader))
            .map_or(&[], |found| found.as_slice())
    }

    /// Whether a `weir-known/1` event names `reader`.
    pub(crate) fn known(&self, reader: &Reader) -> bool {
        self.known.contains(reader)
    }

    /// The number of the last event given, 0 where none is.
    pub(crate) fn last(&self) -> u64 {
        self.last
    }
}
