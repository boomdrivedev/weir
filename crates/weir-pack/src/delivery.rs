//! The delivery shape's cases: each holds, in its folder, `case.toml`,
//! naming its clauses, one delivery call with its arguments and what must
//! come of it; `start.rec`, the store's starting records in recutils, of
//! any major weir-delivery reads, which may be absent; where the call adds
//! records, `added.rec`, the records it adds in order; and, where the call
//! is `trim`, `kept.rec`, the records that stay. A field the format does
//! not name fails the read, naming the case and the field.
//!
//! A case names exactly one thing that must come of its call: the records
//! added (`added.rec`); that the key is held (`held = true`, for `record`);
//! the reader's position by its sequence number and key (`[position]`, for `dispatch`
//! and `confirm`), where the delivery lies at or before it
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position);
//! the refusal, by its field and a phrase of its reason (`[refused]`); for
//! `pending`, each reader with its pending deliveries and the keys complete (`complete`
//! and `[[pending]]`); for `read_after`, the keys it gives and the log's last
//! sequence number (`[read_after]`,
//! a-reader-with-storage-reads-the-log-after-its-position-through-read-after); or,
//! for `trim`, the records that stay (`kept.rec`,
//! a-trim-keeps-each-readers-position-and-the-logs-last-sequence-number).
//!
//! The run holds a deliverer's store to the cases through its read and add
//! alone (weir-delivery-alone-spells-a-deliverys-records): a case runs
//! against weir's crate, through a store its caller hands it
//! (every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises).

use serde::Deserialize;
use toml::Value;
use weir_delivery::{
    json, rec, Confirmation, Confirmed, Delivery, Dispatched, Pending, ReadAfter, Record, Recorded,
    Refusal, Store,
};

use crate::clauses::Clause;
use crate::pack::{Case, Pack, Shape};

/// The files a delivery case may hold.
const FILES: [&str; 4] = ["case.toml", "start.rec", "added.rec", "kept.rec"];

/// A delivery case, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryCase {
    /// `delivery/<name>`.
    pub id: String,
    pub name: String,
    pub satisfies: Vec<Clause>,
    pub call: Call,
    /// The store's records before the call, in the order added.
    pub start: Vec<Record>,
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
            Call::Deliver { .. } => "dispatch",
            Call::Confirm { .. } => "confirm",
            Call::Pending { .. } => "pending",
            Call::ReadAfter { .. } => "read_after",
            Call::Prune { .. } => "trim",
        }
    }
}

/// The one thing that must come of a case's call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The records the call adds, in order, after the starting records.
    Added(Vec<Record>),
    /// The key is held, the delivery the starting records hold under it
    /// standing
    /// (a-second-record-under-a-held-key-returns-the-delivery-that-stands).
    Held,
    /// The delivery lies at or before the reader's position: the
    /// position's sequence number and the key it was confirmed by
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    Position { sequence: u64, key: String },
    /// The refusal: its field, and a phrase its reason holds.
    Refused { field: String, reason_holds: String },
    /// What `pending` gives: each reader with deliveries pending, in order,
    /// and the keys complete.
    Pending {
        readers: Vec<ExpectedReader>,
        complete: Vec<String>,
    },
    /// What `read_after` gives: the keys of the deliveries after the position, in
    /// sequence order, and the log's last sequence number.
    ReadAfter { keys: Vec<String>, last: u64 },
    /// What `trim` gives: the records that stay, in order.
    Kept(Vec<Record>),
}

/// One reader `pending` must give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedReader {
    pub reader: String,
    pub known: bool,
    pub deliveries: Vec<ExpectedDelivery>,
}

/// One delivery pending for a reader: its key, whether expired, and the ways of
/// its dispatches to that reader, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedDelivery {
    pub key: String,
    pub expired: bool,
    pub dispatched: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    satisfies: Vec<Value>,
    call: WrittenCall,
    held: Option<bool>,
    position: Option<WrittenPosition>,
    refused: Option<WrittenRefused>,
    complete: Option<Vec<String>>,
    pending: Option<Vec<WrittenReader>>,
    read_after: Option<WrittenReadAfter>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenCall {
    record: Option<WrittenRecord>,
    dispatch: Option<WrittenDeliver>,
    confirm: Option<WrittenConfirm>,
    pending: Option<WrittenPending>,
    read_after: Option<WrittenReadAfterCall>,
    trim: Option<WrittenPrune>,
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
    sequence: u64,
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
    dispatched: Vec<String>,
}

/// Reads the delivery case `case`, or names the case and why it does not
/// read: a field it fails on, no call or two, a file it holds that a
/// delivery case does not, records that do not read, no expectation or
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
        dispatch,
        confirm,
        pending,
        read_after,
        trim,
    } = written.call;
    let mut calls = Vec::new();
    calls.extend(record.map(|call| Call::Record {
        key: call.key,
        message: call.message,
        readers: call.readers,
        at: call.at,
        span: call.span,
    }));
    calls.extend(dispatch.map(|call| Call::Deliver {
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
    calls.extend(trim.map(|call| Call::Prune { keys: call.keys }));
    let call =
        match <[Call; 1]>::try_from(calls) {
            Ok([call]) => call,
            Err(_) => return Err(refused(
                "names no call or more than one: exactly one of `call.record`, `call.dispatch`, \
                 `call.confirm`, `call.pending`, `call.read_after` and `call.trim`"
                    .into(),
            )),
        };
    let records = |path: &str| -> Result<Option<Vec<Record>>, String> {
        match case.file(path) {
            None => Ok(None),
            Some(_) => rec::read(case.text(path)?)
                .map(Some)
                .map_err(|refusal| refused(format!("`{path}`: {refusal}"))),
        }
    };
    let start = records("start.rec")?.unwrap_or_default();
    let mut expected = Vec::new();
    if let Some(added) = records("added.rec")? {
        expected.push(Outcome::Added(added));
    }
    if let Some(kept) = records("kept.rec")? {
        expected.push(Outcome::Kept(kept));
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
            sequence: position.sequence,
            key: position.key,
        });
    }
    if let Some(refusal) = written.refused {
        expected.push(Outcome::Refused {
            field: refusal.field,
            reason_holds: refusal.reason_holds,
        });
    }
    if written.complete.is_some() || written.pending.is_some() {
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
                            dispatched: delivery.dispatched,
                        })
                        .collect(),
                })
                .collect(),
            complete: written.complete.unwrap_or_default(),
        });
    }
    if let Some(read_after) = written.read_after {
        expected.push(Outcome::ReadAfter {
            keys: read_after.keys,
            last: read_after.last,
        });
    }
    let expected = match <[Outcome; 1]>::try_from(expected) {
        Ok([outcome]) => outcome,
        Err(_) => {
            return Err(refused(
                "names no expectation or more than one: exactly one of `added.rec`, `held`, \
                 `[position]`, `[refused]`, `complete` with `[[pending]]`, `[read_after]` and `kept.rec`"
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
        (Call::Prune { .. }, expected) => matches!(expected, Outcome::Kept(_)),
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

/// What a case's call answered.
enum Answer {
    Add(Vec<Record>),
    Held(Delivery),
    Position(Confirmation),
    Refused(Refusal),
    Pending(Pending),
    ReadAfter(ReadAfter),
    Kept(Vec<Record>),
}

impl Answer {
    fn said(&self) -> String {
        match self {
            Answer::Add(records) => format!("{} records to add", records.len()),
            Answer::Held(_) => "the key held".into(),
            Answer::Position(position) => format!(
                "the reader's position at {}, by `{}`",
                position.sequence, position.key
            ),
            Answer::Refused(refusal) => format!("a refusal, {refusal}"),
            Answer::Pending(_) => "what is pending".into(),
            Answer::ReadAfter(_) => "what lies after the position".into(),
            Answer::Kept(records) => format!("{} records that stay", records.len()),
        }
    }
}

impl Outcome {
    fn said(&self) -> String {
        match self {
            Outcome::Added(records) => format!("{} records added", records.len()),
            Outcome::Held => "the key held".into(),
            Outcome::Position { sequence, key } => {
                format!("the reader's position at {sequence}, by `{key}`")
            }
            Outcome::Refused {
                field,
                reason_holds,
            } => format!("`{field}` refused for a reason holding \"{reason_holds}\""),
            Outcome::Pending { .. } => "what is pending".into(),
            Outcome::ReadAfter { .. } => "what lies after the position".into(),
            Outcome::Kept(records) => format!("{} records that stay", records.len()),
        }
    }
}

/// The call `case` makes, with weir's crate, over `records`.
fn answer(call: &Call, records: &[Record]) -> Answer {
    let answered = match call {
        Call::Record {
            key,
            message,
            readers,
            at,
            span,
        } => {
            let readers: Vec<&str> = readers.iter().map(String::as_str).collect();
            weir_delivery::record(records, key, message, &readers, at, *span).map(|recorded| {
                match recorded {
                    Recorded::Add(add) => Answer::Add(add),
                    Recorded::Held(delivery) => Answer::Held(delivery),
                }
            })
        }
        Call::Deliver {
            key,
            reader,
            by,
            at,
            confirms,
        } => weir_delivery::dispatch(records, key, reader, by, at, *confirms).map(|dispatched| {
            match dispatched {
                Dispatched::Add(add) => Answer::Add(add),
                Dispatched::AlreadyConfirmed(position) => Answer::Position(position),
            }
        }),
        Call::Confirm { key, reader, at } => {
            weir_delivery::confirm(records, key, reader, at).map(|confirmed| match confirmed {
                Confirmed::Add(add) => Answer::Add(add),
                Confirmed::AlreadyConfirmed(position) => Answer::Position(position),
            })
        }
        Call::Pending { now } => weir_delivery::pending(records, now).map(Answer::Pending),
        Call::ReadAfter { after, reader } => {
            weir_delivery::read_after(records, *after, reader.as_deref()).map(Answer::ReadAfter)
        }
        Call::Prune { keys } => {
            let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
            weir_delivery::trim(records, &keys).map(Answer::Kept)
        }
    };
    answered.unwrap_or_else(Answer::Refused)
}

/// Each record of `expected` a store did not read back as written, and
/// each it read back that is not expected, by its JSON line.
fn differences(expected: &[Record], read: &[Record]) -> Vec<String> {
    differences_said(
        expected,
        read,
        [
            "not read back",
            "not expected",
            "read back in another order than added",
        ],
    )
}

/// Each record of `expected` that `gave` does not hold, and each it holds
/// that is not expected, by its JSON line, in `words`: what a record
/// missing is, what one not expected is, and what the same records in
/// another order are.
fn differences_said(expected: &[Record], gave: &[Record], words: [&str; 3]) -> Vec<String> {
    let [missing, extra, order] = words;
    let mut unmatched: Vec<Option<&Record>> = gave.iter().map(Some).collect();
    let mut said = Vec::new();
    for record in expected {
        match unmatched.iter().position(|left| *left == Some(record)) {
            Some(at) => unmatched[at] = None,
            None => said.push(format!("{missing}: {}", json::write(record))),
        }
    }
    said.extend(
        unmatched
            .into_iter()
            .flatten()
            .map(|record| format!("{extra}: {}", json::write(record))),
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
                    dispatched: pending
                        .dispatches
                        .iter()
                        .map(|dispatch| dispatch.by.to_string())
                        .collect(),
                })
                .collect(),
        })
        .collect();
    let complete = pending.complete.iter().map(ToString::to_string).collect();
    (readers, complete)
}

/// Readers with deliveries pending, in words: each with whether its name is known and each
/// delivery's key, pending or expired, and the ways it was dispatched.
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
                    if !delivery.dispatched.is_empty() {
                        said.push_str(&format!(
                            ", dispatched by {}",
                            delivery.dispatched.join(", ")
                        ));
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
/// the starting records and reads them back, makes the case's call with
/// weir's crate over what it read, adds what the call gives to add, and
/// reads the store back. Compares the store with the starting records
/// followed by those the case expects added, record by record, and the
/// answer with the case's: a position, a read after a position or the
/// records kept among them; or names every difference, a record by its
/// JSON line (weir-delivery-alone-spells-a-deliverys-records).
pub fn run_delivery_case<S: Store>(case: &DeliveryCase, store: &mut S) -> Result<(), Vec<String>> {
    let mut said: Vec<String> = Vec::new();
    let mut say = |difference: String| {
        if !said.contains(&difference) {
            said.push(difference);
        }
    };
    if let Err(error) = store.add(&case.start) {
        return Err(vec![format!(
            "the store's add of the starting records failed: {error}"
        )]);
    }
    let read = match store.read() {
        Ok(read) => read,
        Err(error) => return Err(vec![format!("the store's read failed: {error}")]),
    };
    differences(&case.start, &read)
        .into_iter()
        .for_each(&mut say);
    let answer = answer(&case.call, &read);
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
        Ok(read) => differences(&expected, &read).into_iter().for_each(&mut say),
        Err(error) => say(format!("the store's read failed: {error}")),
    }
    let call = case.call.name();
    match (&case.expected, &answer) {
        (Outcome::Added(_), Answer::Add(_)) => {}
        (Outcome::Held, Answer::Held(delivery)) => {
            let Call::Record { key, .. } = &case.call else {
                unreachable!("a case expecting the key held makes `record`")
            };
            let standing = case.start.iter().find_map(|record| match record {
                Record::Delivery(standing) if standing.key().as_str() == key => Some(standing),
                _ => None,
            });
            if standing != Some(delivery) {
                say(format!(
                    "`record` held the key with {}, and the starting records hold {}",
                    json::write(&Record::Delivery(delivery.clone())),
                    standing.map_or("no delivery under it".into(), |standing| json::write(
                        &Record::Delivery(standing.clone())
                    ))
                ));
            }
        }
        (Outcome::Position { sequence, key }, Answer::Position(position)) => {
            if position.sequence.get() != *sequence || position.key.as_str() != key {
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
                .map(|delivery| delivery.key().to_string())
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
                    "`read_after` gave the last sequence number {}, and the case expects {last}",
                    read_after.last
                ));
            }
        }
        (Outcome::Kept(expected), Answer::Kept(kept)) => differences_said(
            expected,
            kept,
            [
                "`trim` left out",
                "`trim` kept, and the case does not",
                "`trim` kept the records in another order than given",
            ],
        )
        .into_iter()
        .for_each(&mut say),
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
        (Outcome::Pending { readers, complete }, Answer::Pending(pending)) => {
            let (gave, gave_done) = as_expected(pending);
            if gave != *readers {
                say(format!(
                    "`pending` gave {}, and the case expects {}",
                    said_of(&gave),
                    said_of(readers)
                ));
            }
            if gave_done != *complete {
                say(format!(
                    "`pending` gave complete [{}], and the case expects [{}]",
                    gave_done.join(", "),
                    complete.join(", ")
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
