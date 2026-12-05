//! The calls a deliverer makes over its own records, and the refusal
//! each gives naming the field that failed.

use std::fmt;

use crate::log::Log;
use crate::record::{self, Confirmation, Delivery, Dispatch, Known, Record};
use crate::text::{Key, Message, Reader, Sequence, Span, Time, Way};

/// A call, or a read of a record, refused: the field that failed and why
/// (a-delivery-is-recorded-once-per-key-and-never-changes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The field refused, as the call's argument or the record's field is
    /// named: `key`, `readers`, `at`, `span` and the like.
    pub field: String,
    /// Why, in words a reader of the refusal is shown.
    pub reason: String,
}

impl Refusal {
    /// The refusal of `field`, for `reason`.
    pub fn new(field: impl Into<String>, reason: impl Into<String>) -> Refusal {
        Refusal {
            field: field.into(),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}`: {}", self.field, self.reason)
    }
}

impl std::error::Error for Refusal {}

/// What `record` gives: the delivery's record to add, or that the key is
/// held, with the delivery that stands
/// (a-second-record-under-a-held-key-returns-the-delivery-that-stands).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recorded {
    /// The one `weir-delivery/2` record to add.
    Add(Vec<Record>),
    /// The key is held: the first delivery the records hold under it,
    /// whatever this call carried. Nothing is to be added.
    Held(Delivery),
}

/// `record`: the delivery of `message` to `readers` under `key`, numbered
/// one past the log's last sequence number, recorded `at` and expiring `span`
/// seconds after it
/// (a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records,
/// a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown);
/// or, where `records` hold a delivery under `key`, the first under it,
/// adding nothing, whatever the rest of the call carries. The held key is
/// looked for once the key and the records are read, before any other
/// field. A call is refused naming `sequence` where the records hold two
/// deliveries under one sequence number and two keys; and a call under a key not
/// held at the first field that fails, in the order of its arguments: a
/// key, a message or a reader out of its shape, no reader or one named
/// twice (`readers`), a time out of its shape (`at`), and a span of 0
/// seconds (`span`)
/// (a-delivery-is-recorded-once-per-key-and-never-changes,
/// a-second-record-under-a-held-key-returns-the-delivery-that-stands).
pub fn record(
    records: &[Record],
    key: &str,
    message: &str,
    readers: &[&str],
    at: &str,
    span: u64,
) -> Result<Recorded, Refusal> {
    let key = Key::parse(key)?;
    let log = Log::read(records)?;
    if let Some(held) = log.delivery(&key) {
        return Ok(Recorded::Held(held.clone()));
    }
    let message = Message::parse(message)?;
    let readers = readers
        .iter()
        .map(|reader| Reader::parse_as(reader, "readers"))
        .collect::<Result<Vec<_>, _>>()?;
    let readers = record::readers(readers, "readers")?;
    let at = Time::parse(at, "at")?;
    let span = Span::seconds(span)?;
    let delivery = Delivery::new(
        key,
        Sequence::after(log.last())?,
        message,
        readers,
        at,
        span,
    )?;
    Ok(Recorded::Add(vec![delivery.into()]))
}

/// What `confirm` gives: the records to add, or the reader's position
/// where the delivery lies at or before it
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Confirmed {
    /// The `weir-confirmation/2` record, the reader's position moved to
    /// the delivery, and, where no `weir-known/1` record names the reader,
    /// one making its name known, in that order.
    Add(Vec<Record>),
    /// The delivery lies at or before the reader's position: the
    /// confirmation of that position, its sequence number, its key and when it moved
    /// there. Nothing is to be added, since a position moves forward only.
    AlreadyConfirmed(Confirmation),
}

/// The records `reader`'s confirmation of `delivery` at `at` adds: the
/// confirmation, holding the delivery's key and sequence number, and its name made
/// known where no `weir-known/1` record of the log names it
/// (a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records,
/// an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).
fn confirming(log: &Log, delivery: &Delivery, reader: Reader, at: Time) -> Vec<Record> {
    let known = log.known(&reader);
    let mut add = vec![Confirmation {
        key: delivery.key().clone(),
        sequence: delivery.sequence(),
        reader: reader.clone(),
        at: at.clone(),
    }
    .into()];
    if !known {
        add.push(
            Known {
                reader,
                known_at: at,
            }
            .into(),
        );
    }
    add
}

/// `confirm`: `reader`'s confirmation of the delivery under `key` `at`,
/// holding its key and its sequence number, so the reader's position moves there,
/// with its name made known where it was not
/// (a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records,
/// an-answer-of-what-is-pending-says-whether-the-readers-name-is-known); or,
/// where the delivery lies at or before the reader's position, that
/// position, adding nothing
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
/// An expired delivery is confirmed as one not expired
/// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
/// A call is refused at the first field out of its shape, `key`, `reader`
/// or `at`; then naming `sequence` where the records hold two deliveries
/// under one sequence number and two keys; then naming `key` where no delivery is
/// under it, or `reader` where the delivery does not name it.
pub fn confirm(
    records: &[Record],
    key: &str,
    reader: &str,
    at: &str,
) -> Result<Confirmed, Refusal> {
    let key = Key::parse(key)?;
    let reader = Reader::parse(reader)?;
    let at = Time::parse(at, "at")?;
    let log = Log::read(records)?;
    let delivery = log.delivery_to(&key, &reader)?;
    if let Some(position) = log.confirmed(delivery, &reader) {
        return Ok(Confirmed::AlreadyConfirmed(position.clone()));
    }
    Ok(Confirmed::Add(confirming(&log, delivery, reader, at)))
}

/// What `dispatch` gives: the records to add, or the reader's position where
/// the delivery lies at or before it
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dispatched {
    /// The `weir-handover/1` record and, where the reader confirms on
    /// receipt, what `confirm` gives after it, to be added together.
    Add(Vec<Record>),
    /// The delivery lies at or before the reader's position: the
    /// confirmation of that position. Nothing is dispatched and nothing is to
    /// be added.
    AlreadyConfirmed(Confirmation),
}

/// `dispatch`: the delivery under `key` dispatched to `reader` `by` a way
/// `at`, its `weir-handover/1` record, which moves no position; where `confirms`, the reader
/// confirming on receipt, what `confirm` gives after it, in the same
/// answer, so the reader's position moves to the delivery dispatched.
/// Where the delivery lies at or before the reader's position, it gives
/// that position, adding nothing
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
/// A call is refused at the first field out of its shape, `key`, `reader`,
/// `by` or `at`; then naming `sequence` where the records hold two
/// deliveries under one sequence number and two keys; then naming `key` where no
/// delivery is under it, or `reader` where the delivery does not name it.
pub fn dispatch(
    records: &[Record],
    key: &str,
    reader: &str,
    by: &str,
    at: &str,
    confirms: bool,
) -> Result<Dispatched, Refusal> {
    let key = Key::parse(key)?;
    let reader = Reader::parse(reader)?;
    let by = Way::parse(by)?;
    let at = Time::parse(at, "at")?;
    let log = Log::read(records)?;
    let delivery = log.delivery_to(&key, &reader)?;
    if let Some(position) = log.confirmed(delivery, &reader) {
        return Ok(Dispatched::AlreadyConfirmed(position.clone()));
    }
    let mut add = vec![Dispatch {
        key,
        reader: reader.clone(),
        by,
        at: at.clone(),
    }
    .into()];
    if confirms {
        add.extend(confirming(&log, delivery, reader, at));
    }
    Ok(Dispatched::Add(add))
}
