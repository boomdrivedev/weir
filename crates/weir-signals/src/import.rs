//! The import operation (an-import-is-written-by-the-import-operation-alone):
//! captures read before their inbox existed, carried into it with the pointer,
//! signals and moves each was read with. Each is held by key like any other
//! capture, so a body imported twice writes nothing the second time; nothing is
//! banked, no pointer of the host's own is written and no excerpt is looked
//! for; a move not of the six, or without its consequence, is not taken, and
//! its signal arrives unmoved, but for the one word read as a join into a
//! proposed item named for its target; every move keeps the note the body gave
//! with it. The import line itself is read in `weir-capture`; what it carries
//! is handed here as [`ImportedCapture`], by the one conversion from
//! [`ImportLine`].

use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use weir_capture::rec::{self, Record};
use weir_capture::{CameIn, Capture, Facts, ImportLine, Key, Soaks};

use crate::inbox::{Checked, Effect, Held, InboxAt, ItemAt};
use crate::layout::Place;
use crate::moves::{check_time, NewMove, Word};
use crate::signal::{signals_rec, ReadSignal, Signal, SignalId};
use crate::write::{joined_item, NotTaken, Refused, Write};

/// What one import line carries: the capture as an offer would, without
/// raw material or an own excerpt, the pointer it was held under, how it
/// came in, and its signals and moves as read. The key, source and event
/// time are the line's text, so the import refuses a capture that names
/// none, whatever built the value
/// (an-import-is-written-by-the-import-operation-alone).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedCapture {
    pub key: String,
    pub source: String,
    pub event_at: String,
    pub title: Option<String>,
    pub url: Option<String>,
    /// As the body gave it, or none.
    pub pointer: Option<String>,
    /// `import:<body>`.
    pub came_in: CameIn,
    /// In the body's order, numbered from 1.
    pub signals: Vec<ImportedSignal>,
    pub moves: Vec<ImportedMove>,
}

impl From<ImportLine> for ImportedCapture {
    /// What the line carries, each field handed over as read: the key,
    /// source and event time as their text, the pointer, how it came in,
    /// the signals with their numbers and the moves with their words,
    /// targets and notes, a target, maker or time the line left out handed
    /// over empty, for the import to refuse as it refuses any move lacking
    /// one (an-import-is-written-by-the-import-operation-alone).
    fn from(line: ImportLine) -> ImportedCapture {
        ImportedCapture {
            key: line.capture.key.as_str().to_string(),
            source: line.capture.source,
            event_at: line.capture.event_at,
            title: line.capture.title,
            url: line.capture.url,
            pointer: line.pointer,
            came_in: line.came_in,
            signals: line
                .signals
                .into_iter()
                .map(|signal| ImportedSignal {
                    n: signal.n,
                    signal: ReadSignal {
                        kind: signal.kind.as_str().to_string(),
                        asserted_by: signal.asserted_by,
                        assertion: signal.assertion,
                        subjects: signal.subjects,
                        argues_with: signal.argues_with,
                        excerpt: signal.excerpt,
                        position: signal.position,
                    },
                })
                .collect(),
            moves: line
                .moves
                .into_iter()
                .map(|imported| ImportedMove {
                    signal: imported.signal,
                    word: imported.word,
                    target: imported.target.unwrap_or_default(),
                    note: imported.note,
                    by: imported.by.unwrap_or_default(),
                    at: imported.at.unwrap_or_default(),
                })
                .collect(),
        }
    }
}

/// One signal of an imported capture, with its number in the body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedSignal {
    pub n: u64,
    pub signal: ReadSignal,
}

/// The one word not of the six an import takes: a move of it is read as a
/// join into the proposed item its target names
/// (an-import-is-written-by-the-import-operation-alone).
pub const NEW_TERRITORY: &str = "new-territory";

/// One move of an imported capture, naming its signal by number, its word
/// kept as it stands in the body
/// (an-import-is-written-by-the-import-operation-alone).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedMove {
    pub signal: u64,
    pub word: String,
    pub target: String,
    /// The reason or note the body gave with it, or none
    /// (an-import-is-written-by-the-import-operation-alone).
    pub note: Option<String>,
    pub by: String,
    pub at: String,
}

/// What an import formed: the write, none when it writes nothing, and its
/// report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    pub write: Option<Write>,
    pub report: ImportReport,
}

/// What an import reports: the captures written, in the order of
/// their lines, the count held, each refusal of a capture refused, and each
/// move not taken, each with why.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    pub written: Vec<Key>,
    pub held: u64,
    pub refused: Vec<CaptureRefused>,
    pub not_moved: Vec<MoveNotTaken>,
}

/// Why an imported capture was refused whole, its signals and moves with
/// it: the key it names, as the line gave it, the signal where the refusal
/// is one of its signal's, the field and why. A capture refused for its
/// signals is named once for each field of each signal not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureRefused {
    pub key: String,
    pub signal: Option<SignalId>,
    pub field: String,
    pub why: String,
}

/// An imported move not taken: its signal, which arrives unmoved, its word
/// as the body gave it, the field where there is one, and why
/// (an-import-is-written-by-the-import-operation-alone).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveNotTaken {
    pub signal: SignalId,
    pub word: String,
    pub field: Option<String>,
    pub why: String,
}

impl InboxAt {
    /// The import of `captures`, in order, by the machine `machine` at
    /// `imported_at`, as one write checked at this tip
    /// (a-write-lands-only-on-the-tip-it-was-checked-on), with its report.
    ///
    /// A capture that names no key or one the key rule refuses, no source,
    /// an event time not in RFC 3339 with its offset, or a way in other
    /// than an import, is refused whole and reported with the field
    /// (one-event-has-one-key-everywhere, an-offer-is-taken-only-whole). A key
    /// the inbox holds, or that an earlier capture of the import took, is
    /// counted held and passed over with its signals and moves
    /// (an-inbox-holds-one-capture-per-key). A capture whose signals do not
    /// number from 1 in order, or whose signal lacks a field or names a nature
    /// not of the five, is refused whole
    /// (a-signals-identity-is-its-key-and-its-number). Every other capture is
    /// written with its pointer as given, the machine and time handed in,
    /// unread when it has no signals, and its signals as its reading, no
    /// excerpt looked for (an-import-is-written-by-the-import-operation-alone).
    /// Each of its moves is checked as [`InboxAt::make_move`]
    /// checks one, against the inbox as the import has grown it; one not
    /// taken is reported with the word it came with, its signal left
    /// unmoved, and an imported join makes or grows a proposed item with no
    /// brief. A move of [`NEW_TERRITORY`] is read as a join whose item is
    /// its target, and written as one. Every move written keeps the note
    /// the body gave, and a drop given none carries its reason.
    pub fn import(
        &self,
        captures: &[ImportedCapture],
        machine: &str,
        imported_at: OffsetDateTime,
    ) -> Result<Imported, Refused> {
        // The machine and the time are written as take writes them
        // (raw-material-is-banked-whole-before-its-capture): a short hostname
        // a pointer can name, and the time in UTC.
        if machine.is_empty() || machine.chars().any(|c| c == ':' || c.is_whitespace()) {
            return Err(NotTaken::field(
                machine,
                "machine",
                "is not a short hostname a pointer can name",
            )
            .into());
        }
        let imported_at = imported_at
            .to_offset(UtcOffset::UTC)
            .format(&Rfc3339)
            .map_err(|error| NotTaken::field(machine, "taken_at", error.to_string()))?;
        let mut grown = self.clone();
        let mut report = ImportReport::default();
        let mut write = Write::new();
        let mut moves: Vec<Record> = Vec::new();
        for imported in captures {
            let key = match imported.check() {
                Ok(key) => key,
                Err(refused) => {
                    report.refused.push(refused);
                    continue;
                }
            };
            if grown.holds(&key) {
                report.held += 1;
                continue;
            }
            let signals = match imported.read_signals(&key) {
                Ok(signals) => signals,
                Err(refused) => {
                    report.refused.extend(refused);
                    continue;
                }
            };
            let capture = Capture {
                key: key.clone(),
                source: imported.source.clone(),
                event_at: imported.event_at.clone(),
                title: imported.title.clone(),
                url: imported.url.clone(),
                pointer: imported.pointer.clone(),
                came_in: imported.came_in.clone(),
                machine: machine.to_string(),
                taken_at: imported_at.clone(),
                unread: signals.is_empty(),
                // An import answers no wait and states no soak and no fact:
                // no rule reads an imported capture
                // (take-reads-the-policy-in-the-captures-write).
                wait: None,
                soaks: Soaks::new(),
                facts: Facts::new(),
            };
            write.put(Place::Capture(key.clone()).path(), capture.to_rec());
            if !signals.is_empty() {
                write.put(Place::Signals(key.clone()).path(), signals_rec(&signals));
            }
            grown.captures.insert(
                key.clone(),
                Held {
                    capture,
                    signals: (!signals.is_empty()).then_some(signals),
                },
            );
            report.written.push(key.clone());
            for imported_move in &imported.moves {
                let word = match imported_move.word.as_str() {
                    NEW_TERRITORY => Word::Join.as_str(),
                    word => word,
                };
                let new = NewMove {
                    signal: SignalId::new(key.clone(), imported_move.signal),
                    word: word.to_string(),
                    target: imported_move.target.clone(),
                    note: imported_move.note.clone(),
                    by: imported_move.by.clone(),
                    at: imported_move.at.clone(),
                    replaces: None,
                };
                let not_moved = |field: Option<String>, why: String| MoveNotTaken {
                    signal: new.signal.clone(),
                    word: imported_move.word.clone(),
                    field,
                    why,
                };
                let taken = match new.to_move(None) {
                    Ok(taken) => taken,
                    Err((field, why)) => {
                        report.not_moved.push(not_moved(Some(field), why));
                        continue;
                    }
                };
                match grown.check_move(&taken, Checked::Formed) {
                    Err(not) => {
                        report
                            .not_moved
                            .push(not_moved(not.field.map(str::to_string), not.why));
                        continue;
                    }
                    Ok(Effect::MakesItem) => {
                        let item = joined_item(&taken);
                        write.put(
                            Place::Item(item.item.clone()).path(),
                            rec::write(&[item.to_record()]),
                        );
                        grown.items.insert(
                            item.item.clone(),
                            ItemAt {
                                item,
                                brief: None,
                                sends: Vec::new(),
                            },
                        );
                    }
                    Ok(Effect::Stands) => {}
                }
                moves.push(taken.to_record());
                grown.push_move(taken);
            }
        }
        if !moves.is_empty() {
            let path = Place::Moves.path();
            write.put(&path, self.appended(&path, &moves));
        }
        if write.is_empty() {
            return Ok(Imported {
                write: None,
                report,
            });
        }
        self.check(&write)?;
        Ok(Imported {
            write: Some(write),
            report,
        })
    }
}

impl ImportedCapture {
    /// Its key, or why it is refused whole before its key is looked up:
    /// no key or one the rule refuses, no source, an event time not in RFC
    /// 3339 with its offset, or a way in other than an import
    /// (one-event-has-one-key-everywhere, an-offer-is-taken-only-whole).
    fn check(&self) -> Result<Key, CaptureRefused> {
        let refused = |field: &str, why: String| CaptureRefused {
            key: self.key.clone(),
            signal: None,
            field: field.to_string(),
            why,
        };
        let key = Key::parse(&self.key).map_err(|error| {
            if self.key.is_empty() {
                refused("key", "is missing: the line's capture names no key".into())
            } else {
                refused("key", format!("is `{}`: {error}", self.key))
            }
        })?;
        if self.source.is_empty() {
            return Err(refused(
                "source",
                "is missing: the line's capture names no source".into(),
            ));
        }
        check_time(&self.event_at).map_err(|why| refused("event_at", why))?;
        if !matches!(self.came_in, CameIn::Import(_)) {
            return Err(refused(
                "came_in",
                format!(
                    "is `{}`, and an imported capture came in by an import, `import:<body>`",
                    self.came_in
                ),
            ));
        }
        Ok(key)
    }

    /// Its signals as its reading, numbered from 1 in the body's order, or each
    /// signal and field that refuses the capture whole
    /// (a-signals-identity-is-its-key-and-its-number). No excerpt is looked for
    /// in raw material (an-import-is-written-by-the-import-operation-alone).
    fn read_signals(&self, key: &Key) -> Result<Vec<Signal>, Vec<CaptureRefused>> {
        let mut signals = Vec::with_capacity(self.signals.len());
        let mut refused = Vec::new();
        for (n, imported) in (1..).zip(&self.signals) {
            let id = SignalId::new(key.clone(), imported.n);
            let refusal = |field: &str, why: String| CaptureRefused {
                key: self.key.clone(),
                signal: Some(id.clone()),
                field: field.to_string(),
                why,
            };
            if imported.n != n {
                refused.push(refusal(
                    "n",
                    format!(
                        "is {}, where {n} stands: an import's signals number from 1 in the body's order",
                        imported.n
                    ),
                ));
                continue;
            }
            match imported.signal.to_signal(id.clone()) {
                Ok(signal) => signals.push(signal),
                Err(failures) => refused.extend(
                    failures
                        .into_iter()
                        .map(|(field, why)| refusal(&field, why)),
                ),
            }
        }
        if refused.is_empty() {
            Ok(signals)
        } else {
            Err(refused)
        }
    }
}

#[cfg(test)]
mod tests {
    use weir_capture::read_import_line;

    use super::*;

    /// The import line of a release capture with one signal and one move,
    /// with a note added to its move, come in from folders named for no tool,
    /// since this crate names none
    /// (weirs-code-names-no-tool-of-the-family-and-no-source).
    const RELEASE: &str = r#"{"import": {"capture": {"key": "release/mise/2026.10.10", "source": "release", "event_at": "2026-10-10T14:02:11Z", "title": "mise 2026.10.10"}, "pointer": "mac-studio:~/.local/state/x/", "came_in": "import:old-folders", "signals": [{"n": 1, "kind": "ask", "asserted_by": "jdx/mise", "assertion": "mise 2026.10.10 is released.", "subjects": ["release"], "argues_with": [], "excerpt": "notes", "position": "release notes"}], "moves": [{"signal": 1, "move": "route", "target": "unit/bump-mise", "note": "the pin is behind", "by": "planner", "at": "2026-10-11T00:00:00Z"}]}}"#;

    #[test]
    fn a_release_capture_with_one_signal_and_one_move() {
        let line = read_import_line(RELEASE).unwrap();
        assert_eq!(
            ImportedCapture::from(line),
            ImportedCapture {
                key: "release/mise/2026.10.10".into(),
                source: "release".into(),
                event_at: "2026-10-10T14:02:11Z".into(),
                title: Some("mise 2026.10.10".into()),
                url: None,
                pointer: Some("mac-studio:~/.local/state/x/".into()),
                came_in: CameIn::Import("old-folders".into()),
                signals: vec![ImportedSignal {
                    n: 1,
                    signal: ReadSignal {
                        kind: "ask".into(),
                        asserted_by: "jdx/mise".into(),
                        assertion: "mise 2026.10.10 is released.".into(),
                        subjects: vec!["release".into()],
                        argues_with: vec![],
                        excerpt: "notes".into(),
                        position: "release notes".into(),
                    },
                }],
                moves: vec![ImportedMove {
                    signal: 1,
                    word: "route".into(),
                    target: "unit/bump-mise".into(),
                    note: Some("the pin is behind".into()),
                    by: "planner".into(),
                    at: "2026-10-11T00:00:00Z".into(),
                }],
            }
        );
    }

    #[test]
    fn a_move_the_line_gives_no_target_maker_or_time() {
        let line = read_import_line(&RELEASE.replace(
            r#"{"signal": 1, "move": "route", "target": "unit/bump-mise", "note": "the pin is behind", "by": "planner", "at": "2026-10-11T00:00:00Z"}"#,
            r#"{"signal": 1, "move": "promote"}"#,
        ))
        .unwrap();
        assert_eq!(
            ImportedCapture::from(line).moves,
            [ImportedMove {
                signal: 1,
                word: "promote".into(),
                target: String::new(),
                note: None,
                by: String::new(),
                at: String::new(),
            }]
        );
    }
}
