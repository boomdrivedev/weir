//! The crate's tests of its logic, as units: each starts no process, no
//! git and no network (logic-is-tested-as-units-and-few-tests-run-the-binary).

use crate::{Event, Number, Numbered};

mod confirm;
mod definitions;
mod deliver;
mod delivery;
mod json;
mod pending;
mod properties;
mod prune;
mod read_after;
mod rec;
mod record;
mod text;
mod writers;

/// The writer of every event of a log with one writer.
const WRITER: &str = "local";

/// `event` numbered `number`, as a store with one writer gives it.
fn at(number: u64, event: impl Into<Event>) -> Numbered {
    by(WRITER, number, event)
}

/// `event` of `writer` numbered `number`, as a store gives it.
fn by(writer: &str, number: u64, event: impl Into<Event>) -> Numbered {
    Numbered {
        number: Number::new(number).unwrap(),
        writer: writer.to_string(),
        event: event.into(),
    }
}

/// `events` numbered by their place, from 1, as a store numbering its
/// events one apart gives them.
fn numbered(events: impl IntoIterator<Item = Event>) -> Vec<Numbered> {
    events
        .into_iter()
        .enumerate()
        .map(|(place, event)| at(place as u64 + 1, event))
        .collect()
}

/// `events` with `add` committed after them, each numbered one past the
/// last, as a store numbering its events one apart commits them.
fn commit(events: &mut Vec<Numbered>, add: impl IntoIterator<Item = Event>) {
    for event in add {
        let next = events.last().map_or(1, |last| last.number.get() + 1);
        events.push(at(next, event));
    }
}
