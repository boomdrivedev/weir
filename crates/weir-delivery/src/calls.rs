//! The calls a deliverer makes over its store's events, and the refusal
//! each gives naming the field that failed.

use std::fmt;

use crate::event::{self, Confirmation, Delivery, Event, Handover, Known, Numbered, Position};
use crate::log::Log;
use crate::text::{Key, Message, Number, Reader, Span, Time, Way};

/// A call, or a read of an event, refused: the field that failed and why
/// (a-delivery-is-recorded-once-per-key-and-never-changes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The field refused, as the call's argument or the event's field is
    /// named: `key`, `readers`, `at`, `span`, `number` and the like.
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

/// What `record` gives: the delivery's event to commit, or that the key is
/// held, with the delivery that stands and its number
/// (a-second-record-under-a-held-key-returns-the-delivery-that-stands).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recorded {
    /// The one `weir-delivery/3` event to commit, which its store numbers.
    Add(Delivery),
    /// The key is held: the first delivery under it in the store's order,
    /// whatever this call carried. Nothing is to be committed.
    Held {
        /// Its number in the store's settled order.
        number: Number,
        /// The delivery that stands.
        delivery: Delivery,
    },
}

/// `record`: the delivery of `message` to `readers` under `key`, recorded
/// `at` and expiring `span` seconds after it, holding no number: its number
/// is the one its store gives it
/// (a-deliverys-records-name-four-formats,
/// a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown);
/// or, where `events` hold a delivery under `key`, the first under it with
/// its number, adding nothing, whatever the rest of the call carries. The
/// held key is looked for once the key and the events are read, before any
/// other field. A call is refused naming `number` where the events' numbers
/// do not rise; and a call under a key not held at the first field that
/// fails, in the order of its arguments: a key, a message or a reader out
/// of its shape, no reader or one named twice (`readers`), a time out of its
/// shape (`at`), and a span of 0 seconds (`span`)
/// (a-delivery-is-recorded-once-per-key-and-never-changes,
/// a-second-record-under-a-held-key-returns-the-delivery-that-stands).
pub fn record(
    events: &[Numbered],
    key: &str,
    message: &str,
    readers: &[&str],
    at: &str,
    span: u64,
) -> Result<Recorded, Refusal> {
    let key = Key::parse(key)?;
    let log = Log::read(events)?;
    if let Some(held) = log.delivery(&key) {
        return Ok(Recorded::Held {
            number: held.number,
            delivery: held.delivery.clone(),
        });
    }
    let message = Message::parse(message)?;
    let readers = readers
        .iter()
        .map(|reader| Reader::parse_as(reader, "readers"))
        .collect::<Result<Vec<_>, _>>()?;
    let readers = event::readers(readers, "readers")?;
    let at = Time::parse(at, "at")?;
    let span = Span::seconds(span)?;
    Ok(Recorded::Add(Delivery::new(
        key, message, readers, at, span,
    )?))
}

/// What `confirm` gives: the events to commit, or the reader's position
/// among the deliveries of the delivery's writer, where the delivery lies at
/// or before it
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Confirmed {
    /// The `weir-confirmation/3` event, the reader's position moved to the
    /// delivery, and, where no `weir-known/1` event names the reader, one
    /// making its name known, in that order.
    Add(Vec<Event>),
    /// The delivery lies at or before the reader's position among its
    /// writer's deliveries: that position, its writer, its number, its key
    /// and when the reader confirmed it; or the reader confirmed the
    /// delivery alone, and it is that confirmation. Nothing is to be
    /// committed, since a position moves forward only.
    AlreadyConfirmed(Position),
}

/// The events `reader`'s confirmation of the delivery under `key` at `at`
/// adds: the confirmation, naming the delivery by its key, and its name
/// made known where no `weir-known/1` event names it
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
/// an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).
fn confirming(log: &Log, key: Key, reader: Reader, at: Time) -> Vec<Event> {
    let known = log.known(&reader);
    let mut add = vec![Confirmation {
        key,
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
/// naming it by its key and holding no number, so the reader's position
/// among the deliveries of that delivery's writer moves to its number, with
/// its name made known where it was not
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
/// an-answer-of-what-is-pending-says-whether-the-readers-name-is-known); or,
/// where the delivery lies at or before that position, the position, adding
/// nothing. Where two writers recorded the key, the confirmation takes that
/// key alone and moves no position, and a second one adds nothing and gives
/// the first. A confirmation takes the delivery that it names and the earlier
/// ones of the same writer. A caller that hands over several confirms each of
/// them. An expired delivery is confirmed as one not expired
/// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
/// A call is refused at the first field out of its shape, `key`, `reader`
/// or `at`; then naming `number` where the events' numbers do not rise;
/// then naming `key` where no delivery is under it, or `reader` where the
/// delivery does not name it.
pub fn confirm(
    events: &[Numbered],
    key: &str,
    reader: &str,
    at: &str,
) -> Result<Confirmed, Refusal> {
    let key = Key::parse(key)?;
    let reader = Reader::parse(reader)?;
    let at = Time::parse(at, "at")?;
    let log = Log::read(events)?;
    let held = log.delivery_to(&key, &reader)?;
    if let Some(position) = log.confirmed(&held, &reader) {
        return Ok(Confirmed::AlreadyConfirmed(position.clone()));
    }
    Ok(Confirmed::Add(confirming(&log, key, reader, at)))
}

/// What `deliver` gives: the events to commit, or the reader's position
/// among the deliveries of the delivery's writer, where the delivery lies at
/// or before it
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Delivered {
    /// The `weir-handover/1` event and, where the reader confirms on
    /// receipt, what `confirm` gives after it, to be committed together.
    Add(Vec<Event>),
    /// The delivery lies at or before the reader's position among its
    /// writer's deliveries: that position; or the reader confirmed the
    /// delivery alone, and it is that confirmation. Nothing is delivered and
    /// nothing is to be committed.
    AlreadyConfirmed(Position),
}

/// `deliver`: the delivery under `key` delivered to `reader` `by` a way
/// `at`, its `weir-handover/1` event, which moves no position; where
/// `confirms`, the reader confirming on receipt, what `confirm` gives after
/// it, in the same answer, so the reader confirms the delivery delivered.
/// A confirmation takes the delivery that it names and the earlier ones of the
/// same writer. A caller that hands over several confirms each of them.
/// Where the reader has confirmed the delivery, by its position among the
/// deliveries of that delivery's writer or alone, it gives what `confirm`
/// gives then, adding nothing
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
/// A call is refused at the first field out of its shape, `key`, `reader`,
/// `by` or `at`; then naming `number` where the events' numbers do not
/// rise; then naming `key` where no delivery is under it, or `reader` where
/// the delivery does not name it.
pub fn deliver(
    events: &[Numbered],
    key: &str,
    reader: &str,
    by: &str,
    at: &str,
    confirms: bool,
) -> Result<Delivered, Refusal> {
    let key = Key::parse(key)?;
    let reader = Reader::parse(reader)?;
    let by = Way::parse(by)?;
    let at = Time::parse(at, "at")?;
    let log = Log::read(events)?;
    let held = log.delivery_to(&key, &reader)?;
    if let Some(position) = log.confirmed(&held, &reader) {
        return Ok(Delivered::AlreadyConfirmed(position.clone()));
    }
    let mut add = vec![Handover {
        key: key.clone(),
        reader: reader.clone(),
        by,
        at: at.clone(),
    }
    .into()];
    if confirms {
        add.extend(confirming(&log, key, reader, at));
    }
    Ok(Delivered::Add(add))
}
