//! Taking lines: the seven steps a host takes each line of a run or an
//! intake in, fixed here so that every host takes the same lines the same
//! way (two-hosts-given-the-same-lines-write-the-same-records). The host
//! hands in what is its own: its inbox and its raw bank on this machine,
//! as the two traits below, and the machine's name, the taken-at time, the
//! limit and how the lines came in, as a [`Take`]
//! (no-crate-keeps-state-or-outlives-its-call).

use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::path::Path;

use jiff::tz::TimeZone;
use serde::Serialize;
use serde_json::{Map, Value};
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use weir_policy::{Answer, Facts, Holds, Outcome, People, Policy, Priority, Rule, Stated};

use crate::capture::{CameIn, Capture};
use crate::cut::{cut, LeftOut, SMALLEST_LIMIT};
use crate::key::{Key, SignalId};
use crate::line::{read_line, read_not_taken, Failure, Line, Nature, NotTaken, Offer, Wait};

/// Why an inbox or a bank refused, in its own words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal(pub String);

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refusal {}

/// The host's inbox, as taking needs it.
pub trait Inbox {
    /// Whether the inbox holds a capture under `key`
    /// (an-inbox-holds-one-capture-per-key).
    fn holds(&self, key: &Key) -> bool;

    /// Writes the capture and its own signal, when it has one, in one
    /// write (a-capture-its-own-signal-and-a-rules-move-land-in-one-write);
    /// or answers that the tip the write would land on holds its key, which
    /// another writer landed first, and writes nothing
    /// (an-inbox-holds-one-capture-per-key); or refuses naming why.
    fn write(&mut self, taken: &Taken) -> Result<Wrote, Refusal>;
}

/// What the inbox's write did with a capture: wrote it, or found its key
/// held at the tip the write would land on
/// (an-inbox-holds-one-capture-per-key,
/// a-key-held-at-the-tip-is-counted-held-and-its-bank-let-go).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrote {
    /// The capture is written.
    Taken,
    /// Another writer landed the key first, and nothing is written.
    Held,
}

/// The host's raw bank on this machine.
pub trait Bank {
    /// Banks a capture's raw files, whole and byte for byte, and the whole
    /// text of its own excerpt when that was cut, under the capture's name
    /// (raw-material-is-banked-whole-before-its-capture,
    /// the-excerpt-cut-is-one-function); returns the path on this machine
    /// where the capture's material now lies.
    fn bank(
        &mut self,
        key: &Key,
        files: &[RawFile],
        whole_excerpt: Option<&str>,
    ) -> Result<String, Refusal>;

    /// Removes what [`Bank::bank`] banked for `key`, whose capture was not
    /// written, so nothing a taken capture does not name is kept
    /// (raw-material-is-banked-whole-before-its-capture).
    fn discard(&mut self, key: &Key);
}

/// One raw file an offer names: its path relative to the raw place, as
/// offered, and its bytes as the adapter wrote them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// What one write hands the inbox: the capture, with its own signal when
/// its offer carried an own excerpt or a rule matched it as it landed
/// (a-capture-its-own-signal-and-a-rules-move-land-in-one-write), and the
/// move of the rule its keeper's policy gave
/// (take-reads-the-policy-in-the-captures-write).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub capture: Capture,
    pub own_signal: Option<OwnSignal>,
    /// The move of the first rule whose match held, written in the
    /// capture's write, none where the take was given no policy or no rule
    /// matched (take-reads-the-policy-in-the-captures-write). A rule whose
    /// launch runs in no repository for its capture makes no move, and its
    /// signal stands unmoved
    /// (a-releases-work-runs-in-each-repository-that-takes-it).
    pub rule_move: Option<RuleMove>,
    /// The wait of the first rule whose match holds at a later instant, in
    /// place of its move, none where no rule waits
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    /// The take hands the instant the rule holds at and reads no clock
    /// after: the capture's host keeps the wait in its own store, and
    /// offers the capture again once it is due, naming the rule and the
    /// signal that waits, and only that rule reads it then.
    pub rule_wait: Option<RuleWait>,
}

/// A rule's move of a signal by `rule:<rule>`, in no batch
/// (take-reads-the-policy-in-the-captures-write).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleMove {
    /// The rule's name.
    pub rule: String,
    /// The signal it moves: its capture's own, `<key>#1`, or, for a capture
    /// that answers a wait, the signal that waits
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    pub signal: SignalId,
    pub outcome: RuleOutcome,
}

/// A rule's wait: the rule, the signal that waits on it, and the instant
/// its match holds at, which the take hands in place of a move
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir). The
/// take reads no clock after it hands the wait: the capture's host keeps
/// the wait in its own store, and once it is due offers the capture again,
/// naming the rule and the signal that waits, and only that rule reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleWait {
    /// The rule's name.
    pub rule: String,
    /// The signal that waits: its capture's own, `<key>#1`, or, for a
    /// capture that answers a wait, the signal that waited.
    pub signal: SignalId,
    /// The instant the rule's match holds at, in RFC 3339 in UTC.
    pub until: String,
}

/// What a rule's move does (take-reads-the-policy-in-the-captures-write).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleOutcome {
    /// A join, for a rule that launches or gives a person's turn: into
    /// the rule's current item at the tip the write lands on, or into the
    /// item it makes under `item` where the rule has none
    /// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
    Join { priority: Priority, item: String },
    /// A drop, with the rule's reason
    /// (take-reads-the-policy-in-the-captures-write).
    Drop { reason: String },
}

/// A capture's own signal, as `weir-signals` records it: every field as
/// offered but its excerpt, which is the text as cut
/// (the-excerpt-cut-is-one-function); or a rule's own signal of a capture
/// with no own excerpt, its capture's title, or its key, with no nature
/// (a-signals-excerpt-stands-verbatim-in-its-raw-material).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnSignal {
    /// `<key>#1` (a-signals-identity-is-its-key-and-its-number).
    pub signal: String,
    /// None for an own signal a rule made.
    pub kind: Option<Nature>,
    pub asserted_by: String,
    pub assertion: String,
    pub subjects: Vec<String>,
    pub argues_with: Vec<String>,
    pub position: String,
    /// The excerpt's text as cut, whole when within the limit.
    pub excerpt: String,
    /// What the cut left out, where it cut.
    pub cut: Option<LeftOut>,
}

/// What the host hands taking: the machine taking, by its short hostname
/// (the-eight-format-rulings-of-the-capture-contract), when, the limit,
/// and how the lines came in; and, where it keeps one, its keeper's policy,
/// its people list and the machine's time zone
/// (two-hosts-given-the-same-lines-write-the-same-records).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Take {
    machine: String,
    taken_at: String,
    /// The taken-at time, the time a rule is read at
    /// (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome).
    taken_at_instant: jiff::Timestamp,
    limit: usize,
    came_in: CameIn,
    keeper: Option<Keeper>,
}

/// A keeper's policy, the people list its facts are joined from, and the
/// time zone a rule's window is read in
/// (weir-policy-alone-reads-the-facts-the-people-list-and-the-policy,
/// cadence-reads-a-schedule-the-last-run-and-now-alone).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Keeper {
    policy: Policy,
    people: People,
    zone: TimeZone,
}

/// Why a [`Take`] could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TakeError {
    /// Below [`SMALLEST_LIMIT`], where the closing line might not fit.
    Limit(usize),
    /// Empty, or holding a `:` or a blank, which a pointer cannot name.
    Machine(String),
    /// A time RFC 3339 cannot write.
    TakenAt(String),
}

impl fmt::Display for TakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TakeError::Limit(limit) => write!(
                f,
                "the limit {limit} is too short for the closing line: the smallest it may be is \
                 {SMALLEST_LIMIT} bytes, the closing line at its widest"
            ),
            TakeError::Machine(machine) => write!(
                f,
                "the machine `{machine}` is not a short hostname a pointer can name"
            ),
            TakeError::TakenAt(reason) => write!(f, "the taken-at time: {reason}"),
        }
    }
}

impl std::error::Error for TakeError {}

impl Take {
    /// A take on `machine` at `taken_at`, recorded in UTC, cutting own
    /// excerpts at `limit` bytes; a limit below [`SMALLEST_LIMIT`] is
    /// refused here, before [`take`] can read a line with it.
    pub fn new(
        machine: impl Into<String>,
        taken_at: OffsetDateTime,
        limit: usize,
        came_in: CameIn,
    ) -> Result<Take, TakeError> {
        if limit < SMALLEST_LIMIT {
            return Err(TakeError::Limit(limit));
        }
        let machine = machine.into();
        if machine.is_empty() || machine.chars().any(|c| c == ':' || c.is_whitespace()) {
            return Err(TakeError::Machine(machine));
        }
        let taken_at_instant =
            jiff::Timestamp::new(taken_at.unix_timestamp(), taken_at.nanosecond() as i32)
                .map_err(|error| TakeError::TakenAt(error.to_string()))?;
        let taken_at = taken_at
            .to_offset(UtcOffset::UTC)
            .format(&Rfc3339)
            .map_err(|error| TakeError::TakenAt(error.to_string()))?;
        Ok(Take {
            machine,
            taken_at,
            taken_at_instant,
            limit,
            came_in,
            keeper: None,
        })
    }

    /// The take, given its keeper's policy, the people list and the
    /// machine's time zone, reads the policy in each capture's write
    /// (take-reads-the-policy-in-the-captures-write). A take given none
    /// reads no rule.
    pub fn with_policy(self, policy: Policy, people: People, zone: TimeZone) -> Take {
        Take {
            keeper: Some(Keeper {
                policy,
                people,
                zone,
            }),
            ..self
        }
    }

    pub fn machine(&self) -> &str {
        &self.machine
    }

    /// In RFC 3339, in UTC.
    pub fn taken_at(&self) -> &str {
        &self.taken_at
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    pub fn came_in(&self) -> &CameIn {
        &self.came_in
    }
}

/// One line refused: its number, from 1, the key it offered where it had
/// one, and why (a-run-is-recorded-whole).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Refused {
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub reason: String,
}

/// What taking reports of a run or an intake (a-run-is-recorded-whole),
/// which the host keeps or prints as JSON
/// (records-are-recutils-at-rest-and-json-in-flight), as `weir-report/2`
/// when it prints it last (weir-conform-holds-a-host-through-one-seam).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    /// The keys taken, in the order of their lines.
    pub taken: Vec<Key>,
    pub held: u64,
    pub refused: Vec<Refused>,
    /// How many events the completion said the listing held, where a
    /// completion was read.
    pub listed: Option<u64>,
    /// Each failure the completion named.
    pub failed: Vec<Failure>,
    /// Each item the completion named as not taken, as it gave it, apart
    /// from the failures (each-version-carries-the-path-of-what-caused-it).
    /// It changes neither whether the run is complete nor the cursor kept.
    pub not_taken: Vec<NotTaken>,
    /// The last cursor a run's lines held. Only a run keeps a cursor: an
    /// intake's or an import's lines keep none.
    #[serde(skip)]
    pub last_cursor: Option<String>,
    /// Set by [`Report::finish`].
    pub complete: bool,
    /// The cursor kept, set by [`Report::finish`].
    pub cursor: Option<String>,
}

impl Report {
    /// The report of a run that has ended: complete only when a completion
    /// was read and the adapter exited reporting success, and the last
    /// cursor read kept only then (a-run-is-recorded-whole). An intake,
    /// where no adapter ran, finishes with `true`.
    pub fn finish(mut self, exited_ok: bool) -> Report {
        self.complete = exited_ok && self.listed.is_some();
        self.cursor = if self.complete {
            self.last_cursor.clone()
        } else {
            None
        };
        self
    }

    /// The report as a host prints it, last of everything it prints
    /// (weir-conform-holds-a-host-through-one-seam): one line of compact
    /// JSON naming [`REPORT_FORMAT`], then the keys taken, the count held,
    /// each refusal, the listing's count where a completion was read, each
    /// failure, each item not taken, an empty list where there is none, the
    /// cursor kept where one was, and whether the run was complete
    /// (a-run-is-recorded-whole,
    /// every-record-names-its-format-and-major).
    pub fn to_json(&self) -> String {
        let written = Written {
            format: REPORT_FORMAT,
            taken: &self.taken,
            held: self.held,
            refused: &self.refused,
            listed: self.listed,
            failed: &self.failed,
            not_taken: &self.not_taken,
            cursor: self.cursor.as_deref(),
            complete: self.complete,
        };
        serde_json::to_string(&written).expect("a report is always JSON")
    }
}

/// The format and major a printed report names
/// (every-record-names-its-format-and-major).
pub const REPORT_FORMAT: &str = "weir-report/2";

/// A report as [`Report::to_json`] writes it, its fields in this order.
#[derive(Serialize)]
struct Written<'a> {
    format: &'static str,
    taken: &'a [Key],
    held: u64,
    refused: &'a [Refused],
    #[serde(skip_serializing_if = "Option::is_none")]
    listed: Option<u64>,
    failed: &'a [Failure],
    not_taken: &'a [NotTaken],
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<&'a str>,
    complete: bool,
}

/// A printed report refused, naming the field where there is one
/// (`refused[1].line`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportError {
    pub field: Option<String>,
    pub reason: String,
}

impl ReportError {
    fn whole(reason: impl Into<String>) -> ReportError {
        ReportError {
            field: None,
            reason: reason.into(),
        }
    }

    fn field(field: impl Into<String>, reason: impl Into<String>) -> ReportError {
        ReportError {
            field: Some(field.into()),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.field {
            Some(field) => write!(f, "`{field}` {}", self.reason),
            None => f.write_str(&self.reason),
        }
    }
}

impl std::error::Error for ReportError {}

/// The report `text` holds, a `weir-report/2` object as [`Report::to_json`]
/// writes it, read back into the report it was written from: the cursor
/// kept is read as the run's last cursor too, all a report holds of it.
/// An object naming another format, lacking a field, or holding one out
/// of its shape, is refused naming the field
/// (every-record-names-its-format-and-major); a field the format does not
/// name is ignored.
pub fn read_report(text: &str) -> Result<Report, ReportError> {
    let value: Value = serde_json::from_str(text)
        .map_err(|error| ReportError::whole(format!("the report is not JSON: {error}")))?;
    let Value::Object(object) = value else {
        return Err(ReportError::whole("the report is not a JSON object"));
    };
    match required(&object, "format", "format")? {
        Value::String(format) if format == REPORT_FORMAT => {}
        Value::String(format) => {
            return Err(ReportError::field(
                "format",
                format!("is `{format}`, not `{REPORT_FORMAT}`"),
            ))
        }
        _ => return Err(ReportError::field("format", "is not a string")),
    }
    let taken = list(&object, "taken")?
        .iter()
        .enumerate()
        .map(|(n, value)| {
            let path = format!("taken[{n}]");
            let text = value
                .as_str()
                .ok_or_else(|| ReportError::field(&path, "is not a key"))?;
            Key::parse(text)
                .map_err(|error| ReportError::field(&path, format!("is `{text}`: {error}")))
        })
        .collect::<Result<Vec<Key>, ReportError>>()?;
    let held = count(required(&object, "held", "held")?, "held")?;
    let refused = list(&object, "refused")?
        .iter()
        .enumerate()
        .map(|(n, value)| {
            let path = format!("refused[{n}]");
            let refusal = entry(value, &path)?;
            let line_path = format!("{path}.line");
            let line = count(required(refusal, "line", &line_path)?, &line_path)?;
            let line = usize::try_from(line)
                .ok()
                .filter(|line| *line > 0)
                .ok_or_else(|| ReportError::field(&line_path, "is not a line's number, from 1"))?;
            Ok(Refused {
                line,
                key: optional_string(refusal, "key", &format!("{path}.key"))?,
                reason: string(refusal, "reason", &format!("{path}.reason"))?,
            })
        })
        .collect::<Result<Vec<Refused>, ReportError>>()?;
    let listed = match object.get("listed") {
        None | Some(Value::Null) => None,
        Some(value) => Some(count(value, "listed")?),
    };
    let failed = list(&object, "failed")?
        .iter()
        .enumerate()
        .map(|(n, value)| {
            let path = format!("failed[{n}]");
            let failure = entry(value, &path)?;
            Ok(Failure {
                what: string(failure, "what", &format!("{path}.what"))?,
                why: string(failure, "why", &format!("{path}.why"))?,
            })
        })
        .collect::<Result<Vec<Failure>, ReportError>>()?;
    let not_taken = read_not_taken(required(&object, "not_taken", "not_taken")?, "not_taken")
        .map_err(|malformed| ReportError {
            field: malformed.field,
            reason: malformed.reason,
        })?;
    let cursor = optional_string(&object, "cursor", "cursor")?;
    let complete = match required(&object, "complete", "complete")? {
        Value::Bool(complete) => *complete,
        _ => return Err(ReportError::field("complete", "is not true or false")),
    };
    Ok(Report {
        taken,
        held,
        refused,
        listed,
        failed,
        not_taken,
        last_cursor: cursor.clone(),
        complete,
        cursor,
    })
}

fn required<'a>(
    object: &'a Map<String, Value>,
    name: &str,
    path: &str,
) -> Result<&'a Value, ReportError> {
    match object.get(name) {
        None | Some(Value::Null) => Err(ReportError::field(path, "is missing")),
        Some(value) => Ok(value),
    }
}

fn list<'a>(object: &'a Map<String, Value>, name: &str) -> Result<&'a [Value], ReportError> {
    match required(object, name, name)? {
        Value::Array(items) => Ok(items),
        _ => Err(ReportError::field(name, "is not a list")),
    }
}

fn entry<'a>(value: &'a Value, path: &str) -> Result<&'a Map<String, Value>, ReportError> {
    match value {
        Value::Object(object) => Ok(object),
        _ => Err(ReportError::field(path, "is not an object")),
    }
}

fn count(value: &Value, path: &str) -> Result<u64, ReportError> {
    value
        .as_u64()
        .ok_or_else(|| ReportError::field(path, "is not a count"))
}

fn string(object: &Map<String, Value>, name: &str, path: &str) -> Result<String, ReportError> {
    optional_string(object, name, path)?.ok_or_else(|| ReportError::field(path, "is missing"))
}

fn optional_string(
    object: &Map<String, Value>,
    name: &str,
    path: &str,
) -> Result<Option<String>, ReportError> {
    match object.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(ReportError::field(path, "is not a string")),
    }
}

/// Takes `lines`, a run's or an intake's, in seven steps: each line is
/// checked, and a malformed line or an offer that fails the contract is
/// refused, named and passed over
/// (an-adapter-line-is-one-offer-cursor-or-completion,
/// an-offer-is-taken-only-whole); a key the inbox holds, or that an
/// earlier line of `lines` was taken under, is counted held, and nothing
/// is banked or written for it (an-inbox-holds-one-capture-per-key); every
/// other offer's raw files are read from `raw_place` and banked whole,
/// with its excerpt's whole text when cut, before its capture is written,
/// pointing at what was banked
/// (raw-material-is-banked-whole-before-its-capture,
/// the-excerpt-cut-is-one-function). The report holds what the lines took,
/// held and refused, their completion and their last cursor, for the host
/// to [`Report::finish`] once the adapter has exited
/// (a-run-is-recorded-whole).
pub fn take<L: AsRef<str>>(
    lines: impl IntoIterator<Item = L>,
    raw_place: Option<&Path>,
    how: &Take,
    inbox: &mut impl Inbox,
    bank: &mut impl Bank,
) -> Report {
    let mut report = Report::default();
    // The inbox may answer `holds` from a tip read before the take; a key
    // taken here, or found held at the tip its write would land on, is held
    // from here on all the same.
    let mut taken_here: HashSet<Key> = HashSet::new();
    for (number, line) in (1..).zip(lines) {
        match read_line(line.as_ref()) {
            Err(malformed) => report.refused.push(Refused {
                line: number,
                key: malformed.key.clone(),
                reason: malformed.to_string(),
            }),
            Ok(Line::Cursor(cursor)) => {
                if matches!(how.came_in, CameIn::Run(_)) {
                    report.last_cursor = Some(cursor);
                }
            }
            Ok(Line::Done(done)) => {
                report.listed = Some(done.listed);
                report.failed = done.failed;
                report.not_taken = done.not_taken;
            }
            Ok(Line::Offer(offer)) => {
                if taken_here.contains(&offer.key) || inbox.holds(&offer.key) {
                    report.held += 1;
                    continue;
                }
                let key = offer.key.clone();
                match take_offer(offer, raw_place, how, inbox, bank) {
                    Ok(Wrote::Taken) => {
                        taken_here.insert(key.clone());
                        report.taken.push(key);
                    }
                    Ok(Wrote::Held) => {
                        taken_here.insert(key);
                        report.held += 1;
                    }
                    Err(reason) => report.refused.push(Refused {
                        line: number,
                        key: Some(key.to_string()),
                        reason,
                    }),
                }
            }
        }
    }
    report
}

/// Banks and writes one offer whose key the inbox does not hold, or says
/// why not. An own excerpt, cut to the limit, becomes the capture's one
/// signal, written with it in one write, and the capture is not unread;
/// every other capture is written unread
/// (a-capture-its-own-signal-and-a-rules-move-land-in-one-write,
/// the-excerpt-cut-is-one-function). A take given a policy reads it at the
/// taken-at time, for an own excerpt's signal or, where there is none, for
/// the capture as it lands; a capture a rule matches as it lands is its
/// own signal, and the rule's move is handed over in the same write
/// (take-reads-the-policy-in-the-captures-write). A rule whose launch runs
/// in no repository for the capture's stated facts makes no move, as the
/// capture lands or as it answers a wait, and its signal stands unmoved; a
/// capture it matches as it lands is its own signal all the same
/// (a-releases-work-runs-in-each-repository-that-takes-it). When the inbox
/// refuses the write, or finds the key held at the tip it would land on,
/// what was banked for it is discarded
/// (a-key-held-at-the-tip-is-counted-held-and-its-bank-let-go,
/// raw-material-is-banked-whole-before-its-capture).
///
/// A rule that waits, whose match holds at a later instant, is handed as
/// its wait on the capture's own signal in place of its move, and the
/// capture is its own signal as a capture a rule matches is. A capture
/// that answers a wait has no own signal and is not unread: the rule its
/// wait names is read alone, and moves the signal that waits, waits on it
/// again or drops it
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
fn take_offer(
    offer: Offer,
    raw_place: Option<&Path>,
    how: &Take,
    inbox: &mut impl Inbox,
    bank: &mut impl Bank,
) -> Result<Wrote, String> {
    let files = read_raw(&offer.raw, raw_place)?;
    let excerpt = offer.excerpt.map(|excerpt| {
        let cut = cut(&excerpt.text, how.limit);
        (excerpt, cut)
    });
    let whole_excerpt = excerpt
        .as_ref()
        .filter(|(_, cut)| cut.left_out.is_some())
        .map(|(excerpt, _)| excerpt.text.as_str());
    let pointer = if files.is_empty() && whole_excerpt.is_none() {
        None
    } else {
        match bank.bank(&offer.key, &files, whole_excerpt) {
            Ok(path) => Some(format!("{}:{path}", how.machine)),
            Err(refusal) => {
                // Whatever it banked before refusing is not kept
                // (raw-material-is-banked-whole-before-its-capture).
                bank.discard(&offer.key);
                return Err(format!("the bank refused the raw material: {refusal}"));
            }
        }
    };
    // `matched`: the reading gave a rule as the capture landed, whether or
    // not the rule's move is made.
    let (rule_move, rule_wait, matched) = match &how.keeper {
        None => (None, None, false),
        Some(keeper) => {
            let stated = Stated {
                facts: &offer.facts,
                source: &offer.source,
                title: offer.title.as_deref(),
                event_at: &offer.event_at,
                soaks: &offer.soaks,
            };
            let now = how.taken_at_instant;
            match &offer.wait {
                Some(wait) => {
                    let (rule_move, rule_wait) =
                        answer_wait(wait, &offer.key, &stated, keeper, now);
                    (rule_move, rule_wait, false)
                }
                None => {
                    let answer = if excerpt.is_some() {
                        keeper
                            .policy
                            .for_signal(&stated, &Facts::new(), &keeper.people, now)
                    } else {
                        keeper.policy.for_capture(&stated, &keeper.people, now)
                    };
                    let own = SignalId::new(offer.key.clone(), 1);
                    match answer {
                        None => (None, None, false),
                        Some(Answer::Moves(rule)) => (
                            rule_move(rule, own, &offer.facts, now, &keeper.zone),
                            None,
                            true,
                        ),
                        Some(Answer::Waits { rule, until }) => {
                            (None, Some(rule_wait(rule, own, until)), true)
                        }
                    }
                }
            }
        }
    };
    // A capture that answers a wait has no signal of its own: the signal
    // that waits is its signal, and its rule has read it.
    let answers_a_wait = offer.wait.is_some();
    let rules_own_signal = (excerpt.is_none() && matched).then(|| {
        let text = offer.title.clone().unwrap_or_else(|| offer.key.to_string());
        OwnSignal {
            signal: format!("{}#1", offer.key),
            kind: None,
            asserted_by: offer.source.clone(),
            assertion: text.clone(),
            subjects: Vec::new(),
            argues_with: Vec::new(),
            position: "title".to_string(),
            excerpt: text,
            cut: None,
        }
    });
    let own_signal = excerpt.map(|(excerpt, cut)| OwnSignal {
        signal: format!("{}#1", offer.key),
        kind: Some(excerpt.kind),
        asserted_by: excerpt.asserted_by,
        assertion: excerpt.assertion,
        subjects: excerpt.subjects,
        argues_with: excerpt.argues_with,
        position: excerpt.position,
        excerpt: cut.text,
        cut: cut.left_out,
    });
    let own_signal = own_signal.or(rules_own_signal);
    let capture = Capture {
        key: offer.key,
        source: offer.source,
        event_at: offer.event_at,
        title: offer.title,
        url: offer.url,
        pointer,
        came_in: how.came_in.clone(),
        machine: how.machine.clone(),
        taken_at: how.taken_at.clone(),
        unread: own_signal.is_none() && !answers_a_wait,
        wait: offer.wait,
        soaks: offer.soaks,
        facts: offer.facts,
    };
    let taken = Taken {
        capture,
        own_signal,
        rule_move,
        rule_wait,
    };
    let wrote = inbox.write(&taken);
    if taken.capture.pointer.is_some() && wrote != Ok(Wrote::Taken) {
        bank.discard(&taken.capture.key);
    }
    wrote.map_err(|refusal| format!("the inbox refused the capture: {refusal}"))
}

/// What the rule a capture's wait names answers, read alone at `now`
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir):
/// where it holds now, its move of the signal that waits, or none where
/// its launch runs in no repository
/// (a-releases-work-runs-in-each-repository-that-takes-it); where it holds
/// later, its new wait on that signal; where it holds at no time, its drop
/// of that signal, saying why; and where the policy holds no rule of that
/// name, no move and no wait, so the signal that waits stays as it stands.
fn answer_wait(
    wait: &Wait,
    key: &Key,
    stated: &Stated,
    keeper: &Keeper,
    now: jiff::Timestamp,
) -> (Option<RuleMove>, Option<RuleWait>) {
    let Some((rule, holds)) = keeper
        .policy
        .for_wait(&wait.rule, stated, &keeper.people, now)
    else {
        return (None, None);
    };
    let signal = wait.signal.clone();
    match holds {
        Holds::Now => (
            rule_move(rule, signal, stated.facts, now, &keeper.zone),
            None,
        ),
        Holds::At(until) => (None, Some(rule_wait(rule, signal, until))),
        Holds::Never => (
            Some(RuleMove {
                rule: rule.name.clone(),
                signal,
                outcome: RuleOutcome::Drop {
                    reason: format!("the wait ended: `{}` no longer holds on `{key}`", rule.name),
                },
            }),
            None,
        ),
    }
}

/// The move of `signal` by `rule`, its item named for the taken-at time
/// read in the machine's zone (take-reads-the-policy-in-the-captures-write),
/// or none where the rule's launch runs in no repository for the capture's
/// stated facts, so the signal stands unmoved
/// (a-releases-work-runs-in-each-repository-that-takes-it).
fn rule_move(
    rule: &Rule,
    signal: SignalId,
    stated: &Facts,
    taken_at: jiff::Timestamp,
    zone: &TimeZone,
) -> Option<RuleMove> {
    let outcome = match &rule.outcome {
        Outcome::Drop(reason) => RuleOutcome::Drop {
            reason: reason.clone(),
        },
        Outcome::Launch { .. } if rule.outcome.repositories(stated).is_empty() => return None,
        Outcome::Launch { .. } | Outcome::Person(_) => RuleOutcome::Join {
            priority: rule
                .priority
                .expect("a policy's launch or person's turn has its priority (122)"),
            item: rule.item_name(taken_at, zone),
        },
    };
    Some(RuleMove {
        rule: rule.name.clone(),
        signal,
        outcome,
    })
}

/// The wait of `signal` on `rule` until `until`, written in RFC 3339 in
/// UTC (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
fn rule_wait(rule: &Rule, signal: SignalId, until: jiff::Timestamp) -> RuleWait {
    RuleWait {
        rule: rule.name.clone(),
        signal,
        until: until.to_string(),
    }
}

/// The raw files `raw` names, read whole from `raw_place`; a file that is
/// missing, cannot be read or resolves outside the raw place refuses the
/// offer, as does any raw material named with no raw place
/// (raw-material-is-banked-whole-before-its-capture).
fn read_raw(raw: &[String], raw_place: Option<&Path>) -> Result<Vec<RawFile>, String> {
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let named = raw
        .iter()
        .map(|path| format!("`{path}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let Some(raw_place) = raw_place else {
        return Err(format!(
            "the offer names raw material, {named}, and no raw place was given"
        ));
    };
    let place = raw_place.canonicalize().map_err(|error| {
        format!(
            "the offer names raw material, {named}, and the raw place {} cannot be read: {error}",
            raw_place.display()
        )
    })?;
    raw.iter()
        .map(|path| {
            let resolved = place
                .join(path)
                .canonicalize()
                .map_err(|error| format!("raw `{path}` cannot be read: {error}"))?;
            if !resolved.starts_with(&place) {
                return Err(format!("raw `{path}` resolves outside the raw place"));
            }
            let bytes = fs::read(&resolved)
                .map_err(|error| format!("raw `{path}` cannot be read: {error}"))?;
            Ok(RawFile {
                path: path.clone(),
                bytes,
            })
        })
        .collect()
}
