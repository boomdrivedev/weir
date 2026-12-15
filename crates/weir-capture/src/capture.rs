//! The capture's record, `weir-capture/2`: one event as an inbox records
//! it, in recutils (records-are-recutils-at-rest-and-json-in-flight,
//! every-record-names-its-format-and-major). Its own signal is handed to
//! the inbox beside it, and recorded by `weir-signals`.

use std::fmt;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::key::{Key, SignalId};
use crate::line::Wait;
use crate::rec::{self, RecError, Record};
use crate::{Facts, Soaks};

/// The format and major every capture's record names
/// (every-record-names-its-format-and-major).
pub const FORMAT: &str = "weir-capture/2";

/// How a capture came in.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CameIn {
    /// From a run of the adapter named.
    Run(String),
    Intake,
    /// By an import of the body named.
    Import(String),
}

impl CameIn {
    /// `run:<adapter>`, `intake` or `import:<body>`.
    pub fn parse(text: &str) -> Option<CameIn> {
        if text == "intake" {
            return Some(CameIn::Intake);
        }
        if let Some(adapter) = text.strip_prefix("run:") {
            return (!adapter.is_empty()).then(|| CameIn::Run(adapter.to_string()));
        }
        if let Some(body) = text.strip_prefix("import:") {
            return (!body.is_empty()).then(|| CameIn::Import(body.to_string()));
        }
        None
    }
}

impl fmt::Display for CameIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CameIn::Run(adapter) => write!(f, "run:{adapter}"),
            CameIn::Intake => f.write_str("intake"),
            CameIn::Import(body) => write!(f, "import:{body}"),
        }
    }
}

/// One capture, as its record holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capture {
    pub key: Key,
    pub source: String,
    /// As offered (an-event-time-is-the-time-at-the-source).
    pub event_at: String,
    pub title: Option<String>,
    pub url: Option<String>,
    /// `<machine>:<path>`, only where something was banked
    /// (raw-material-is-banked-whole-before-its-capture).
    pub pointer: Option<String>,
    pub came_in: CameIn,
    /// The machine that took it, by its short hostname
    /// (the-eight-format-rulings-of-the-capture-contract).
    pub machine: String,
    /// When it was taken, in RFC 3339 in UTC.
    pub taken_at: String,
    /// That it has no own signal and no reading
    /// (a-capture-its-own-signal-and-a-rules-move-land-in-one-write).
    pub unread: bool,
    /// The wait its offer answers, written as `wait_rule` and
    /// `wait_signal` after `unread`; none for a capture that answers none
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir). An
    /// earlier take handed the instant the rule holds at and read no clock
    /// after; the capture's host kept the wait in its own store, and offered
    /// this capture once it was due, naming the rule and the signal that
    /// waits. Only that rule read it, so it has no signal of its own and is
    /// not unread.
    pub wait: Option<Wait>,
    /// The soaks its offer stated, written after its wait as one `soak`
    /// field per installation, in the names' order, so that a later reading
    /// of a signal reads the same soaks
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    pub soaks: Soaks,
    /// The facts its offer stated, written last as one `fact` field per
    /// value; never a joined fact
    /// (a-fact-is-a-name-with-values-of-one-of-three-sorts).
    pub facts: Facts,
}

impl Capture {
    /// The record, `format` first, then the other fields in order, each
    /// with no value left out.
    pub fn to_record(&self) -> Record {
        let mut record = Record::new();
        record.push("format", FORMAT);
        record.push("key", self.key.as_str());
        record.push("source", self.source.as_str());
        record.push("event_at", self.event_at.as_str());
        record.push_optional("title", self.title.as_deref());
        record.push_optional("url", self.url.as_deref());
        record.push_optional("pointer", self.pointer.as_deref());
        record.push("came_in", self.came_in.to_string());
        record.push("machine", self.machine.as_str());
        record.push("taken_at", self.taken_at.as_str());
        record.push("unread", if self.unread { "yes" } else { "no" });
        if let Some(wait) = &self.wait {
            record.push("wait_rule", wait.rule.as_str());
            record.push("wait_signal", wait.signal.to_string());
        }
        record.push_list("soak", &self.soaks.to_fields());
        record.push_list("fact", &self.facts.to_fields());
        record
    }

    /// The record as `capture.rec` holds it.
    pub fn to_rec(&self) -> String {
        rec::write(&[self.to_record()])
    }

    /// The capture of a `weir-capture/2` record, refused naming the field
    /// that is missing, given twice or not of its shape. A field the format
    /// does not name is ignored.
    pub fn from_record(record: &Record) -> Result<Capture, RecError> {
        let format = record.required("format")?;
        if format != FORMAT {
            return Err(RecError::field(
                "format",
                format!("is `{format}`, not `{FORMAT}`"),
            ));
        }
        let key_text = record.required("key")?;
        let key = Key::parse(key_text)
            .map_err(|error| RecError::field("key", format!("is `{key_text}`: {error}")))?;
        let event_at = time(record, "event_at")?;
        let came_in_text = record.required("came_in")?;
        let came_in = CameIn::parse(came_in_text).ok_or_else(|| {
            RecError::field(
                "came_in",
                format!("is `{came_in_text}`, not run:<adapter>, intake or import:<body>"),
            )
        })?;
        let facts = Facts::from_fields(record.get_all("fact"))
            .map_err(|error| RecError::field(error.field, error.reason))?;
        let soaks = Soaks::from_fields(record.get_all("soak"))
            .map_err(|error| RecError::field(error.field, error.reason))?;
        let wait = wait(record)?;
        let unread = match record.required("unread")? {
            "yes" => true,
            "no" => false,
            other => {
                return Err(RecError::field(
                    "unread",
                    format!("is `{other}`, not yes or no"),
                ))
            }
        };
        Ok(Capture {
            key,
            source: record.required("source")?.to_string(),
            event_at,
            title: record.single("title")?.map(str::to_string),
            url: record.single("url")?.map(str::to_string),
            pointer: record.single("pointer")?.map(str::to_string),
            came_in,
            machine: record.required("machine")?.to_string(),
            taken_at: time(record, "taken_at")?,
            unread,
            wait,
            soaks,
            facts,
        })
    }

    /// The capture `capture.rec` holds: exactly one record.
    pub fn from_rec(text: &str) -> Result<Capture, RecError> {
        match rec::read(text)?.as_slice() {
            [record] => Capture::from_record(record),
            records => Err(RecError::text(format!(
                "a capture's record is one record, and this text holds {}",
                records.len()
            ))),
        }
    }
}

/// The wait a record's `wait_rule` and `wait_signal` name, both or
/// neither: a rule's name as a policy spells it, and the signal that waits
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
fn wait(record: &Record) -> Result<Option<Wait>, RecError> {
    let rule = record.single("wait_rule")?;
    let signal = record.single("wait_signal")?;
    let (rule, signal) = match (rule, signal) {
        (None, None) => return Ok(None),
        (Some(rule), Some(signal)) => (rule, signal),
        (Some(_), None) => {
            return Err(RecError::field(
                "wait_signal",
                "is missing: a capture that answers a wait names its rule and the signal that \
                 waits",
            ))
        }
        (None, Some(_)) => {
            return Err(RecError::field(
                "wait_rule",
                "is missing: a capture that answers a wait names its rule and the signal that \
                 waits",
            ))
        }
    };
    if !weir_policy::is_rule_name(rule) {
        return Err(RecError::field(
            "wait_rule",
            format!("is `{rule}`, not a rule's name: lowercase letters, digits and `-`"),
        ));
    }
    let signal =
        SignalId::parse(signal).map_err(|reason| RecError::field("wait_signal", reason))?;
    Ok(Some(Wait {
        rule: rule.to_string(),
        signal,
    }))
}

fn time(record: &Record, name: &str) -> Result<String, RecError> {
    let text = record.required(name)?;
    OffsetDateTime::parse(text, &Rfc3339)
        .map(|_| text.to_string())
        .map_err(|_| RecError::field(name, format!("is `{text}`, not an RFC 3339 time")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_a_run() -> Capture {
        Capture {
            key: Key::parse("release/mise/2026.10.10").unwrap(),
            source: "release".into(),
            event_at: "2026-10-10T14:02:11Z".into(),
            title: Some("mise 2026.10.10".into()),
            url: Some("https://github.com/jdx/mise/releases/tag/v2026.10.10".into()),
            pointer: Some("deneb:/data/inbox/release/mise/2026.10.10".into()),
            came_in: CameIn::Run("releases".into()),
            machine: "deneb".into(),
            taken_at: "2026-10-17T04:30:05Z".into(),
            unread: false,
            wait: None,
            soaks: Soaks::new(),
            facts: Facts::new(),
        }
    }

    #[test]
    fn a_soak_field_out_of_shape_refuses_the_record() {
        let written = from_a_run().to_rec();
        for field in [
            "soak: production 2026-12-14T09:00:00Z\n",
            "soak: 2026-12-14T09:00:00Z production\n",
            "soak: 2026-12-14T09:00:00Z \"\"\n",
        ] {
            let changed = format!("{written}{field}");
            let error = Capture::from_rec(&changed).unwrap_err();
            assert_eq!(error.field.as_deref(), Some("soak"), "{changed}");
        }
    }

    #[test]
    fn a_wait_field_out_of_shape_refuses_the_record() {
        let written = from_a_run().to_rec();
        for (fields, field) in [
            (
                "wait_rule: after-production\nwait_signal: release/x/1.4.1\n",
                "wait_signal",
            ),
            (
                "wait_rule: after-production\nwait_signal: release/x/1.4.1#0\n",
                "wait_signal",
            ),
            ("wait_rule: after-production\n", "wait_signal"),
            ("wait_signal: release/x/1.4.1#1\n", "wait_rule"),
            (
                "wait_rule: After_Production\nwait_signal: release/x/1.4.1#1\n",
                "wait_rule",
            ),
        ] {
            let changed = format!("{written}{fields}");
            let error = Capture::from_rec(&changed).unwrap_err();
            assert_eq!(error.field.as_deref(), Some(field), "{changed}");
        }
    }

    #[test]
    fn a_fact_field_out_of_shape_refuses_the_record() {
        let written = from_a_run().to_rec();
        for field in [
            "fact: level patch\n",
            "fact: says \"request\"\n",
            "fact: attendee.client true\n",
            "fact: level\n",
        ] {
            let changed = format!("{written}{field}");
            let error = Capture::from_rec(&changed).unwrap_err();
            assert_eq!(error.field.as_deref(), Some("fact"), "{changed}");
        }
    }

    #[test]
    fn a_record_not_of_the_format_is_refused_naming_the_field() {
        let written = from_a_run().to_rec();
        for (from, to, field) in [
            ("format: weir-capture/2", "format: weir-signal/1", "format"),
            ("format: weir-capture/2", "format: weir-capture/1", "format"),
            ("key: release/mise/2026.10.10", "key: moves/x", "key"),
            ("source: release\n", "", "source"),
            ("came_in: run:releases", "came_in: cron", "came_in"),
            ("unread: no", "unread: maybe", "unread"),
            (
                "taken_at: 2026-10-17T04:30:05Z",
                "taken_at: yesterday",
                "taken_at",
            ),
            (
                "machine: deneb\n",
                "machine: deneb\nmachine: vega\n",
                "machine",
            ),
        ] {
            let changed = written.replace(from, to);
            let error = Capture::from_rec(&changed).unwrap_err();
            assert_eq!(error.field.as_deref(), Some(field), "{changed}");
        }
        assert!(Capture::from_rec("").is_err());
        assert!(Capture::from_rec(&format!("{written}\n{written}")).is_err());
    }
}
