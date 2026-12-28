//! An adapter's lines, JSON Lines on standard output: each exactly one of
//! an offer, a cursor or a completion
//! (an-adapter-line-is-one-offer-cursor-or-completion), and never an import
//! line, which a host's import operation alone reads
//! (an-import-is-written-by-the-import-operation-alone). A line is read to
//! a JSON value first and each field checked by name, so a refusal names
//! the field, and a field the contract does not name is ignored
//! (an-offer-is-taken-only-whole). A line is written as one line of compact
//! JSON, which reads back the same
//! (the-built-in-adapters-speak-the-contract-like-any-adapter).

use std::fmt;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::key::{Key, SignalId};
use crate::{Facts, Soaks};

/// One line an adapter tells its host
/// (an-adapter-line-is-one-offer-cursor-or-completion).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Line {
    #[serde(rename = "capture")]
    Offer(Offer),
    /// Opaque: kept as given, and never parsed or compared
    /// (a-cursor-is-opaque-to-all-but-its-adapter).
    #[serde(rename = "cursor")]
    Cursor(String),
    #[serde(rename = "done")]
    Done(Completion),
}

/// What is handed to a host for one event (an-offer-is-taken-only-whole).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Offer {
    pub key: Key,
    pub source: String,
    /// The time at the source, in RFC 3339 with its offset, as offered
    /// (an-event-time-is-the-time-at-the-source).
    pub event_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Paths relative to the raw place, none with a `..` segment.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub raw: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<Excerpt>,
    /// The facts its source states, each spelled as the facts and the
    /// policy spell it (an-offer-is-taken-only-whole).
    #[serde(skip_serializing_if = "Facts::is_empty")]
    pub facts: Facts,
    /// Each installation where the publisher runs the version, or a later
    /// one, with the instant its soak started, which a rule's soak reads
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir);
    /// left out of a line where there are none.
    #[serde(skip_serializing_if = "Soaks::is_empty")]
    pub soaks: Soaks,
    /// The wait this offer answers
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir): an
    /// earlier take handed its host the instant a rule holds at, and read
    /// no clock after; the host kept the wait in its own store, and offers
    /// the capture again once it is due, naming the rule and the signal
    /// that waits. Only that rule reads it. Left out of a line where there
    /// is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait: Option<Wait>,
}

/// The wait an offer answers: the rule that waits, and the signal that
/// waits on it, which the rule moves, waits on again or drops
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Wait {
    /// The rule's name, as a policy spells it.
    pub rule: String,
    /// The signal that waits, `<key>#<n>`.
    pub signal: SignalId,
}

/// An own excerpt: every field of a signal (an-offer-is-taken-only-whole).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Excerpt {
    /// Verbatim and whole, never empty.
    pub text: String,
    pub kind: Nature,
    pub asserted_by: String,
    pub assertion: String,
    pub subjects: Vec<String>,
    pub argues_with: Vec<String>,
    pub position: String,
}

/// Which of five a signal is, spelled in the field `kind`
/// (the-eight-format-rulings-of-the-capture-contract).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Nature {
    Constraint,
    Ask,
    Question,
    Commitment,
    Reaction,
}

/// The mark a complete run ends with (a-run-is-recorded-whole).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Completion {
    pub listed: u64,
    pub failed: Vec<Failure>,
}

/// One event the listing could not offer, and why (a-run-is-recorded-whole).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub what: String,
    pub why: String,
}

/// A line refused, with the field it fails on where there is one, and the
/// key it offers where it holds one as a string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Malformed {
    pub field: Option<String>,
    pub reason: String,
    pub key: Option<String>,
}

impl Nature {
    pub const ALL: [Nature; 5] = [
        Nature::Constraint,
        Nature::Ask,
        Nature::Question,
        Nature::Commitment,
        Nature::Reaction,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Nature::Constraint => "constraint",
            Nature::Ask => "ask",
            Nature::Question => "question",
            Nature::Commitment => "commitment",
            Nature::Reaction => "reaction",
        }
    }

    pub fn parse(text: &str) -> Option<Nature> {
        Nature::ALL
            .into_iter()
            .find(|nature| nature.as_str() == text)
    }
}

impl fmt::Display for Nature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Line {
    /// The line as an adapter prints it: one line of JSON, every newline
    /// inside a value escaped, with no newline at its end.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a line is always JSON")
    }
}

impl Malformed {
    pub(crate) fn line(reason: impl Into<String>) -> Malformed {
        Malformed {
            field: None,
            reason: reason.into(),
            key: None,
        }
    }

    pub(crate) fn field(field: impl Into<String>, reason: impl Into<String>) -> Malformed {
        Malformed {
            field: Some(field.into()),
            reason: reason.into(),
            key: None,
        }
    }
}

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.field {
            Some(field) => write!(f, "`{field}` {}", self.reason),
            None => f.write_str(&self.reason),
        }
    }
}

impl std::error::Error for Malformed {}

const LINE_KEYS: [&str; 3] = ["capture", "cursor", "done"];

/// The line `text` is, or why it is malformed.
pub fn read_line(text: &str) -> Result<Line, Malformed> {
    let value: Value = serde_json::from_str(text)
        .map_err(|error| Malformed::line(format!("the line is not JSON: {error}")))?;
    let Value::Object(object) = value else {
        return Err(Malformed::line("the line is not a JSON object"));
    };
    if object.contains_key("import") {
        return Err(Malformed::line(
            "the line holds `import`: an import line is read by a host's import operation and \
             never taken (63, 64)",
        ));
    }
    let held: Vec<&str> = LINE_KEYS
        .into_iter()
        .filter(|name| object.contains_key(*name))
        .collect();
    match held.as_slice() {
        [] => Err(Malformed::line(
            "the line holds none of `capture`, `cursor` and `done`",
        )),
        ["capture"] => read_offer(&object["capture"]).map(Line::Offer),
        ["cursor"] => match &object["cursor"] {
            Value::String(cursor) => Ok(Line::Cursor(cursor.clone())),
            _ => Err(Malformed::field("cursor", "is not a string")),
        },
        ["done"] => read_completion(&object["done"]).map(Line::Done),
        several => Err(Malformed::line(format!(
            "the line holds more than one of `capture`, `cursor` and `done`: {}",
            several
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(" and ")
        ))),
    }
}

fn read_offer(value: &Value) -> Result<Offer, Malformed> {
    let Value::Object(offer) = value else {
        return Err(Malformed::field("capture", "is not an object"));
    };
    let key_text = offer.get("key").and_then(Value::as_str).map(str::to_string);
    offer_fields(offer).map_err(|mut malformed| {
        malformed.key = key_text;
        malformed
    })
}

fn offer_fields(offer: &Map<String, Value>) -> Result<Offer, Malformed> {
    let key = read_key(offer, "key")?;
    let source = read_source(offer, "source")?;
    let event_at = read_event_at(offer, "event_at")?;
    let title = string(offer, "title", "title")?;
    let url = string(offer, "url", "url")?;
    let raw = match offer.get("raw") {
        None | Some(Value::Null) => Vec::new(),
        Some(value) => strings(value, "raw")?,
    };
    for (n, path) in raw.iter().enumerate() {
        check_raw_path(path).map_err(|reason| Malformed::field(format!("raw[{n}]"), reason))?;
    }
    let excerpt = match offer.get("excerpt") {
        None | Some(Value::Null) => None,
        Some(value) => Some(read_excerpt(value)?),
    };
    let facts = match offer.get("facts") {
        None | Some(Value::Null) => Facts::new(),
        Some(value) => {
            Facts::stated(value).map_err(|error| Malformed::field(error.field, error.reason))?
        }
    };
    let soaks = match offer.get("soaks") {
        None | Some(Value::Null) => Soaks::new(),
        Some(value) => {
            Soaks::stated(value).map_err(|error| Malformed::field(error.field, error.reason))?
        }
    };
    let wait = match offer.get("wait") {
        None | Some(Value::Null) => None,
        Some(value) => Some(read_wait(value)?),
    };
    if wait.is_some() && excerpt.is_some() {
        return Err(Malformed::field(
            "excerpt",
            "is given with a wait: an offer that answers a wait has no signal of its own, \
             since the signal that waits is its signal",
        ));
    }
    Ok(Offer {
        key,
        source,
        event_at,
        title,
        url,
        raw,
        excerpt,
        facts,
        soaks,
        wait,
    })
}

/// The wait an offer's `wait` names: an object of `rule`, a rule's name as
/// a policy spells it, and `signal`, the signal that waits
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
fn read_wait(value: &Value) -> Result<Wait, Malformed> {
    let Value::Object(wait) = value else {
        return Err(Malformed::field(
            "wait",
            "is not an object of `rule` and `signal`",
        ));
    };
    let rule = required_string(wait, "rule", "wait.rule")?;
    if !weir_policy::is_rule_name(&rule) {
        return Err(Malformed::field(
            "wait.rule",
            format!("is `{rule}`, not a rule's name: lowercase letters, digits and `-`"),
        ));
    }
    let signal = required_string(wait, "signal", "wait.signal")?;
    let signal =
        SignalId::parse(&signal).map_err(|reason| Malformed::field("wait.signal", reason))?;
    Ok(Wait { rule, signal })
}

/// A raw path names a file inside the raw place: relative, and with no
/// `..` segment. Where it resolves on disk is the host's to check.
fn check_raw_path(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("is empty".to_string());
    }
    if path.starts_with('/') {
        return Err(format!(
            "is `{path}`, which is not relative to the raw place"
        ));
    }
    if path.split('/').any(|segment| segment == "..") {
        return Err(format!("is `{path}`, which has a `..` segment"));
    }
    Ok(())
}

fn read_excerpt(value: &Value) -> Result<Excerpt, Malformed> {
    let Value::Object(excerpt) = value else {
        return Err(Malformed::field("excerpt", "is not an object"));
    };
    let text = required_string(excerpt, "text", "excerpt.text")?;
    if text.is_empty() {
        return Err(Malformed::field("excerpt.text", "is empty"));
    }
    let kind = read_nature(excerpt, "kind", "excerpt.kind")?;
    let asserted_by = required_string(excerpt, "asserted_by", "excerpt.asserted_by")?;
    let assertion = required_string(excerpt, "assertion", "excerpt.assertion")?;
    let subjects = required(excerpt, "subjects", "excerpt.subjects")
        .and_then(|value| strings(value, "excerpt.subjects"))?;
    let argues_with = required(excerpt, "argues_with", "excerpt.argues_with")
        .and_then(|value| strings(value, "excerpt.argues_with"))?;
    let position = required_string(excerpt, "position", "excerpt.position")?;
    Ok(Excerpt {
        text,
        kind,
        asserted_by,
        assertion,
        subjects,
        argues_with,
        position,
    })
}

fn read_completion(value: &Value) -> Result<Completion, Malformed> {
    let Value::Object(done) = value else {
        return Err(Malformed::field("done", "is not an object"));
    };
    let listed = required(done, "listed", "done.listed")?
        .as_u64()
        .ok_or_else(|| Malformed::field("done.listed", "is not a count"))?;
    let Value::Array(entries) = required(done, "failed", "done.failed")? else {
        return Err(Malformed::field("done.failed", "is not a list"));
    };
    let mut failed = Vec::with_capacity(entries.len());
    for (n, entry) in entries.iter().enumerate() {
        let path = format!("done.failed[{n}]");
        let Value::Object(entry) = entry else {
            return Err(Malformed::field(path, "is not an object"));
        };
        failed.push(Failure {
            what: required_string(entry, "what", &format!("{path}.what"))?,
            why: required_string(entry, "why", &format!("{path}.why"))?,
        });
    }
    Ok(Completion { listed, failed })
}

/// The key the field `key` holds, by the key rule
/// (one-event-has-one-key-everywhere); `path` names the field in a refusal,
/// as `key` or `import.capture.key`.
pub(crate) fn read_key(object: &Map<String, Value>, path: &str) -> Result<Key, Malformed> {
    let key_text = required_string(object, "key", path)?;
    Key::parse(&key_text)
        .map_err(|error| Malformed::field(path, format!("is `{key_text}`: {error}")))
}

/// The source the field `source` names, never empty
/// (an-offer-is-taken-only-whole).
pub(crate) fn read_source(object: &Map<String, Value>, path: &str) -> Result<String, Malformed> {
    let source = required_string(object, "source", path)?;
    if source.is_empty() {
        return Err(Malformed::field(path, "is empty"));
    }
    Ok(source)
}

/// The event time the field `event_at` holds, in RFC 3339 with its offset,
/// kept as written (an-event-time-is-the-time-at-the-source). It is read by
/// [`weir_policy::instant`], the parse that reads a soak's start, so the
/// two refuse the same texts.
pub(crate) fn read_event_at(object: &Map<String, Value>, path: &str) -> Result<String, Malformed> {
    let event_at = required_string(object, "event_at", path)?;
    if weir_policy::instant(&event_at).is_none() {
        return Err(Malformed::field(
            path,
            format!("is `{event_at}`, not an RFC 3339 time with an offset"),
        ));
    }
    Ok(event_at)
}

/// The nature the field `name` spells, one of the five.
pub(crate) fn read_nature(
    object: &Map<String, Value>,
    name: &str,
    path: &str,
) -> Result<Nature, Malformed> {
    let kind_text = required_string(object, name, path)?;
    Nature::parse(&kind_text).ok_or_else(|| {
        Malformed::field(
            path,
            format!(
                "is `{kind_text}`, not one of {}",
                Nature::ALL.map(Nature::as_str).join(", ")
            ),
        )
    })
}

pub(crate) fn required<'a>(
    object: &'a Map<String, Value>,
    name: &str,
    path: &str,
) -> Result<&'a Value, Malformed> {
    match object.get(name) {
        None | Some(Value::Null) => Err(Malformed::field(path, "is missing")),
        Some(value) => Ok(value),
    }
}

pub(crate) fn required_string(
    object: &Map<String, Value>,
    name: &str,
    path: &str,
) -> Result<String, Malformed> {
    string(object, name, path)?.ok_or_else(|| Malformed::field(path, "is missing"))
}

/// An optional string: absent or `null` is none.
pub(crate) fn string(
    object: &Map<String, Value>,
    name: &str,
    path: &str,
) -> Result<Option<String>, Malformed> {
    match object.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(Malformed::field(path, "is not a string")),
    }
}

pub(crate) fn strings(value: &Value, path: &str) -> Result<Vec<String>, Malformed> {
    let Value::Array(items) = value else {
        return Err(Malformed::field(path, "is not a list of strings"));
    };
    items
        .iter()
        .enumerate()
        .map(|(n, item)| match item {
            Value::String(text) => Ok(text.clone()),
            _ => Err(Malformed::field(format!("{path}[{n}]"), "is not a string")),
        })
        .collect()
}
