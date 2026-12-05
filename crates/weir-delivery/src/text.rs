//! The values a delivery's records hold: a key, a reader and a way, each
//! one line; a message of one or more lines; a time, RFC 3339 with its
//! offset and kept as written; a span, a whole number of seconds; and a
//! sequence number in a deliverer's log, a whole number from one. Each
//! is built only by parsing, which refuses any other text naming the field
//! it was read for
//! (a-delivery-is-recorded-once-per-key-and-never-changes), so every value
//! is spelled the same in recutils and in JSON.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::calls::Refusal;

/// `text` as one line of a field: never empty, holding no line break, and
/// never beginning or ending with a space or a tab
/// (a-delivery-is-recorded-once-per-key-and-never-changes).
fn line(text: &str, field: &str, what: &str) -> Result<String, Refusal> {
    if text.is_empty() {
        return Err(Refusal::new(field, "is empty"));
    }
    if text.contains(['\n', '\r']) {
        return Err(Refusal::new(
            field,
            format!("holds a line break, and {what} is one line"),
        ));
    }
    if text.starts_with([' ', '\t']) || text.ends_with([' ', '\t']) {
        return Err(Refusal::new(
            field,
            format!("`{text}` begins or ends with a space or a tab"),
        ));
    }
    Ok(text.to_string())
}

macro_rules! one_line {
    ($(#[$doc:meta])* $name:ident, $field:literal, $what:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            #[doc = concat!("The ", $what, " `text` names, or a refusal naming `", $field, "`.")]
            pub fn parse(text: &str) -> Result<$name, Refusal> {
                $name::parse_as(text, $field)
            }

            /// As `parse`, a refusal naming `field`, the argument or the
            /// field it was given as.
            pub(crate) fn parse_as(text: &str, field: &str) -> Result<$name, Refusal> {
                line(text, field, $what).map($name)
            }

            /// The text, as given.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

one_line!(
    /// The key a deliverer gives a delivery, naming it alone
    /// (a-delivery-is-recorded-once-per-key-and-never-changes).
    Key,
    "key",
    "a key"
);

one_line!(
    /// A reader, named as its deliverer names it, never folded in case or
    /// matched loosely
    /// (an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).
    Reader,
    "reader",
    "a reader"
);

one_line!(
    /// The way a delivery was handed over, as its deliverer names it.
    Way,
    "by",
    "a way"
);

/// A delivery's message: text of one or more lines, never empty, kept as
/// given (a-delivery-is-recorded-once-per-key-and-never-changes). weir
/// reads none of its words (weir-judges-no-capture-and-starts-no-agent).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Message(String);

impl Message {
    /// The message `text` holds, or a refusal naming `message` when it is
    /// empty.
    pub fn parse(text: &str) -> Result<Message, Refusal> {
        if text.is_empty() {
            return Err(Refusal::new("message", "is empty"));
        }
        Ok(Message(text.to_string()))
    }

    /// The text, as given.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A time, RFC 3339 with its offset, kept as written. Two times are equal
/// when their text is, as a capture's event time is kept
/// (two-hosts-given-the-same-lines-write-the-same-records); they are
/// ordered by their instants, and by their text where the instants are
/// one.
#[derive(Clone, Debug)]
pub struct Time {
    text: String,
    at: OffsetDateTime,
}

impl Time {
    /// The time `text` writes, or a refusal naming `field` when it is not
    /// RFC 3339 with its offset.
    pub fn parse(text: &str, field: &str) -> Result<Time, Refusal> {
        OffsetDateTime::parse(text, &Rfc3339)
            .map(|at| Time {
                text: text.to_string(),
                at,
            })
            .map_err(|_| {
                Refusal::new(
                    field,
                    format!("`{text}` is not an RFC 3339 time with its offset"),
                )
            })
    }

    /// The time `span` after this one, at this one's offset, written by
    /// RFC 3339
    /// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown);
    /// or a refusal naming `span` when it lies past every time RFC 3339
    /// writes.
    pub(crate) fn after(&self, span: Span) -> Result<Time, Refusal> {
        let past = || Refusal::new("span", "takes the time past every time RFC 3339 writes");
        let seconds = i64::try_from(span.as_seconds()).map_err(|_| past())?;
        let at = self
            .at
            .checked_add(time::Duration::seconds(seconds))
            .ok_or_else(past)?;
        let text = at.format(&Rfc3339).map_err(|_| past())?;
        Ok(Time { text, at })
    }

    /// The text, as written.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The instant it names.
    pub fn instant(&self) -> OffsetDateTime {
        self.at
    }
}

impl PartialEq for Time {
    fn eq(&self, other: &Time) -> bool {
        self.text == other.text
    }
}

impl Eq for Time {}

impl Hash for Time {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.text.hash(state);
    }
}

impl Ord for Time {
    fn cmp(&self, other: &Time) -> Ordering {
        self.at
            .cmp(&other.at)
            .then_with(|| self.text.cmp(&other.text))
    }
}

impl PartialOrd for Time {
    fn partial_cmp(&self, other: &Time) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// The span a deliverer sets for a delivery to expire after: a whole number
/// of seconds, at least one
/// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span(u64);

impl Span {
    /// A span of `seconds`, or a refusal naming `span` when it is 0.
    pub fn seconds(seconds: u64) -> Result<Span, Refusal> {
        if seconds == 0 {
            return Err(Refusal::new("span", "is 0 seconds"));
        }
        Ok(Span(seconds))
    }

    /// Its seconds.
    pub fn as_seconds(self) -> u64 {
        self.0
    }
}

/// A delivery's sequence number in its deliverer's log, and so a reader's position
/// in it: a whole number from one
/// (a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sequence(u64);

impl Sequence {
    /// The sequence number `sequence`, or a refusal naming `sequence` when it is 0.
    pub fn new(sequence: u64) -> Result<Sequence, Refusal> {
        if sequence == 0 {
            return Err(Refusal::new(
                "sequence",
                "is 0, and a sequence number is from 1",
            ));
        }
        Ok(Sequence(sequence))
    }

    /// The sequence number recutils text writes: decimal digits from 1, with no
    /// sign and no leading zero; or a refusal naming `sequence`.
    pub fn parse(text: &str) -> Result<Sequence, Refusal> {
        let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
        if !digits || text.starts_with('0') {
            return Err(Refusal::new(
                "sequence",
                format!("`{text}` is not decimal digits from 1, with no sign and no leading zero"),
            ));
        }
        let sequence = text.parse::<u64>().map_err(|_| {
            Refusal::new(
                "sequence",
                format!("`{text}` is past the largest sequence number"),
            )
        })?;
        Sequence::new(sequence)
    }

    /// The sequence number a JSON value holds, an integer from 1; or a refusal
    /// naming `sequence`.
    pub(crate) fn from_json(value: &Value) -> Result<Sequence, Refusal> {
        match value.as_u64() {
            Some(sequence) => Sequence::new(sequence),
            None => Err(Refusal::new(
                "sequence",
                format!("`{value}` is not an integer from 1"),
            )),
        }
    }

    /// The sequence number one past `last`, a log's last sequence number, 0 where it holds
    /// none; or a refusal naming `sequence` when `last` is the largest.
    pub(crate) fn after(last: u64) -> Result<Sequence, Refusal> {
        last.checked_add(1)
            .ok_or_else(|| {
                Refusal::new("sequence", "the log's last sequence number is the largest")
            })
            .and_then(Sequence::new)
    }

    /// Its value.
    pub fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Sequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
