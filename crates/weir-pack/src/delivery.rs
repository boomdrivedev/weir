//! The delivery shape's cases: each holds, in its folder, `case.toml`,
//! naming its clauses, one delivery call with its arguments and what must
//! come of it; `start.rec`, the store's starting events in recutils, in the
//! majors weir-delivery reads, holding no number, which may be absent; and,
//! where the call adds events, `added.rec`, the events it adds in order. A
//! field the format does not name fails the read, naming the case and the
//! field.
//!
//! A case names exactly one thing that must come of its call: the events
//! added (`added.rec`); that the key is held (`held = true`, for `record`);
//! the reader's position by its number and key (`[position]`, for `deliver`
//! and `confirm`), where the delivery lies at or before it
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position);
//! the refusal, by its field and a phrase of its reason (`[refused]`); for
//! `pending`, each reader with its pending deliveries and the keys done (`done`
//! and `[[pending]]`); for `read_after`, the keys it gives and the last
//! number (`[read_after]`,
//! a-reader-with-storage-reads-the-log-after-its-position-through-read-after); or,
//! for `prune`, the keys of the deliveries it names (`[prune]`,
//! a-prune-keeps-each-readers-position-and-the-logs-last-number).
//!
//! A number a case writes is a place among the events its store holds, from
//! 1, and 0 before every event. The run gives the call the store's own
//! number of the event at that place, and reads each number of the answer
//! back as the place of the event its store gave that number, so one case
//! holds every store whose numbers rise, whatever they skip
//! (a-reader-keeps-its-own-position).
//!
//! The run holds a deliverer's store to the cases through its read and add
//! alone (weir-delivery-alone-spells-a-deliverys-records): a case runs
//! against weir's crate, through a store its caller hands it
//! (every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises).

use serde::Deserialize;
use std::collections::HashMap;
use toml::Value;

use weir_delivery::{
    json, rec, Confirmed, Delivered, Delivery, Event, Number, Numbered, Pending, Position, Pruned,
    ReadAfter, Recorded, Refusal, Store,
};

use crate::clauses::Clause;
use crate::pack::{Case, Pack, Shape};

/// The files a delivery case may hold.
const FILES: [&str; 3] = ["case.toml", "start.rec", "added.rec"];

/// A delivery case, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryCase {
    /// `delivery/<name>`.
    pub id: String,
    pub name: String,
    pub satisfies: Vec<Clause>,
    pub call: Call,
    /// The store's events before the call, in the order added.
    pub start: Vec<Event>,
    pub expected: Outcome,
}

/// The one delivery call a case makes, its arguments as the case writes
/// them, so the call parses them and a refusal names the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    Record {
        key: String,
        message: String,
        readers: Vec<String>,
        at: String,
        span: u64,
    },
    Deliver {
        key: String,
        reader: String,
        by: String,
        at: String,
        confirms: bool,
    },
    Confirm {
        key: String,
        reader: String,
        at: String,
    },
    Pending {
        now: String,
    },
    ReadAfter {
        /// A place among the store's events, 0 before every event.
        after: u64,
        reader: Option<String>,
    },
    Prune {
        keys: Vec<String>,
    },
}

impl Call {
    /// The call's name, as a case writes it under `call`.
    pub fn name(&self) -> &'static str {
        match self {
            Call::Record { .. } => "record",
            Call::Deliver { .. } => "deliver",
            Call::Confirm { .. } => "confirm",
            Call::Pending { .. } => "pending",
            Call::ReadAfter { .. } => "read_after",
            Call::Prune { .. } => "prune",
        }
    }
}

/// The one thing that must come of a case's call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The events the call adds, in order, after the starting events.
    Added(Vec<Event>),
    /// The key is held, the delivery the starting events hold under it
    /// standing
    /// (a-second-record-under-a-held-key-returns-the-delivery-that-stands).
    Held,
    /// The delivery lies at or before the reader's position: the place of
    /// the delivery the position is at, and its key
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    Position { number: u64, key: String },
    /// The refusal: its field, and a phrase its reason holds.
    Refused { field: String, reason_holds: String },
    /// What `pending` gives: each reader with deliveries pending, in order,
    /// and the keys done.
    Pending {
        readers: Vec<ExpectedReader>,
        done: Vec<String>,
    },
    /// What `read_after` gives: the keys of the deliveries after the position, in
    /// number order, and the place of the last number.
    ReadAfter { keys: Vec<String>, last: u64 },
    /// What `prune` gives: the keys of the deliveries it names, in number
    /// order.
    Pruned(Vec<String>),
}

/// One reader `pending` must give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedReader {
    pub reader: String,
    pub known: bool,
    pub deliveries: Vec<ExpectedDelivery>,
}

/// One delivery pending for a reader: its key, whether expired, and the ways of
/// its handovers to that reader, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedDelivery {
    pub key: String,
    pub expired: bool,
    pub delivered: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    satisfies: Vec<Value>,
    call: WrittenCall,
    held: Option<bool>,
    position: Option<WrittenPosition>,
    refused: Option<WrittenRefused>,
    done: Option<Vec<String>>,
    pending: Option<Vec<WrittenReader>>,
    read_after: Option<WrittenReadAfter>,
    prune: Option<WrittenPruned>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenCall {
    record: Option<WrittenRecord>,
    deliver: Option<WrittenDeliver>,
    confirm: Option<WrittenConfirm>,
    pending: Option<WrittenPending>,
    read_after: Option<WrittenReadAfterCall>,
    prune: Option<WrittenPrune>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenRecord {
    key: String,
    message: String,
    readers: Vec<String>,
    at: String,
    span: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenDeliver {
    key: String,
    reader: String,
    by: String,
    at: String,
    confirms: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenConfirm {
    key: String,
    reader: String,
    at: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenPending {
    now: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenReadAfterCall {
    after: u64,
    reader: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenPrune {
    keys: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenPosition {
    number: u64,
    key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenReadAfter {
    keys: Vec<String>,
    last: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenPruned {
    keys: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenRefused {
    field: String,
    reason_holds: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenReader {
    reader: String,
    known: bool,
    delivery: Vec<WrittenDelivery>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenDelivery {
    key: String,
    expired: bool,
    #[serde(default)]
    delivered: Vec<String>,
}

/// Reads the delivery case `case`, or names the case and why it does not
/// read: a field it fails on, no call or two, a file it holds that a
/// delivery case does not, events that do not read, no expectation or
/// two, or one its call cannot give.
pub fn read_delivery_case(case: &Case) -> Result<DeliveryCase, String> {
    let id = case.id();
    let refused = |why: String| format!("{id}: {why}");
    if let Some(stray) = case
        .files
        .keys()
        .find(|path| !FILES.contains(&path.as_str()))
    {
        return Err(refused(format!(
            "holds `{stray}`, which is no file of a delivery case: {}",
            FILES.join(", ")
        )));
    }
    let written: Written = toml::from_str(case.text("case.toml")?)
        .map_err(|error| refused(error.message().to_string()))?;
    let satisfies = written
        .satisfies
        .iter()
        .map(Clause::cited)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|why| refused(format!("`satisfies`: {why}")))?;
    if satisfies.is_empty() {
        return Err(refused("cites no clause in `satisfies`".into()));
    }
    let WrittenCall {
        record,
        deliver,
        confirm,
        pending,
        read_after,
        prune,
    } = written.call;
    let mut calls = Vec::new();
    calls.extend(record.map(|call| Call::Record {
        key: call.key,
        message: call.message,
        readers: call.readers,
        at: call.at,
        span: call.span,
    }));
    calls.extend(deliver.map(|call| Call::Deliver {
        key: call.key,
        reader: call.reader,
        by: call.by,
        at: call.at,
        confirms: call.confirms,
    }));
    calls.extend(confirm.map(|call| Call::Confirm {
        key: call.key,
        reader: call.reader,
        at: call.at,
    }));
    calls.extend(pending.map(|call| Call::Pending { now: call.now }));
    calls.extend(read_after.map(|call| Call::ReadAfter {
        after: call.after,
        reader: call.reader,
    }));
    calls.extend(prune.map(|call| Call::Prune { keys: call.keys }));
    let call =
        match <[Call; 1]>::try_from(calls) {
            Ok([call]) => call,
            Err(_) => return Err(refused(
                "names no call or more than one: exactly one of `call.record`, `call.deliver`, \
                 `call.confirm`, `call.pending`, `call.read_after` and `call.prune`"
                    .into(),
            )),
        };
    let events = |path: &str| -> Result<Option<Vec<Event>>, String> {
        match case.file(path) {
            None => Ok(None),
            Some(_) => rec::read(case.text(path)?)
                .map(Some)
                .map_err(|refusal| refused(format!("`{path}`: {refusal}"))),
        }
    };
    let start = events("start.rec")?.unwrap_or_default();
    let mut expected = Vec::new();
    if let Some(added) = events("added.rec")? {
        expected.push(Outcome::Added(added));
    }
    match written.held {
        Some(true) => expected.push(Outcome::Held),
        Some(false) => {
            return Err(refused(
                "`held` is false, and a case that expects the key held says `held = true`".into(),
            ))
        }
        None => {}
    }
    if let Some(position) = written.position {
        expected.push(Outcome::Position {
            number: position.number,
            key: position.key,
        });
    }
    if let Some(refusal) = written.refused {
        expected.push(Outcome::Refused {
            field: refusal.field,
            reason_holds: refusal.reason_holds,
        });
    }
    if written.done.is_some() || written.pending.is_some() {
        expected.push(Outcome::Pending {
            readers: written
                .pending
                .unwrap_or_default()
                .into_iter()
                .map(|pending| ExpectedReader {
                    reader: pending.reader,
                    known: pending.known,
                    deliveries: pending
                        .delivery
                        .into_iter()
                        .map(|delivery| ExpectedDelivery {
                            key: delivery.key,
                            expired: delivery.expired,
                            delivered: delivery.delivered,
                        })
                        .collect(),
                })
                .collect(),
            done: written.done.unwrap_or_default(),
        });
    }
    if let Some(read_after) = written.read_after {
        expected.push(Outcome::ReadAfter {
            keys: read_after.keys,
            last: read_after.last,
        });
    }
    if let Some(pruned) = written.prune {
        expected.push(Outcome::Pruned(pruned.keys));
    }
    let expected = match <[Outcome; 1]>::try_from(expected) {
        Ok([outcome]) => outcome,
        Err(_) => {
            return Err(refused(
                "names no expectation or more than one: exactly one of `added.rec`, `held`, \
                 `[position]`, `[refused]`, `done` with `[[pending]]`, `[read_after]` and `[prune]`"
                    .into(),
            ))
        }
    };
    let fits = match (&call, &expected) {
        (_, Outcome::Refused { .. }) => true,
        (Call::Pending { .. }, expected) => matches!(expected, Outcome::Pending { .. }),
        (Call::Record { .. }, expected) => matches!(expected, Outcome::Added(_) | Outcome::Held),
        (Call::Deliver { .. } | Call::Confirm { .. }, expected) => {
            matches!(expected, Outcome::Added(_) | Outcome::Position { .. })
        }
        (Call::ReadAfter { .. }, expected) => matches!(expected, Outcome::ReadAfter { .. }),
        (Call::Prune { .. }, expected) => matches!(expected, Outcome::Pruned(_)),
    };
    if !fits {
        return Err(refused(format!(
            "expects what `{}` never gives",
            call.name()
        )));
    }
    Ok(DeliveryCase {
        id: id.clone(),
        name: case.name.clone(),
        satisfies,
        call,
        start,
        expected,
    })
}

/// What a case's call answered, each number read back as a place.
enum Answer {
    Add(Vec<Event>),
    Held { place: u64, delivery: Delivery },
    Position(Position),
    Refused(Refusal),
    Pending(Pending),
    ReadAfter(ReadAfter),
    Pruned(Vec<Pruned>),
}

impl Answer {
    fn said(&self) -> String {
        match self {
            Answer::Add(events) => format!("{} events to add", events.len()),
            Answer::Held { .. } => "the key held".into(),
            Answer::Position(position) => format!(
                "the reader's position at {}, by `{}`",
                position.number, position.key
            ),
            Answer::Refused(refusal) => format!("a refusal, {refusal}"),
            Answer::Pending(_) => "what is pending".into(),
            Answer::ReadAfter(_) => "what lies after the position".into(),
            Answer::Pruned(pruned) => format!("{} deliveries to drop", pruned.len()),
        }
    }
}

impl Outcome {
    fn said(&self) -> String {
        match self {
            Outcome::Added(events) => format!("{} events added", events.len()),
            Outcome::Held => "the key held".into(),
            Outcome::Position { number, key } => {
                format!("the reader's position at {number}, by `{key}`")
            }
            Outcome::Refused {
                field,
                reason_holds,
            } => format!("`{field}` refused for a reason holding \"{reason_holds}\""),
            Outcome::Pending { .. } => "what is pending".into(),
            Outcome::ReadAfter { .. } => "what lies after the position".into(),
            Outcome::Pruned(keys) => format!("{} deliveries to drop", keys.len()),
        }
    }
}

/// The places of a store's events, read once: each event's number by its
/// place, from 1, and each place by its number, 0 before every event.
struct Places {
    numbers: Vec<u64>,
    places: HashMap<u64, u64>,
}

impl Places {
    fn of(read: &[Numbered]) -> Places {
        let numbers: Vec<u64> = read.iter().map(|numbered| numbered.number.get()).collect();
        let mut places = HashMap::from([(0, 0)]);
        for (place, number) in numbers.iter().enumerate() {
            places.insert(*number, place as u64 + 1);
        }
        Places { numbers, places }
    }

    /// The store's number of the event at `place`, 0 before every event; or
    /// what is wrong where `place` lies past every event.
    fn number(&self, place: u64) -> Result<u64, String> {
        match place {
            0 => Ok(0),
            place => self
                .numbers
                .get(place as usize - 1)
                .copied()
                .ok_or_else(|| {
                    format!(
                        "the case names the place {place}, and the store holds {} events",
                        self.numbers.len()
                    )
                }),
        }
    }

    /// The place of the event its store numbered `number`, 0 for 0.
    fn place(&self, number: u64) -> u64 {
        self.places[&number]
    }

    fn placed(&self, number: Number) -> Number {
        Number::new(self.place(number.get())).expect("an event's place is from 1")
    }
}

/// What is wrong with a store's numbers where they do not rise in its
/// order, naming `number`.
fn not_rising(read: &[Numbered]) -> Option<String> {
    read.windows(2).find_map(|pair| {
        let [before, after] = pair else {
            unreachable!("a window of two")
        };
        (after.number <= before.number).then(|| {
            format!(
                "`number`: the store numbers an event {} after one numbered {}, and its numbers rise in its order",
                after.number, before.number
            )
        })
    })
}

/// The call `case` makes, with weir's crate, over `read`, the store's
/// events, its numbers read back as places by `places`; or what is wrong
/// where the case names a place past every event.
fn answer(call: &Call, read: &[Numbered], places: &Places) -> Result<Answer, String> {
    let answered = match call {
        Call::Record {
            key,
            message,
            readers,
            at,
            span,
        } => {
            let readers: Vec<&str> = readers.iter().map(String::as_str).collect();
            weir_delivery::record(read, key, message, &readers, at, *span).map(|recorded| {
                match recorded {
                    Recorded::Add(delivery) => Answer::Add(vec![delivery.into()]),
                    Recorded::Held { number, delivery } => Answer::Held {
                        place: places.place(number.get()),
                        delivery,
                    },
                }
            })
        }
        Call::Deliver {
            key,
            reader,
            by,
            at,
            confirms,
        } => weir_delivery::deliver(read, key, reader, by, at, *confirms).map(|delivered| {
            match delivered {
                Delivered::Add(add) => Answer::Add(add),
                Delivered::AlreadyConfirmed(position) => Answer::Position(position),
            }
        }),
        Call::Confirm { key, reader, at } => {
            weir_delivery::confirm(read, key, reader, at).map(|confirmed| match confirmed {
                Confirmed::Add(add) => Answer::Add(add),
                Confirmed::AlreadyConfirmed(position) => Answer::Position(position),
            })
        }
        Call::Pending { now } => weir_delivery::pending(read, now).map(Answer::Pending),
        Call::ReadAfter { after, reader } => {
            let after = places.number(*after)?;
            weir_delivery::read_after(read, after, reader.as_deref()).map(Answer::ReadAfter)
        }
        Call::Prune { keys } => {
            let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
            weir_delivery::prune(read, &keys).map(Answer::Pruned)
        }
    };
    Ok(match answered.unwrap_or_else(Answer::Refused) {
        Answer::Position(position) => Answer::Position(Position {
            number: places.placed(position.number),
            ..position
        }),
        Answer::ReadAfter(mut read_after) => {
            for delivery in &mut read_after.deliveries {
                delivery.number = places.placed(delivery.number);
            }
            read_after.last = places.place(read_after.last);
            Answer::ReadAfter(read_after)
        }
        Answer::Pending(mut pending) => {
            for reader in &mut pending.readers {
                for delivery in &mut reader.deliveries {
                    delivery.number = places.placed(delivery.number);
                }
            }
            for position in &mut pending.positions {
                position.number = places.placed(position.number);
            }
            Answer::Pending(pending)
        }
        Answer::Pruned(pruned) => Answer::Pruned(
            pruned
                .into_iter()
                .map(|pruned| Pruned {
                    number: places.placed(pruned.number),
                    ..pruned
                })
                .collect(),
        ),
        answer => answer,
    })
}

/// Each event of `expected` a store did not read back as written, and
/// each it read back that is not expected, by its JSON line.
fn differences(expected: &[Event], read: &[Numbered]) -> Vec<String> {
    let read: Vec<Event> = read.iter().map(|numbered| numbered.event.clone()).collect();
    differences_said(
        expected,
        &read,
        |event| json::write(event),
        [
            "not read back",
            "not expected",
            "read back in another order than added",
        ],
    )
}

/// Each item of `expected` that `gave` does not hold, and each it holds
/// that is not expected, as `shown`, in `words`: what an item missing is,
/// what one not expected is, and what the same items in another order are.
fn differences_said<T: PartialEq>(
    expected: &[T],
    gave: &[T],
    shown: impl Fn(&T) -> String,
    words: [&str; 3],
) -> Vec<String> {
    let [missing, extra, order] = words;
    let mut unmatched: Vec<Option<&T>> = gave.iter().map(Some).collect();
    let mut said = Vec::new();
    for item in expected {
        match unmatched.iter().position(|left| *left == Some(item)) {
            Some(at) => unmatched[at] = None,
            None => said.push(format!("{missing}: {}", shown(item))),
        }
    }
    said.extend(
        unmatched
            .into_iter()
            .flatten()
            .map(|item| format!("{extra}: {}", shown(item))),
    );
    if said.is_empty() && expected != gave {
        said.push(order.into());
    }
    said
}
/// What `pending` gave, in the case's terms.
fn as_expected(pending: &Pending) -> (Vec<ExpectedReader>, Vec<String>) {
    let readers = pending
        .readers
        .iter()
        .map(|pending| ExpectedReader {
            reader: pending.reader.to_string(),
            known: pending.known,
            deliveries: pending
                .deliveries
                .iter()
                .map(|pending| ExpectedDelivery {
                    key: pending.delivery.key().to_string(),
                    expired: pending.expired,
                    delivered: pending
                        .handovers
                        .iter()
                        .map(|handover| handover.by.to_string())
                        .collect(),
                })
                .collect(),
        })
        .collect();
    let done = pending.done.iter().map(ToString::to_string).collect();
    (readers, done)
}

/// Readers with deliveries pending, in words: each with whether its name is known and each
/// delivery's key, pending or expired, and the ways it was delivered.
fn said_of(readers: &[ExpectedReader]) -> String {
    if readers.is_empty() {
        return "no reader".into();
    }
    readers
        .iter()
        .map(|reader| {
            let deliveries: Vec<String> = reader
                .deliveries
                .iter()
                .map(|delivery| {
                    let mut said = format!(
                        "`{}` {}",
                        delivery.key,
                        if delivery.expired {
                            "expired"
                        } else {
                            "pending"
                        }
                    );
                    if !delivery.delivered.is_empty() {
                        said.push_str(&format!(", delivered by {}", delivery.delivered.join(", ")));
                    }
                    said
                })
                .collect();
            format!(
                "`{}`, {}: {}",
                reader.reader,
                if reader.known { "known" } else { "not known" },
                deliveries.join("; ")
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Runs `case` through `store`, an empty store its caller hands it: adds
/// the starting events and reads them back, makes the case's call with
/// weir's crate over what it read, each place the case names given as the
/// store's own number, adds what the call gives to add, and reads the store
/// back. Compares the events read back with the starting events followed by
/// those the case expects added, event by event, and the answer, each
/// number read back as its place, with the case's: a position, a read after
/// a position or the deliveries pruned among them; or names every
/// difference, an event by its JSON line, and a store whose numbers do not
/// rise (weir-delivery-alone-spells-a-deliverys-records,
/// a-reader-keeps-its-own-position).
pub fn run_delivery_case<S: Store>(case: &DeliveryCase, store: &mut S) -> Result<(), Vec<String>> {
    let mut said: Vec<String> = Vec::new();
    let mut say = |difference: String| {
        if !said.contains(&difference) {
            said.push(difference);
        }
    };
    if let Err(error) = store.add(&case.start) {
        return Err(vec![format!(
            "the store's add of the starting events failed: {error}"
        )]);
    }
    let read = match store.read() {
        Ok(read) => read,
        Err(error) => return Err(vec![format!("the store's read failed: {error}")]),
    };
    differences(&case.start, &read)
        .into_iter()
        .for_each(&mut say);
    if let Some(wrong) = not_rising(&read) {
        say(wrong);
        return Err(said);
    }
    let places = Places::of(&read);
    let answer = match answer(&case.call, &read, &places) {
        Ok(answer) => answer,
        Err(wrong) => {
            say(wrong);
            return Err(said);
        }
    };
    if let Answer::Add(add) = &answer {
        if let Err(error) = store.add(add) {
            say(format!(
                "the store's add of what `{}` gave failed: {error}",
                case.call.name()
            ));
            return Err(said);
        }
    }
    let mut expected = case.start.clone();
    if let Outcome::Added(added) = &case.expected {
        expected.extend(added.iter().cloned());
    }
    match store.read() {
        Ok(read) => {
            differences(&expected, &read).into_iter().for_each(&mut say);
            if let Some(wrong) = not_rising(&read) {
                say(wrong);
            }
        }
        Err(error) => say(format!("the store's read failed: {error}")),
    }
    let call = case.call.name();
    match (&case.expected, &answer) {
        (Outcome::Added(_), Answer::Add(_)) => {}
        (Outcome::Held, Answer::Held { place, delivery }) => {
            let Call::Record { key, .. } = &case.call else {
                unreachable!("a case expecting the key held makes `record`")
            };
            let standing = case
                .start
                .iter()
                .enumerate()
                .find_map(|(at, event)| match event {
                    Event::Delivery(standing) if standing.key().as_str() == key => {
                        Some((at as u64 + 1, standing))
                    }
                    _ => None,
                });
            if standing != Some((*place, delivery)) {
                say(format!(
                    "`record` held the key with {} at {place}, and the starting events hold {}",
                    json::write(&Event::Delivery(delivery.clone())),
                    standing.map_or("no delivery under it".into(), |(at, standing)| format!(
                        "{} at {at}",
                        json::write(&Event::Delivery(standing.clone()))
                    ))
                ));
            }
        }
        (Outcome::Position { number, key }, Answer::Position(position)) => {
            if position.number.get() != *number || position.key.as_str() != key {
                say(format!(
                    "`{call}` gave {}, and the case expects {}",
                    answer.said(),
                    case.expected.said()
                ));
            }
        }
        (Outcome::ReadAfter { keys, last }, Answer::ReadAfter(read_after)) => {
            let gave: Vec<String> = read_after
                .deliveries
                .iter()
                .map(|delivery| delivery.event.key().to_string())
                .collect();
            if gave != *keys {
                say(format!(
                    "`read_after` gave [{}], and the case expects [{}]",
                    gave.join(", "),
                    keys.join(", ")
                ));
            }
            if read_after.last != *last {
                say(format!(
                    "`read_after` gave the last number {}, and the case expects {last}",
                    read_after.last
                ));
            }
        }
        (Outcome::Pruned(expected), Answer::Pruned(pruned)) => {
            let gave: Vec<String> = pruned.iter().map(|pruned| pruned.key.to_string()).collect();
            differences_said(
                expected,
                &gave,
                |key| format!("`{key}`"),
                [
                    "`prune` did not name",
                    "`prune` named, and the case does not",
                    "`prune` named the keys in another order than the case",
                ],
            )
            .into_iter()
            .for_each(&mut say);
        }
        (
            Outcome::Refused {
                field,
                reason_holds,
            },
            Answer::Refused(refusal),
        ) => {
            if refusal.field != *field || !refusal.reason.contains(reason_holds.as_str()) {
                say(format!(
                    "`{call}` gave a refusal, {refusal}, and the case expects {}",
                    case.expected.said()
                ));
            }
        }
        (Outcome::Pending { readers, done }, Answer::Pending(pending)) => {
            let (gave, gave_done) = as_expected(pending);
            if gave != *readers {
                say(format!(
                    "`pending` gave {}, and the case expects {}",
                    said_of(&gave),
                    said_of(readers)
                ));
            }
            if gave_done != *done {
                say(format!(
                    "`pending` gave done [{}], and the case expects [{}]",
                    gave_done.join(", "),
                    done.join(", ")
                ));
            }
        }
        (expected, answer) => say(format!(
            "`{call}` gave {}, and the case expects {}",
            answer.said(),
            expected.said()
        )),
    }
    if said.is_empty() {
        Ok(())
    } else {
        Err(said)
    }
}

/// Runs every delivery case of `pack`, each through a fresh store from
/// `make`, and gives each case's name, `delivery/<name>`, with its
/// verdict; a case that does not read fails, saying why. A
/// deliverer calls it in its own tests over its own store, with
/// `Pack::embedded()`.
pub fn conform_deliveries<S: Store>(
    pack: &Pack,
    mut make: impl FnMut() -> S,
) -> Vec<(String, Result<(), Vec<String>>)> {
    pack.cases(Shape::Delivery)
        .iter()
        .map(|case| match read_delivery_case(case) {
            Err(why) => (case.id(), Err(vec![why])),
            Ok(read) => {
                let verdict = run_delivery_case(&read, &mut make());
                (read.id, verdict)
            }
        })
        .collect()
}
