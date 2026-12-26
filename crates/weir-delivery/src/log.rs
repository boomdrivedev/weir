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
//! reader's position among each writer's deliveries, the highest number
//! among those its confirmations name by key, where the delivery lies before
//! the confirmation and names its reader, any other confirmation passed over
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position);
//! each delivery a reader confirmed alone, since two writers had recorded its
//! key before the confirmation; each handover by its key and reader; each
//! known name; and the number of the last event given.

use std::collections::{HashMap, HashSet};

use crate::calls::Refusal;
use crate::event::{Confirmation, Delivery, Event, Handover, Numbered, Position};
use crate::text::{Key, Number, Reader};

/// The first delivery under a key, with its number and its writer.
#[derive(Clone, Copy)]
pub(crate) struct Held<'a> {
    pub(crate) number: Number,
    pub(crate) writer: &'a str,
    pub(crate) delivery: &'a Delivery,
}

/// The events a call is given, read once.
pub(crate) struct Log<'a> {
    /// The first delivery under each key, in number order.
    deliveries: Vec<Held<'a>>,
    /// Each key's place in `deliveries`.
    keys: HashMap<&'a Key, usize>,
    /// Each reader's position among each writer's deliveries, in the order
    /// its confirmation was added.
    positions: Vec<Position>,
    /// The place in `positions` of each reader and writer.
    places: HashMap<(&'a Reader, &'a str), usize>,
    /// Each delivery a reader confirmed alone, by its key and reader: the
    /// first such confirmation.
    alone: HashMap<(&'a Key, &'a Reader), Position>,
    /// Each handover by its key and reader, in the order added.
    handovers: HashMap<(&'a Key, &'a Reader), Vec<&'a Handover>>,
    known: HashSet<&'a Reader>,
    /// The number of the last event given, 0 where none is.
    last: u64,
}

/// A reader's standing confirmation among one writer's deliveries: the
/// delivery it names, its own number, and the confirmation.
type Standing<'a> = (Held<'a>, Number, &'a Confirmation);

/// Where `confirmation` of `held` puts its reader.
fn position(held: Held, confirmation: &Confirmation) -> Position {
    Position {
        reader: confirmation.reader.clone(),
        writer: held.writer.to_string(),
        number: held.number,
        key: confirmation.key.clone(),
        at: confirmation.at.clone(),
    }
}

impl<'a> Log<'a> {
    /// What `events` hold; or a refusal naming `number` where a number does
    /// not rise past the one before it.
    pub(crate) fn read(events: &'a [Numbered]) -> Result<Log<'a>, Refusal> {
        let mut before: Option<Number> = None;
        let mut deliveries: Vec<Held<'a>> = Vec::new();
        let mut keys: HashMap<&'a Key, usize> = HashMap::new();
        // The keys that two writers recorded, as far as the events are read.
        let mut of_two: HashSet<&'a Key> = HashSet::new();
        let mut standing: HashMap<(&'a Reader, &'a str), Standing<'a>> = HashMap::new();
        let mut alone: HashMap<(&'a Key, &'a Reader), Position> = HashMap::new();
        let mut handovers: HashMap<(&'a Key, &'a Reader), Vec<&'a Handover>> = HashMap::new();
        let mut known = HashSet::new();
        for Numbered {
            number,
            writer,
            event,
        } in events
        {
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
                Event::Delivery(delivery) => match keys.get(delivery.key()) {
                    None => {
                        keys.insert(delivery.key(), deliveries.len());
                        deliveries.push(Held {
                            number,
                            writer,
                            delivery,
                        });
                    }
                    Some(&place) => {
                        if deliveries[place].writer != writer {
                            of_two.insert(delivery.key());
                        }
                    }
                },
                Event::Handover(handover) => handovers
                    .entry((&handover.key, &handover.reader))
                    .or_default()
                    .push(handover),
                Event::Confirmation(confirmation) => {
                    let Some(&place) = keys.get(&confirmation.key) else {
                        continue;
                    };
                    let held = deliveries[place];
                    if !held.delivery.readers().contains(&confirmation.reader) {
                        continue;
                    }
                    // Its reader read one of the two, and nobody says which:
                    // a position would take the other writer's earlier
                    // deliveries too, unread. A second writer's event that
                    // settles after the confirmation moves nothing back.
                    if of_two.contains(&confirmation.key) {
                        alone
                            .entry((&confirmation.key, &confirmation.reader))
                            .or_insert_with(|| position(held, confirmation));
                        continue;
                    }
                    let place = (&confirmation.reader, held.writer);
                    match standing.get(&place) {
                        Some((at, _, _)) if at.number >= held.number => {}
                        _ => {
                            standing.insert(place, (held, number, confirmation));
                        }
                    }
                }
                Event::Known(name) => {
                    known.insert(&name.reader);
                }
            }
        }
        let mut standing: Vec<Standing<'a>> = standing.into_values().collect();
        standing.sort_by_key(|(_, added, _)| *added);
        let places = standing
            .iter()
            .enumerate()
            .map(|(place, (held, _, confirmation))| ((&confirmation.reader, held.writer), place))
            .collect();
        let positions = standing
            .into_iter()
            .map(|(held, _, confirmation)| position(held, confirmation))
            .collect();
        Ok(Log {
            deliveries,
            keys,
            positions,
            places,
            alone,
            handovers,
            known,
            last: before.map_or(0, Number::get),
        })
    }

    /// The delivery under `key`, the first under it in the store's order.
    pub(crate) fn delivery(&self, key: &Key) -> Option<Held<'a>> {
        self.keys.get(key).map(|&place| self.deliveries[place])
    }

    /// The delivery under `key`, where `reader` is one of its readers; or a
    /// refusal naming `key` when no delivery is under it, or `reader` when
    /// the delivery does not name it.
    pub(crate) fn delivery_to(&self, key: &Key, reader: &Reader) -> Result<Held<'a>, Refusal> {
        let held = self
            .delivery(key)
            .ok_or_else(|| Refusal::new("key", format!("no delivery is recorded under `{key}`")))?;
        if !held.delivery.readers().contains(reader) {
            return Err(Refusal::new(
                "reader",
                format!("`{reader}` is not a reader of `{key}`"),
            ));
        }
        Ok(held)
    }

    /// Every delivery, the first under each key, in number order.
    pub(crate) fn deliveries(&self) -> impl Iterator<Item = Held<'a>> + '_ {
        self.deliveries.iter().copied()
    }

    /// Every delivery numbered after `after`, in number order.
    pub(crate) fn after(&self, after: u64) -> impl Iterator<Item = Held<'a>> + '_ {
        let from = self
            .deliveries
            .partition_point(|held| held.number.get() <= after);
        self.deliveries[from..].iter().copied()
    }

    /// `reader`'s position among the deliveries of `writer`, where the
    /// events hold one.
    pub(crate) fn position<'s>(
        &'s self,
        reader: &'s Reader,
        writer: &'s str,
    ) -> Option<&'s Position> {
        let places: &'s HashMap<(&'s Reader, &'s str), usize> = &self.places;
        places
            .get(&(reader, writer))
            .map(|&place| &self.positions[place])
    }

    /// Where `reader` confirmed `held`: its position among the deliveries of
    /// `held`'s writer, where that lies at or after `held`, so the reader
    /// has confirmed it or a later one of that writer; else its confirmation
    /// of `held` alone, where the events hold one.
    pub(crate) fn confirmed<'s>(
        &'s self,
        held: &Held<'s>,
        reader: &'s Reader,
    ) -> Option<&'s Position> {
        let alone: &'s HashMap<(&'s Key, &'s Reader), Position> = &self.alone;
        self.position(reader, held.writer)
            .filter(|position| position.number >= held.number)
            .or_else(|| alone.get(&(held.delivery.key(), reader)))
    }

    /// Each reader's position among each writer's deliveries, in the order
    /// its confirmation was added.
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
