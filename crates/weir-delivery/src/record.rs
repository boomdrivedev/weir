//! A delivery's four records (a-deliverys-records-name-four-formats), each
//! written once and never changed: what happens to a delivery is added
//! beside it (a-delivery-is-recorded-once-per-key-and-never-changes). Each
//! names its format (every-record-names-its-format-and-major). A delivery
//! holds its sequence number in its deliverer's log, and a confirmation the sequence number
//! of its reader's position
//! (a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records).

use crate::calls::Refusal;
use crate::text::{Key, Message, Reader, Sequence, Span, Time, Way};

/// `weir-delivery/2`: one message a deliverer owes its readers, under its
/// key and its sequence number in the deliverer's log, with when it was recorded
/// and when it expires
/// (a-delivery-is-recorded-once-per-key-and-never-changes,
/// a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records,
/// a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Delivery {
    key: Key,
    sequence: Sequence,
    readers: Vec<Reader>,
    message: Message,
    recorded_at: Time,
    expires_at: Time,
}

/// `weir-handover/1`: a delivery dispatched to one of its readers, the way its
/// deliverer names, and when; it moves no position
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Dispatch {
    /// The delivery's key.
    pub key: Key,
    /// The reader it was dispatched to.
    pub reader: Reader,
    /// The way, as its deliverer names it.
    pub by: Way,
    /// When.
    pub at: Time,
}

/// `weir-confirmation/2`: a reader's confirmation of the last delivery it
/// took, naming its key and holding its sequence number, which is the reader's
/// position once no confirmation of the reader holds a higher one
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
/// a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Confirmation {
    /// The delivery's key.
    pub key: Key,
    /// The delivery's sequence number: the reader's position.
    pub sequence: Sequence,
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

/// `weir-delivery/1`: a delivery of the earlier major, with no sequence number,
/// read and spelled back as written
/// (every-record-names-its-format-and-major). Every call reads the first
/// under its key numbered by its place
/// (an-earlier-logs-positions-end-each-readers-unbroken-run).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EarlierDelivery {
    key: Key,
    readers: Vec<Reader>,
    message: Message,
    recorded_at: Time,
    expires_at: Time,
}

/// `weir-confirmation/1`: a reader's confirmation of the earlier major,
/// naming a delivery's key alone, read and spelled back as written
/// (every-record-names-its-format-and-major). Every call reads a reader's
/// confirmations of it as one position
/// (an-earlier-logs-positions-end-each-readers-unbroken-run).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EarlierConfirmation {
    /// The delivery's key.
    pub key: Key,
    /// The reader that confirmed it.
    pub reader: Reader,
    /// When.
    pub at: Time,
}

/// A record of an earlier major (every-record-names-its-format-and-major).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Earlier {
    /// `weir-delivery/1`.
    Delivery(EarlierDelivery),
    /// `weir-confirmation/1`.
    Confirmation(EarlierConfirmation),
}

/// One of a delivery's records (a-deliverys-records-name-four-formats).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Record {
    /// `weir-delivery/2`.
    Delivery(Delivery),
    /// `weir-handover/1`.
    Dispatch(Dispatch),
    /// `weir-confirmation/2`.
    Confirmation(Confirmation),
    /// `weir-known/1`.
    Known(Known),
    /// A record of an earlier major, as written.
    Earlier(Earlier),
}

/// The format of a delivery.
pub const DELIVERY: &str = "weir-delivery/2";
/// The format of a dispatch.
pub const DISPATCH: &str = "weir-handover/1";
/// The format of a confirmation.
pub const CONFIRMATION: &str = "weir-confirmation/2";
/// The format of a known name.
pub const KNOWN: &str = "weir-known/1";
/// The format of a delivery of the earlier major.
pub const EARLIER_DELIVERY: &str = "weir-delivery/1";
/// The format of a confirmation of the earlier major.
pub const EARLIER_CONFIRMATION: &str = "weir-confirmation/1";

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
    /// The delivery of `message` to `readers` under `key`, numbered
    /// `sequence` in its deliverer's log, recorded at `recorded_at` and
    /// expiring `span` after it, at its offset
    /// (a-delivery-is-recorded-once-per-key-and-never-changes,
    /// a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records,
    /// a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown);
    /// or a refusal naming `readers` when it names no reader or one twice,
    /// or `span` when the expiry lies past every time RFC 3339 writes.
    pub fn new(
        key: Key,
        sequence: Sequence,
        message: Message,
        readers: Vec<Reader>,
        recorded_at: Time,
        span: Span,
    ) -> Result<Delivery, Refusal> {
        let readers = self::readers(readers, "readers")?;
        let expires_at = recorded_at.after(span)?;
        Ok(Delivery {
            key,
            sequence,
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
        sequence: Sequence,
        readers: Vec<Reader>,
        message: Message,
        recorded_at: Time,
        expires_at: Time,
        readers_field: &str,
    ) -> Result<Delivery, Refusal> {
        Ok(Delivery {
            key,
            sequence,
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

    /// Its sequence number in its deliverer's log
    /// (a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records).
    pub fn sequence(&self) -> Sequence {
        self.sequence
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

impl EarlierDelivery {
    /// A delivery of the earlier major as a spelling read it; or a refusal
    /// naming `readers_field` (`reader` or `readers`) when it names no
    /// reader or one twice.
    pub(crate) fn read(
        key: Key,
        readers: Vec<Reader>,
        message: Message,
        recorded_at: Time,
        expires_at: Time,
        readers_field: &str,
    ) -> Result<EarlierDelivery, Refusal> {
        Ok(EarlierDelivery {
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

    /// When it expires, as written.
    pub fn expires_at(&self) -> &Time {
        &self.expires_at
    }

    /// It in the current major, numbered `sequence`, its key, readers,
    /// message and times as written
    /// (an-earlier-logs-positions-end-each-readers-unbroken-run).
    pub(crate) fn numbered(&self, sequence: Sequence) -> Delivery {
        Delivery {
            key: self.key.clone(),
            sequence,
            readers: self.readers.clone(),
            message: self.message.clone(),
            recorded_at: self.recorded_at.clone(),
            expires_at: self.expires_at.clone(),
        }
    }
}

impl Record {
    /// The format it names: `weir-delivery/2`, `weir-handover/1`,
    /// `weir-confirmation/2` or `weir-known/1`, or the earlier major it was
    /// written in, `weir-delivery/1` or `weir-confirmation/1`
    /// (every-record-names-its-format-and-major, a-deliverys-records-name-four-formats).
    pub fn format(&self) -> &'static str {
        match self {
            Record::Delivery(_) => DELIVERY,
            Record::Dispatch(_) => DISPATCH,
            Record::Confirmation(_) => CONFIRMATION,
            Record::Known(_) => KNOWN,
            Record::Earlier(Earlier::Delivery(_)) => EARLIER_DELIVERY,
            Record::Earlier(Earlier::Confirmation(_)) => EARLIER_CONFIRMATION,
        }
    }
}

impl From<Delivery> for Record {
    fn from(delivery: Delivery) -> Record {
        Record::Delivery(delivery)
    }
}

impl From<Dispatch> for Record {
    fn from(dispatch: Dispatch) -> Record {
        Record::Dispatch(dispatch)
    }
}

impl From<Confirmation> for Record {
    fn from(confirmation: Confirmation) -> Record {
        Record::Confirmation(confirmation)
    }
}

impl From<Known> for Record {
    fn from(known: Known) -> Record {
        Record::Known(known)
    }
}

impl From<EarlierDelivery> for Record {
    fn from(delivery: EarlierDelivery) -> Record {
        Record::Earlier(Earlier::Delivery(delivery))
    }
}

impl From<EarlierConfirmation> for Record {
    fn from(confirmation: EarlierConfirmation) -> Record {
        Record::Earlier(Earlier::Confirmation(confirmation))
    }
}
