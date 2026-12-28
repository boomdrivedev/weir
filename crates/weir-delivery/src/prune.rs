//! `prune`: the done deliveries a deliverer's tables drop, by key and
//! number. The store's log keeps every event, so each reader's position
//! stays and no call is given fewer events after a prune
//! (a-prune-keeps-each-readers-position-and-the-logs-last-number). It
//! answers from the events alone, and drops none
//! (the-delivery-calls-are-functions-over-records-and-times).

use std::collections::HashSet;

use crate::calls::Refusal;
use crate::event::Numbered;
use crate::log::Log;
use crate::text::{Key, Number};

/// One done delivery a deliverer's tables drop: its key and its number in
/// the store's settled order.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Pruned {
    /// Its key.
    pub key: Key,
    /// Its number.
    pub number: Number,
}

/// `prune`: each delivery under a key of `keys`, by its key and its number,
/// in number order, once each: those its deliverer's tables drop
/// (a-prune-keeps-each-readers-position-and-the-logs-last-number). It drops
/// no event, and the deliverer's next call reads the store's log as before.
/// A delivery is done once each of its readers confirmed it: the reader's
/// position among the deliveries of that delivery's writer lies at or after
/// it, or the reader confirmed that key alone, since two writers recorded it.
/// No other writer's delivery, pending or confirmed, changes that.
///
/// It is refused naming `keys`, and the key, where a key is out of its
/// shape, no delivery is under it, or its delivery is not done, naming then
/// a reader whose position among that writer's deliveries lies before it;
/// and naming `number` where the events' numbers do not rise.
pub fn prune(events: &[Numbered], keys: &[&str]) -> Result<Vec<Pruned>, Refusal> {
    let keys = keys
        .iter()
        .map(|text| {
            Key::parse(text).map_err(|refused| {
                Refusal::new(
                    "keys",
                    format!("`{}`: {}", text.escape_debug(), refused.reason),
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let log = Log::read(events)?;
    for key in &keys {
        let held = log.delivery(key).ok_or_else(|| {
            Refusal::new("keys", format!("no delivery is recorded under `{key}`"))
        })?;
        let before = held
            .delivery
            .readers()
            .iter()
            .find(|reader| log.confirmed(&held, reader).is_none());
        if let Some(reader) = before {
            let at = log
                .position(reader, held.writer)
                .map_or(0, |position| position.number.get());
            return Err(Refusal::new(
                "keys",
                format!("`{key}` is not done: the position of `{reader}` lies before it, at {at}"),
            ));
        }
    }
    let gone: HashSet<&Key> = keys.iter().collect();
    Ok(log
        .deliveries()
        .filter(|held| gone.contains(held.delivery.key()))
        .map(|held| Pruned {
            key: held.delivery.key().clone(),
            number: held.number,
        })
        .collect())
}
