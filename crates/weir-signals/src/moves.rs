//! Moves, curation's standing judgment on a signal, as `weir-move/1`
//! records them in `moves.rec` (a-signal-has-at-most-one-standing-move):
//! one of six words, each with its consequence, the note given with it, who
//! made it and when, and the batch it stood in. A signal's standing move is
//! its last; a replacement names, as `replaces`, the number of the move it
//! replaces among its signal's moves, from 1.

use std::fmt;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_capture::rec::{RecError, Record};

use crate::format::Format;
use crate::layout::check_name;
use crate::signal::{count, SignalId};

/// The six words a move is one of (a-signal-has-at-most-one-standing-move).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Word {
    Drop,
    Answered,
    Challenge,
    Join,
    Attach,
    Route,
}

impl Word {
    pub const ALL: [Word; 6] = [
        Word::Drop,
        Word::Answered,
        Word::Challenge,
        Word::Join,
        Word::Attach,
        Word::Route,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Word::Drop => "drop",
            Word::Answered => "answered",
            Word::Challenge => "challenge",
            Word::Join => "join",
            Word::Attach => "attach",
            Word::Route => "route",
        }
    }

    pub fn parse(text: &str) -> Option<Word> {
        Word::ALL.into_iter().find(|word| word.as_str() == text)
    }

    /// The consequence the word carries in `target`.
    pub fn consequence(self) -> &'static str {
        match self {
            Word::Drop => "its reason",
            Word::Answered => "the claim or record that settled the signal",
            Word::Challenge => "the claim it weighs against",
            Word::Join => "the item it makes or grows",
            Word::Attach => "the sent item or the thing in progress it adds to",
            Word::Route => "the chore or the ask it offers",
        }
    }

    /// Whether its consequence is an item, or for an attach a thing in
    /// progress, by name.
    pub fn names_an_item(self) -> bool {
        matches!(self, Word::Join | Word::Attach)
    }
}

impl fmt::Display for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One move, as its record holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub signal: SignalId,
    pub word: Word,
    /// The consequence: a reason, a claim or record, an item, a chore or an
    /// ask (a-signal-has-at-most-one-standing-move).
    pub target: String,
    /// The reason or note given with the move, as given; a drop's reason
    /// where it was given none of its own.
    pub note: Option<String>,
    pub by: String,
    /// RFC 3339 with its offset, as the caller handed it.
    pub at: String,
    /// The batch it stood in, where there was one.
    pub batch: Option<String>,
    /// On a replacement, the number of the move it replaces among its
    /// signal's moves, counting from 1
    /// (a-signal-has-at-most-one-standing-move).
    pub replaces: Option<u64>,
}

impl Move {
    /// The record, `format` first, then the fields in the order `weir-move/1`
    /// lists them.
    pub fn to_record(&self) -> Record {
        let mut record = Record::new();
        record.push("format", Format::Move.as_str());
        record.push("signal", self.signal.to_string());
        record.push("move", self.word.as_str());
        record.push("target", self.target.as_str());
        record.push_optional("note", self.note.as_deref());
        record.push("by", self.by.as_str());
        record.push("at", self.at.as_str());
        record.push_optional("batch", self.batch.as_deref());
        if let Some(replaces) = self.replaces {
            record.push("replaces", replaces.to_string());
        }
        record
    }

    /// The move of a `weir-move/1` record, refused naming the field that is
    /// missing, given twice or not of its shape: a word not of the six or a
    /// consequence missing among them, whatever its note
    /// (a-signal-has-at-most-one-standing-move). A record with no `note` is a
    /// move with none.
    pub fn from_record(record: &Record) -> Result<Move, RecError> {
        Format::of_record(record, &[Format::Move])?;
        let signal = record.required("signal")?;
        let signal = SignalId::parse(signal).map_err(|reason| RecError::field("signal", reason))?;
        let word = shape(
            record.required("move")?,
            record.single("target")?.unwrap_or_default(),
            record.single("by")?.unwrap_or_default(),
            record.single("at")?.unwrap_or_default(),
        )
        .map_err(|(field, reason)| RecError::field(field, reason))?;
        let batch = record.single("batch")?;
        if let Some(batch) = batch {
            check_name(batch)
                .map_err(|reason| RecError::field("batch", format!("`{batch}` {reason}")))?;
        }
        let replaces = match record.single("replaces")? {
            None => None,
            Some(text) => Some(count(text).ok_or_else(|| {
                RecError::field(
                    "replaces",
                    format!("is `{text}`, not a move's number, a count from 1"),
                )
            })?),
        };
        Ok(Move {
            signal,
            word,
            target: record.required("target")?.to_string(),
            note: given(record.single("note")?).map(str::to_string),
            by: record.required("by")?.to_string(),
            at: record.required("at")?.to_string(),
            batch: batch.map(str::to_string),
            replaces,
        })
    }

    /// Itself, numbered among its signal's moves, as a refusal names it.
    pub(crate) fn describe(&self, number: u64) -> String {
        format!(
            "move {number} of `{}`, a {} by {} at {}",
            self.signal, self.word, self.by, self.at
        )
    }
}

/// A move as a caller hands it, before it is checked: its word as text, so
/// that a word not of the six can be named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewMove {
    pub signal: SignalId,
    pub word: String,
    pub target: String,
    /// The reason or note given with it, or none.
    pub note: Option<String>,
    pub by: String,
    pub at: String,
    /// The number of the standing move it replaces, on a replacement
    /// (a-signal-has-at-most-one-standing-move).
    pub replaces: Option<u64>,
}

impl NewMove {
    /// The move this is, in `batch` where it is proposed in one, or the
    /// field out of its shape and why. Its note is the one given, and a
    /// drop given none carries its reason as its note.
    pub(crate) fn to_move(&self, batch: Option<&str>) -> Result<Move, (String, String)> {
        let word = shape(&self.word, &self.target, &self.by, &self.at)
            .map_err(|(field, reason)| (field.to_string(), reason))?;
        let note = match given(self.note.as_deref()) {
            None if word == Word::Drop => Some(self.target.as_str()),
            note => note,
        };
        Ok(Move {
            signal: self.signal.clone(),
            word,
            target: self.target.clone(),
            note: note.map(str::to_string),
            by: self.by.clone(),
            at: self.at.clone(),
            batch: batch.map(str::to_string),
            replaces: self.replaces,
        })
    }
}

/// A batch, as its file holds it: its proposal, its moves, each naming
/// the batch, and at most one decision, last
/// (a-batch-is-written-whole-and-an-unmoved-signal-is-never-deleted). While
/// it is proposed its moves do not stand; when it stands, the same move
/// records are appended to `moves.rec`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub proposal: Proposal,
    pub moves: Vec<Move>,
    pub decision: Option<Decision>,
}

impl Batch {
    /// Whether it stands: none while it is proposed.
    pub fn stands(&self) -> Option<bool> {
        self.decision.as_ref().map(|decision| decision.stands)
    }
}

/// A batch's first record: who proposed it and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub batch: String,
    pub proposed_by: String,
    pub proposed_at: String,
}

/// A batch's last record, added when it is decided: whether it stands, who
/// decided and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub batch: String,
    pub stands: bool,
    pub decided_by: String,
    pub decided_at: String,
}

impl Proposal {
    pub fn to_record(&self) -> Record {
        let mut record = Record::new();
        record.push("format", Format::Batch.as_str());
        record.push("batch", self.batch.as_str());
        record.push("proposed_by", self.proposed_by.as_str());
        record.push("proposed_at", self.proposed_at.as_str());
        record
    }

    pub fn from_record(record: &Record) -> Result<Proposal, RecError> {
        Format::of_record(record, &[Format::Batch])?;
        let proposed_at = record.required("proposed_at")?;
        check_time(proposed_at).map_err(|reason| RecError::field("proposed_at", reason))?;
        Ok(Proposal {
            batch: batch_name(record)?,
            proposed_by: required_text(record, "proposed_by")?,
            proposed_at: proposed_at.to_string(),
        })
    }
}

impl Decision {
    pub fn to_record(&self) -> Record {
        let mut record = Record::new();
        record.push("format", Format::Batch.as_str());
        record.push("batch", self.batch.as_str());
        record.push("stands", if self.stands { "yes" } else { "no" });
        record.push("decided_by", self.decided_by.as_str());
        record.push("decided_at", self.decided_at.as_str());
        record
    }

    pub fn from_record(record: &Record) -> Result<Decision, RecError> {
        Format::of_record(record, &[Format::Batch])?;
        let stands = match record.required("stands")? {
            "yes" => true,
            "no" => false,
            other => {
                return Err(RecError::field(
                    "stands",
                    format!("is `{other}`, not yes or no"),
                ))
            }
        };
        let decided_at = record.required("decided_at")?;
        check_time(decided_at).map_err(|reason| RecError::field("decided_at", reason))?;
        Ok(Decision {
            batch: batch_name(record)?,
            stands,
            decided_by: required_text(record, "decided_by")?,
            decided_at: decided_at.to_string(),
        })
    }

    /// Itself, as a refusal names it.
    pub(crate) fn describe(&self) -> String {
        format!(
            "stands: {}, decided by {} at {}",
            if self.stands { "yes" } else { "no" },
            self.decided_by,
            self.decided_at
        )
    }
}

fn batch_name(record: &Record) -> Result<String, RecError> {
    let batch = record.required("batch")?;
    check_name(batch).map_err(|reason| RecError::field("batch", format!("`{batch}` {reason}")))?;
    Ok(batch.to_string())
}

pub(crate) fn required_text(record: &Record, name: &str) -> Result<String, RecError> {
    let value = record.required(name)?;
    if value.is_empty() {
        return Err(RecError::field(name, "is empty"));
    }
    Ok(value.to_string())
}

/// The word of a move, refused naming the field when it is not one of the
/// six, its consequence is missing or not an item's name where it is one,
/// or it names no maker or no time (a-signal-has-at-most-one-standing-move).
fn shape(word: &str, target: &str, by: &str, at: &str) -> Result<Word, (&'static str, String)> {
    let parsed = Word::parse(word).ok_or_else(|| {
        (
            "move",
            format!(
                "is `{word}`, not one of {}",
                Word::ALL.map(Word::as_str).join(", ")
            ),
        )
    })?;
    if target.is_empty() {
        return Err((
            "target",
            format!(
                "is missing, and a {parsed} carries {}",
                parsed.consequence()
            ),
        ));
    }
    if parsed.names_an_item() {
        check_name(target).map_err(|reason| {
            (
                "target",
                format!("is `{target}`, which is no item's name: it {reason}"),
            )
        })?;
    }
    if by.is_empty() {
        return Err(("by", "is missing, and a move names who made it".to_string()));
    }
    check_time(at).map_err(|reason| ("at", reason))?;
    Ok(parsed)
}

/// A note, where one is given: an empty note is none.
fn given(note: Option<&str>) -> Option<&str> {
    note.filter(|note| !note.is_empty())
}

/// That `text` is a time in RFC 3339 with its offset, as every time an
/// inbox's records hold is
/// (two-hosts-given-the-same-lines-write-the-same-records).
pub(crate) fn check_time(text: &str) -> Result<(), String> {
    OffsetDateTime::parse(text, &Rfc3339)
        .map(|_| ())
        .map_err(|_| format!("is `{text}`, not an RFC 3339 time with its offset"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_reads_back() {
        for word in Word::ALL {
            assert_eq!(Word::parse(word.as_str()), Some(word));
        }
        assert_eq!(Word::parse("promote"), None);
        assert_eq!(Word::parse("Drop"), None);
    }

    #[test]
    fn a_time_with_no_offset_is_refused() {
        assert_eq!(check_time("2026-10-25T09:00:00Z"), Ok(()));
        assert_eq!(check_time("2026-10-25T11:00:00+02:00"), Ok(()));
        for text in ["2026-10-25T09:00:00", "2026-10-25", "", "yesterday"] {
            assert!(check_time(text).is_err(), "{text}");
        }
    }
}
