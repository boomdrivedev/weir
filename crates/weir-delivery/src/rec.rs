//! A delivery's records in recutils, as on a shared branch
//! (weir-delivery-alone-spells-a-deliverys-records), written as the inbox's
//! records are written, through `weir_capture::rec`: in the order given,
//! `format` first and then each field in its order, a `sequence` directly
//! after its `key`, one `reader` field per reader of a delivery, a
//! message's later lines as `+` lines. A record of an earlier major is
//! read and spelled back as written
//! (every-record-names-its-format-and-major). What it
//! writes passes `recfix` (records-are-recutils-at-rest-and-json-in-flight),
//! which the crate's tests hold it to.

use weir_capture::rec;

use crate::calls::Refusal;
use crate::record::{
    Confirmation, Delivery, Dispatch, Earlier, EarlierConfirmation, EarlierDelivery, Known, Record,
    CONFIRMATION, DELIVERY, DISPATCH, EARLIER_CONFIRMATION, EARLIER_DELIVERY, KNOWN,
};
use crate::text::{Key, Message, Reader, Sequence, Time, Way};

/// The fields each format names, in their order, `format` first.
pub(crate) fn fields_of(format: &str) -> Option<&'static [&'static str]> {
    match format {
        DELIVERY => Some(&[
            "format",
            "key",
            "sequence",
            "reader",
            "message",
            "recorded_at",
            "expires_at",
        ]),
        DISPATCH => Some(&["format", "key", "reader", "by", "at"]),
        CONFIRMATION => Some(&["format", "key", "sequence", "reader", "at"]),
        KNOWN => Some(&["format", "reader", "known_at"]),
        EARLIER_DELIVERY => Some(&[
            "format",
            "key",
            "reader",
            "message",
            "recorded_at",
            "expires_at",
        ]),
        EARLIER_CONFIRMATION => Some(&["format", "key", "reader", "at"]),
        _ => None,
    }
}

/// The records as recutils text, in the order given.
pub fn write(records: &[Record]) -> String {
    let written: Vec<rec::Record> = records.iter().map(spelled).collect();
    rec::write(&written)
}

fn spelled(record: &Record) -> rec::Record {
    let mut spelled = rec::Record::new();
    spelled.push("format", record.format());
    match record {
        Record::Delivery(delivery) => {
            spelled.push("key", delivery.key().as_str());
            spelled.push("sequence", delivery.sequence().to_string());
            for reader in delivery.readers() {
                spelled.push("reader", reader.as_str());
            }
            spelled.push("message", delivery.message().as_str());
            spelled.push("recorded_at", delivery.recorded_at().as_str());
            spelled.push("expires_at", delivery.expires_at().as_str());
        }
        Record::Dispatch(dispatch) => {
            spelled.push("key", dispatch.key.as_str());
            spelled.push("reader", dispatch.reader.as_str());
            spelled.push("by", dispatch.by.as_str());
            spelled.push("at", dispatch.at.as_str());
        }
        Record::Confirmation(confirmation) => {
            spelled.push("key", confirmation.key.as_str());
            spelled.push("sequence", confirmation.sequence.to_string());
            spelled.push("reader", confirmation.reader.as_str());
            spelled.push("at", confirmation.at.as_str());
        }
        Record::Known(known) => {
            spelled.push("reader", known.reader.as_str());
            spelled.push("known_at", known.known_at.as_str());
        }
        Record::Earlier(Earlier::Delivery(delivery)) => {
            spelled.push("key", delivery.key().as_str());
            for reader in delivery.readers() {
                spelled.push("reader", reader.as_str());
            }
            spelled.push("message", delivery.message().as_str());
            spelled.push("recorded_at", delivery.recorded_at().as_str());
            spelled.push("expires_at", delivery.expires_at().as_str());
        }
        Record::Earlier(Earlier::Confirmation(confirmation)) => {
            spelled.push("key", confirmation.key.as_str());
            spelled.push("reader", confirmation.reader.as_str());
            spelled.push("at", confirmation.at.as_str());
        }
    }
    spelled
}

/// The records of recutils text, in order; or a refusal naming the field:
/// a format the crate does not read, a field missing, a field the format
/// does not name, or one given twice where the format gives it once
/// (every-record-names-its-format-and-major,
/// weir-delivery-alone-spells-a-deliverys-records).
pub fn read(text: &str) -> Result<Vec<Record>, Refusal> {
    let read = rec::read(text).map_err(|error| match error.field {
        Some(field) => Refusal::new(field, error.reason),
        None => Refusal::new("text", error.reason),
    })?;
    read.iter()
        .enumerate()
        .map(|(n, record)| Fields { record, n: n + 1 }.record())
        .collect()
}

/// One record of the text, and its place among them, so a refusal says
/// which.
struct Fields<'a> {
    record: &'a rec::Record,
    n: usize,
}

impl Fields<'_> {
    fn refused(&self, field: &str, reason: impl std::fmt::Display) -> Refusal {
        Refusal::new(field, format!("{reason}, in record {}", self.n))
    }

    fn one(&self, field: &str) -> Result<&str, Refusal> {
        self.record
            .required(field)
            .map_err(|error| self.refused(field, error.reason))
    }

    fn time(&self, field: &str) -> Result<Time, Refusal> {
        Time::parse(self.one(field)?, field).map_err(|refused| self.refused(field, refused.reason))
    }

    fn key(&self) -> Result<Key, Refusal> {
        Key::parse(self.one("key")?).map_err(|refused| self.refused("key", refused.reason))
    }

    fn sequence(&self) -> Result<Sequence, Refusal> {
        Sequence::parse(self.one("sequence")?)
            .map_err(|refused| self.refused("sequence", refused.reason))
    }

    fn reader(&self) -> Result<Reader, Refusal> {
        Reader::parse(self.one("reader")?).map_err(|refused| self.refused("reader", refused.reason))
    }

    fn record(&self) -> Result<Record, Refusal> {
        let format = self.one("format")?;
        let fields = fields_of(format).ok_or_else(|| {
            self.refused("format", format!("`{format}` is no format the crate reads"))
        })?;
        for (name, _) in self.record.fields() {
            if !fields.contains(&name.as_str()) {
                return Err(self.refused(name, format!("is no field of `{format}`")));
            }
        }
        Ok(match format {
            DELIVERY | EARLIER_DELIVERY => {
                let key = self.key()?;
                let sequence = match format {
                    DELIVERY => Some(self.sequence()?),
                    _ => None,
                };
                let readers = self.record.get_all("reader");
                if readers.is_empty() {
                    return Err(self.refused("reader", "is missing"));
                }
                let readers = readers
                    .into_iter()
                    .map(|text| {
                        Reader::parse(text)
                            .map_err(|refused| self.refused("reader", refused.reason))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let message = Message::parse(self.one("message")?)
                    .map_err(|refused| self.refused("message", refused.reason))?;
                let recorded_at = self.time("recorded_at")?;
                let expires_at = self.time("expires_at")?;
                let read = match sequence {
                    Some(sequence) => Delivery::read(
                        key,
                        sequence,
                        readers,
                        message,
                        recorded_at,
                        expires_at,
                        "reader",
                    )
                    .map(Record::from),
                    None => EarlierDelivery::read(
                        key,
                        readers,
                        message,
                        recorded_at,
                        expires_at,
                        "reader",
                    )
                    .map(Record::from),
                };
                read.map_err(|refused| self.refused(&refused.field, refused.reason))?
            }
            DISPATCH => Dispatch {
                key: self.key()?,
                reader: self.reader()?,
                by: Way::parse(self.one("by")?)
                    .map_err(|refused| self.refused("by", refused.reason))?,
                at: self.time("at")?,
            }
            .into(),
            CONFIRMATION => Confirmation {
                key: self.key()?,
                sequence: self.sequence()?,
                reader: self.reader()?,
                at: self.time("at")?,
            }
            .into(),
            EARLIER_CONFIRMATION => EarlierConfirmation {
                key: self.key()?,
                reader: self.reader()?,
                at: self.time("at")?,
            }
            .into(),
            _ => Known {
                reader: self.reader()?,
                known_at: self.time("known_at")?,
            }
            .into(),
        })
    }
}
