//! A delivery's four events (a-deliverys-records-name-four-formats), each
//! the arguments of one event of its tool's store, committed once and never
//! changed: what happens to a delivery is added beside it
//! (a-delivery-is-recorded-once-per-key-and-never-changes). Each names its
//! format (every-record-names-its-format-and-major), and none holds a
//! number: the store gives each event its number in its settled order
//! (a-reader-keeps-its-own-position).

use crate::calls::Refusal;
use crate::text::{Key, Message, Number, Reader, Span, Time, Way};

/// `weir-delivery/3`: one message a deliverer records for its readers, under
/// its key, with when it was recorded and when it expires
/// (a-delivery-is-recorded-once-per-key-and-never-changes,
/// a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Delivery {
    key: Key,
    readers: Vec<Reader>,
    message: Message,
    recorded_at: Time,
    expires_at: Time,
}

/// `weir-handover/1`: a delivery delivered to one of its readers, the way its
/// deliverer names, and when; it moves no position
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Handover {
    /// The delivery's key.
    pub key: Key,
    /// The reader it was delivered to.
    pub reader: Reader,
    /// The way, as its deliverer names it.
    pub by: Way,
    /// When.
    pub at: Time,
}

/// `weir-confirmation/3`: a reader's confirmation of the last delivery it
/// took, by its key. The reader's position among the deliveries of that
/// delivery's writer is the number of the delivery it names, where that
/// delivery lies before it and names the reader, and no two writers recorded
/// the key before it
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
/// A confirmation takes the delivery that it names and the earlier ones of the
/// same writer. A caller that hands over several confirms each of them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Confirmation {
    /// The delivery's key.
    pub key: Key,
    /// The reader that confirmed it.
    pub reader: Reader,
    /// When.
    pub at: Time,
}

/// `weir-known/1`: a name a reader has confirmed under, and when it first
/// did (an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Known {
    /// The name.
    pub reader: Reader,
    /// When a reader first confirmed under it.
    pub known_at: Time,
}

/// One of a delivery's events, the arguments of one event of its tool's
/// store (a-deliverys-records-name-four-formats).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    /// `weir-delivery/3`.
    Delivery(Delivery),
    /// `weir-handover/1`.
    Handover(Handover),
    /// `weir-confirmation/3`.
    Confirmation(Confirmation),
    /// `weir-known/1`.
    Known(Known),
}

/// One event of a store with its number in the store's settled order and its
/// writer, as the store gives both (a-reader-keeps-its-own-position). Every
/// call takes the events so, in that order; `read_after` gives each delivery
/// so.
///
/// A store settles the events of one writer in the order they were written.
/// An event of another writer can settle later at a number before them, so a reader's position is of one writer's deliveries alone.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Numbered<E = Event> {
    /// Its number in the store's settled order.
    pub number: Number,
    /// Its writer: the id of the LiveStore client that committed it, the
    /// `client_id` of the store's own event, the same for each event of that
    /// client.
    pub writer: String,
    /// The event.
    pub event: E,
}

/// A reader's position among the deliveries of one writer: the number of the
/// delivery its confirmation names, that delivery's key, and when the reader
/// confirmed it. A reader has one position for each writer, and a delivery is
/// held against its own writer's alone
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
/// A delivery's writer is that of the first event under its key.
///
/// Where two writers recorded one key before the confirmation, the
/// confirmation takes that key alone and moves no position. `confirm` and
/// `deliver` then give the delivery confirmed in this same form, and
/// `pending` lists no position for it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Position {
    /// The reader.
    pub reader: Reader,
    /// The writer of the delivery confirmed.
    pub writer: String,
    /// The number of the delivery confirmed.
    pub number: Number,
    /// That delivery's key.
    pub key: Key,
    /// When the reader confirmed it.
    pub at: Time,
}

/// The format of a delivery.
pub const DELIVERY: &str = "weir-delivery/3";
/// The format of a handover.
pub const HANDOVER: &str = "weir-handover/1";
/// The format of a confirmation.
pub const CONFIRMATION: &str = "weir-confirmation/3";
/// The format of a known name.
pub const KNOWN: &str = "weir-known/1";

/// `readers` as a delivery holds them: at least one, none named twice, or a
/// refusal naming `field`
/// (a-delivery-is-recorded-once-per-key-and-never-changes).
pub(crate) fn readers(readers: Vec<Reader>, field: &str) -> Result<Vec<Reader>, Refusal> {
    if readers.is_empty() {
        return Err(Refusal::new(field, "names no reader"));
    }
    for (n, reader) in readers.iter().enumerate() {
        if readers[..n].contains(reader) {
            return Err(Refusal::new(field, format!("names `{reader}` twice")));
        }
    }
    Ok(readers)
}

impl Delivery {
    /// The delivery of `message` to `readers` under `key`, recorded at
    /// `recorded_at` and expiring `span` after it, at its offset
    /// (a-delivery-is-recorded-once-per-key-and-never-changes,
    /// a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown);
    /// or a refusal naming `readers` when it names no reader or one twice,
    /// or `span` when the expiry lies past every time RFC 3339 writes.
    pub fn new(
        key: Key,
        message: Message,
        readers: Vec<Reader>,
        recorded_at: Time,
        span: Span,
    ) -> Result<Delivery, Refusal> {
        let readers = self::readers(readers, "readers")?;
        let expires_at = recorded_at.after(span)?;
        Ok(Delivery {
            key,
            readers,
            message,
            recorded_at,
            expires_at,
        })
    }

    /// A delivery as a spelling read it, its expiry as written; or a
    /// refusal naming `readers_field` (`reader` or `readers`) when it names
    /// no reader or one twice.
    pub(crate) fn read(
        key: Key,
        readers: Vec<Reader>,
        message: Message,
        recorded_at: Time,
        expires_at: Time,
        readers_field: &str,
    ) -> Result<Delivery, Refusal> {
        Ok(Delivery {
            key,
            readers: self::readers(readers, readers_field)?,
            message,
            recorded_at,
            expires_at,
        })
    }

    /// Its key.
    pub fn key(&self) -> &Key {
        &self.key
    }

    /// Its readers, in the order given.
    pub fn readers(&self) -> &[Reader] {
        &self.readers
    }

    /// Its message, as given.
    pub fn message(&self) -> &Message {
        &self.message
    }

    /// When it was recorded.
    pub fn recorded_at(&self) -> &Time {
        &self.recorded_at
    }

    /// When it expires, fixed when it was recorded
    /// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
    pub fn expires_at(&self) -> &Time {
        &self.expires_at
    }
}

impl Event {
    /// The format it names: `weir-delivery/3`, `weir-handover/1`,
    /// `weir-confirmation/3` or `weir-known/1`
    /// (every-record-names-its-format-and-major, a-deliverys-records-name-four-formats).
    pub fn format(&self) -> &'static str {
        match self {
            Event::Delivery(_) => DELIVERY,
            Event::Handover(_) => HANDOVER,
            Event::Confirmation(_) => CONFIRMATION,
            Event::Known(_) => KNOWN,
        }
    }

    /// Its name in its tool's store, `Delivery`, `Handover`, `Confirmation`
    /// or `Known`, which the store's version `N` holds as `v<N>.<Name>`
    /// (a-deliverys-records-name-four-formats,
    /// weir-delivery-alone-spells-a-deliverys-records).
    pub fn name(&self) -> &'static str {
        match self {
            Event::Delivery(_) => "Delivery",
            Event::Handover(_) => "Handover",
            Event::Confirmation(_) => "Confirmation",
            Event::Known(_) => "Known",
        }
    }
}

impl From<Delivery> for Event {
    fn from(delivery: Delivery) -> Event {
        Event::Delivery(delivery)
    }
}

impl From<Handover> for Event {
    fn from(handover: Handover) -> Event {
        Event::Handover(handover)
    }
}

impl From<Confirmation> for Event {
    fn from(confirmation: Confirmation) -> Event {
        Event::Confirmation(confirmation)
    }
}

impl From<Known> for Event {
    fn from(known: Known) -> Event {
        Event::Known(known)
    }
}
