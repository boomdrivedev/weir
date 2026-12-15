//! A capture's soaks: each installation where the publisher runs the
//! version, or a later one, with the instant its soak of it started
//! (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
//!
//! In flight they are an offer's `soaks`, an object of each installation's
//! name and its start, an RFC 3339 date-time with its offset. At rest they
//! are one `soak` field for each installation, `<start> <installation>`,
//! the start in RFC 3339 in UTC and the name as a JSON string, in the
//! order of the names. A start and a capture's event time are read by one
//! parse, [`instant`].

use std::collections::BTreeMap;
use std::fmt;

use jiff::Timestamp;
use serde::{Serialize, Serializer};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// The instant an RFC 3339 date-time with its offset spells, or none: the
/// one parse of a soak's start and of a capture's event time, in flight and
/// as a match reads its age (an-event-time-is-the-time-at-the-source). It
/// takes RFC 3339 alone, never the wider ISO 8601 grammar: a time with no
/// seconds, an offset with no colon, a basic date, a bracketed zone and a
/// leap second off the end of a UTC day are each none.
pub fn instant(text: &str) -> Option<Timestamp> {
    let read = OffsetDateTime::parse(text, &Rfc3339).ok()?;
    Timestamp::new(
        read.unix_timestamp(),
        i32::try_from(read.nanosecond()).ok()?,
    )
    .ok()
}

/// A capture's soaks: each installation's name, a text that is not empty,
/// with the instant its soak started, in the order of the names
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir). A
/// rule's soak reads them against the time its reading is given, and a
/// soak that has not passed then answers the time it holds at, which its
/// host keeps as the rule's wait.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Soaks {
    soaks: BTreeMap<String, Timestamp>,
}

/// Why soaks were refused, naming the field: `soaks`, or
/// `soaks.<installation>` for one start, in flight, and `soak` at rest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoakError {
    /// The field refused.
    pub field: String,
    /// Why.
    pub reason: String,
}

impl SoakError {
    fn new(field: impl Into<String>, reason: impl Into<String>) -> SoakError {
        SoakError {
            field: field.into(),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for SoakError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` {}", self.field, self.reason)
    }
}

impl std::error::Error for SoakError {}

const NOT_SOAKS: &str = "is not an object of each installation's name and the start of its \
                         soak, an RFC 3339 date-time with its offset";

impl Soaks {
    /// No soaks.
    pub const fn new() -> Soaks {
        Soaks {
            soaks: BTreeMap::new(),
        }
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.soaks.is_empty()
    }

    /// The start of the soak of `installation`, or none where the capture
    /// states no soak for it.
    pub fn get(&self, installation: &str) -> Option<Timestamp> {
        self.soaks.get(installation).copied()
    }

    /// Each installation's name with the start of its soak, in the names'
    /// order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Timestamp)> {
        self.soaks
            .iter()
            .map(|(installation, start)| (installation.as_str(), *start))
    }

    /// Sets the start of the soak of `installation`, as a caller gives the
    /// soaks a match is read over. The name is the caller's to keep from
    /// being empty.
    pub fn insert(&mut self, installation: &str, start: Timestamp) {
        self.soaks.insert(installation.to_string(), start);
    }

    /// The soaks of an offer's `soaks` object
    /// (an-offer-is-taken-only-whole,
    /// a-soak-names-an-installation-and-a-duration-in-timber-and-weir):
    /// each key an installation's name that is not empty, each value the
    /// start of its soak, an RFC 3339 date-time with its offset, read by
    /// the parse that reads a capture's event time.
    pub fn stated(json: &serde_json::Value) -> Result<Soaks, SoakError> {
        let serde_json::Value::Object(object) = json else {
            return Err(SoakError::new("soaks", NOT_SOAKS));
        };
        let mut soaks = Soaks::new();
        for (installation, start) in object {
            if installation.is_empty() {
                return Err(SoakError::new(
                    "soaks",
                    "names an installation with no name",
                ));
            }
            let field = format!("soaks.{installation}");
            let serde_json::Value::String(text) = start else {
                return Err(SoakError::new(
                    field,
                    "is not a text: the start of a soak is an RFC 3339 date-time with its offset",
                ));
            };
            let start = instant(text).ok_or_else(|| {
                SoakError::new(
                    &field,
                    format!("is `{text}`, not an RFC 3339 date-time with its offset"),
                )
            })?;
            soaks.insert(installation, start);
        }
        Ok(soaks)
    }

    /// The soaks as an object of each installation's name and its start in
    /// RFC 3339 in UTC, which [`Soaks::stated`] reads back.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::Value::Object(
            self.soaks
                .iter()
                .map(|(installation, start)| {
                    (
                        installation.clone(),
                        serde_json::Value::String(start.to_string()),
                    )
                })
                .collect(),
        )
    }

    /// The soaks at rest: one text per installation, `<start>
    /// <installation as JSON>`, the start in RFC 3339 in UTC, in the names'
    /// order, each the value of one `soak` field
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    pub fn to_fields(&self) -> Vec<String> {
        self.soaks
            .iter()
            .map(|(installation, start)| {
                format!(
                    "{start} {}",
                    serde_json::Value::String(installation.clone())
                )
            })
            .collect()
    }

    /// The soaks `soak` fields hold, each `<start> <installation as
    /// JSON>`, the start in RFC 3339 in UTC; a field of another shape, or a
    /// second field of one installation, is refused naming `soak`.
    pub fn from_fields<'a>(fields: impl IntoIterator<Item = &'a str>) -> Result<Soaks, SoakError> {
        let mut soaks = Soaks::new();
        for field in fields {
            let (installation, start) = at_rest(field).ok_or_else(|| {
                SoakError::new(
                    "soak",
                    format!(
                        "is `{field}`, not the start of a soak in RFC 3339 in UTC, one blank and \
                         the installation's name as a JSON string that is not empty"
                    ),
                )
            })?;
            if soaks.soaks.contains_key(&installation) {
                return Err(SoakError::new(
                    "soak",
                    format!("is `{field}`, a second soak of `{installation}`"),
                ));
            }
            soaks.soaks.insert(installation, start);
        }
        Ok(soaks)
    }
}

/// The installation and the start of one `soak` field, where it is of that
/// shape: the start spelled as [`Soaks::to_fields`] spells it.
fn at_rest(field: &str) -> Option<(String, Timestamp)> {
    let (start, json) = field.split_once(' ')?;
    let start = instant(start).filter(|read| read.to_string() == start)?;
    if json.trim() != json {
        return None;
    }
    match serde_json::from_str(json).ok()? {
        serde_json::Value::String(installation) if !installation.is_empty() => {
            Some((installation, start))
        }
        _ => None,
    }
}

impl Serialize for Soaks {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_json().serialize(serializer)
    }
}
