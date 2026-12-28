//! A write, and the operations that form one: each a method of [`InboxAt`]
//! taking what its caller hands, forming the full new text of every file
//! it adds or replaces from the inbox read at one tip, and checking the
//! write there. The write protocol forms it again on a new tip by calling
//! the same operation on the inbox read there, so every check is made again
//! (a-write-lands-only-on-the-tip-it-was-checked-on).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_capture::rec::{self, Record};
use weir_capture::{CameIn, Key, RawFile, RuleMove, RuleOutcome, Taken};

use crate::format::Format;
use crate::inbox::{Checked, Effect, InboxAt, InboxError, NotMoved};
use crate::item::{Item, MadeBy, Outcome, SendRecord};
use crate::layout::{check_name, Place};
use crate::moves::{check_time, Decision, Move, NewMove, Proposal, Word};
use crate::signal::{signals_rec, ReadSignal, Signal, SignalId};
use crate::stands::stands;

/// The full new text of each file a write adds or replaces, by path from
/// the tip's root: an append is the tip's text with records added after
/// it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Write {
    pub files: BTreeMap<String, String>,
}

impl Write {
    pub fn new() -> Write {
        Write::default()
    }

    /// Gives the file at `path` the text `text`.
    pub fn put(&mut self, path: impl Into<String>, text: impl Into<String>) {
        self.files.insert(path.into(), text.into());
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

/// One thing a write did not take: what it names (a path, a key, a signal,
/// a move, a batch or an item), the field where there is one, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotTaken {
    pub what: String,
    pub field: Option<String>,
    pub why: String,
}

impl NotTaken {
    pub(crate) fn new(what: impl fmt::Display, why: impl Into<String>) -> NotTaken {
        NotTaken {
            what: what.to_string(),
            field: None,
            why: why.into(),
        }
    }

    pub(crate) fn field(
        what: impl fmt::Display,
        field: impl Into<String>,
        why: impl Into<String>,
    ) -> NotTaken {
        NotTaken {
            what: what.to_string(),
            field: Some(field.into()),
            why: why.into(),
        }
    }
}

impl From<InboxError> for NotTaken {
    fn from(error: InboxError) -> NotTaken {
        let why = match error.record {
            Some(record) => format!("record {record}: {}", error.reason),
            None => error.reason,
        };
        NotTaken {
            what: error.path,
            field: error.field,
            why,
        }
    }
}

impl fmt::Display for NotTaken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}`: ", self.what)?;
        if let Some(field) = &self.field {
            write!(f, "`{field}` ")?;
        }
        f.write_str(&self.why)
    }
}

/// A write refused whole, naming each thing not taken and why; nothing of
/// it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub Vec<NotTaken>);

impl Refused {
    pub(crate) fn one(not_taken: NotTaken) -> Refused {
        Refused(vec![not_taken])
    }
}

impl From<InboxError> for Refused {
    fn from(error: InboxError) -> Refused {
        Refused::one(error.into())
    }
}

impl From<NotTaken> for Refused {
    fn from(not_taken: NotTaken) -> Refused {
        Refused::one(not_taken)
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let each: Vec<String> = self.0.iter().map(NotTaken::to_string).collect();
        f.write_str(&each.join("; "))
    }
}

impl std::error::Error for Refused {}

impl NotMoved {
    /// The refusal of the move of `signal` this names.
    pub(crate) fn of(self, signal: &SignalId) -> NotTaken {
        NotTaken {
            what: signal.to_string(),
            field: self.field.map(str::to_string),
            why: self.why,
        }
    }
}

/// The item a join naming a name no item has had makes: proposed, named by
/// the move's maker at the move's time
/// (an-items-signals-and-weight-are-read-from-standing-moves).
pub(crate) fn joined_item(join: &Move) -> Item {
    Item {
        item: join.target.clone(),
        made_by: MadeBy::Join,
        named_by: join.by.clone(),
        named_at: join.at.clone(),
        rule: None,
        priority: None,
        closed_at: None,
    }
}

impl InboxAt {
    /// The new text of the file at `path` with `records` appended after the
    /// tip's: a blank line, then the records
    /// (a-capture-a-signal-and-a-move-never-change).
    pub(crate) fn appended(&self, path: &str, records: &[Record]) -> String {
        let added = rec::write(records);
        match self.files.get(path) {
            None => added,
            Some(text) if text.is_empty() => added,
            Some(text) => {
                let mut whole = text.clone();
                if !whole.ends_with('\n') {
                    whole.push('\n');
                }
                whole.push('\n');
                whole.push_str(&added);
                whole
            }
        }
    }

    /// The inbox `write` would leave, laid over this tip's files and read
    /// whole by every rule of [`InboxAt::read`], or the write refused
    /// naming the path. A write only adds: it refuses to replace a
    /// `capture.rec`, `signals.rec` or `item.rec` the tip holds, but for a
    /// rule's `item.rec` with `closed_at` added and nothing else changed,
    /// the close of its window
    /// (closing-a-rules-item-writes-its-item-record-again-with-its-close), or
    /// to give `moves.rec`, a batch's file or `sends.rec` a text that does
    /// not begin with the tip's and keep each record of it, so it appends
    /// after a record's end; `brief.md` alone is rewritten
    /// (a-capture-a-signal-and-a-move-never-change). An attach the write
    /// adds to `moves.rec` names a sent item or what the caller says is in
    /// progress ([`InboxAt::with_in_progress`]), a word the inbox it leaves
    /// keeps. Every operation ends
    /// here, and a caller may hand in a write formed elsewhere
    /// (records-are-recutils-at-rest-and-json-in-flight,
    /// a-write-lands-only-on-the-tip-it-was-checked-on).
    pub fn check(&self, write: &Write) -> Result<InboxAt, Refused> {
        for (path, text) in &write.files {
            let Some(place) = Place::of(path) else {
                return Err(NotTaken::new(
                    path,
                    "lies outside `inbox/`, and a write changes the inbox alone",
                )
                .into());
            };
            // A path the layout does not place is refused by the read.
            let (Ok(place), Some(tip)) = (place, self.files.get(path)) else {
                continue;
            };
            match place {
                Place::Item(_) if closes(tip, text) => {}
                Place::Capture(_) | Place::Signals(_) | Place::Item(_) => {
                    return Err(NotTaken::new(
                        path,
                        "is replaced, and a record the tip holds there never changes once written",
                    )
                    .into())
                }
                Place::Moves | Place::Batch(_) | Place::Sends(_) if !appends(tip, text) => {
                    return Err(NotTaken::new(
                        path,
                        "does not begin with the tip's text at a record's end: the records in it \
                         never change, and a write appends after them",
                    )
                    .into())
                }
                _ => {}
            }
        }
        let mut files = self.files().clone();
        files.extend(write.files.clone());
        let landed = InboxAt::read(&files)?.with_in_progress(self.in_progress.iter().cloned());
        let not_taken: Vec<NotTaken> = landed
            .moves
            .iter()
            .skip(self.moves.len())
            .filter(|added| added.word == Word::Attach)
            .filter_map(|added| {
                let not = landed.check_attach(&added.target).err()?;
                Some(not.of(&added.signal))
            })
            .collect();
        if !not_taken.is_empty() {
            return Err(Refused(not_taken));
        }
        Ok(landed)
    }

    /// The write of a capture the capture crate's `take` hands over:
    /// `capture.rec` and, with its own signal, a `signals.rec` holding
    /// `<key>#1`, and with a rule's move, the move appended to `moves.rec`
    /// and the item it makes, in one write
    /// (a-capture-its-own-signal-and-a-rules-move-land-in-one-write,
    /// take-reads-the-policy-in-the-captures-write); refused when the key is
    /// held, writing nothing (an-inbox-holds-one-capture-per-key).
    ///
    /// Each tool's own store keeps a rule's wait, so the inbox's layout
    /// keeps none: a capture handed with a rule's wait is refused naming
    /// `wait`, and a capture that answers a wait naming `wait_signal`, and
    /// nothing is written for either
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir). A
    /// rule's move here moves its capture's own signal, `<key>#1`, alone,
    /// and a move of any other is refused naming `signal`. A rule's own
    /// signal, of no nature, is taken with its rule's move or with none, as
    /// a rule whose launch runs in no repository leaves it unmoved
    /// (a-releases-work-runs-in-each-repository-that-takes-it).
    pub fn take(&self, taken: &Taken) -> Result<Write, Refused> {
        let capture = &taken.capture;
        let key = &capture.key;
        if self.holds(key) {
            return Err(NotTaken::new(
                key,
                "is held: the inbox holds a capture under it, and nothing is written",
            )
            .into());
        }
        if let CameIn::Import(_) = capture.came_in {
            return Err(NotTaken::field(
                key,
                "came_in",
                format!(
                    "is `{}`: an import's captures are written by the import operation alone",
                    capture.came_in
                ),
            )
            .into());
        }
        if let Some(wait) = &taken.rule_wait {
            return Err(NotTaken::field(
                key,
                "wait",
                format!(
                    "is `{}`'s wait on `{}` until {}: the inbox's layout keeps no rule's wait, \
                     which each tool keeps in its own store, and nothing is written",
                    wait.rule, wait.signal, wait.until
                ),
            )
            .into());
        }
        if let Some(wait) = &capture.wait {
            return Err(NotTaken::field(
                key,
                "wait_signal",
                format!(
                    "is `{}`: the capture answers `{}`'s wait, which the inbox's layout never \
                     kept, and nothing is written",
                    wait.signal, wait.rule
                ),
            )
            .into());
        }
        let first = SignalId::new(key.clone(), 1);
        if let Some(rule_move) = &taken.rule_move {
            if rule_move.signal != first {
                return Err(NotTaken::field(
                    key,
                    "signal",
                    format!(
                        "is `{}`, and a rule's move in a capture's write moves its own signal, \
                         `{first}`",
                        rule_move.signal
                    ),
                )
                .into());
            }
        }
        if taken.own_signal.is_none() && taken.rule_move.is_some() {
            return Err(NotTaken::field(
                key,
                "signal",
                "is missing, and a rule's move moves its capture's own signal (128)",
            )
            .into());
        }
        let mut write = Write::new();
        write.put(Place::Capture(key.clone()).path(), capture.to_rec());
        match &taken.own_signal {
            Some(own) => {
                if capture.unread {
                    return Err(NotTaken::field(
                        key,
                        "unread",
                        "is yes, and a capture with its own signal is never unread",
                    )
                    .into());
                }
                let signal = Signal::own(own).map_err(|why| NotTaken::field(key, "signal", why))?;
                if signal.signal != first {
                    return Err(NotTaken::field(
                        key,
                        "signal",
                        format!(
                            "is `{}`, and a capture's own signal is `{first}`",
                            signal.signal
                        ),
                    )
                    .into());
                }
                write.put(Place::Signals(key.clone()).path(), signals_rec(&[signal]));
            }
            None => {
                if !capture.unread {
                    return Err(NotTaken::field(
                        key,
                        "unread",
                        "is no, and a capture with no own signal is unread when written",
                    )
                    .into());
                }
            }
        }
        let landed = self.check(&write)?;
        if let Some(rule_move) = &taken.rule_move {
            landed.rules_move(&mut write, key, &capture.taken_at, rule_move)?;
            self.check(&write)?;
        }
        Ok(write)
    }

    /// Adds to `write` a rule's move of `<key>#1`, formed on this inbox,
    /// the one the capture's write leaves: by `rule:<rule>`, at the
    /// capture's taken-at time, in no batch and replacing nothing
    /// (take-reads-the-policy-in-the-captures-write); a drop's reason its
    /// target and its note; a join into the rule's current item here, or,
    /// where it has none, into the item it makes under the name handed,
    /// which no item of the inbox may have had
    /// (an-items-signals-and-weight-are-read-from-standing-moves). The move
    /// is checked as [`InboxAt::make_move`] checks one, and a replay on a new
    /// tip forms it again there
    /// (a-write-lands-only-on-the-tip-it-was-checked-on,
    /// weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
    fn rules_move(
        &self,
        write: &mut Write,
        key: &Key,
        taken_at: &str,
        rule_move: &RuleMove,
    ) -> Result<(), Refused> {
        let rule = &rule_move.rule;
        let (word, target, priority) = match &rule_move.outcome {
            RuleOutcome::Drop { reason } => (Word::Drop, reason.clone(), None),
            RuleOutcome::Join { priority, item } => {
                let target = match self.rule_item(rule) {
                    Some(current) => current.item.item.clone(),
                    None if self.items.contains_key(item) => {
                        return Err(NotTaken::new(
                            item,
                            format!(
                                "is a name an item of the inbox has had, and `{rule}` has no \
                                 current item for its join to go into (35, 128)"
                            ),
                        )
                        .into())
                    }
                    None => item.clone(),
                };
                (Word::Join, target, Some(*priority))
            }
        };
        let new = NewMove {
            signal: SignalId::new(key.clone(), 1),
            word: word.as_str().to_string(),
            target,
            note: None,
            by: format!("rule:{rule}"),
            at: taken_at.to_string(),
            replaces: None,
        };
        let formed = new
            .to_move(None)
            .map_err(|(field, why)| NotTaken::field(&new.signal, field, why))?;
        let effect = self
            .check_move(&formed, Checked::Formed)
            .map_err(|not| not.of(&new.signal))?;
        let moves = Place::Moves.path();
        write.put(&moves, self.appended(&moves, &[formed.to_record()]));
        if effect == Effect::MakesItem {
            let item = Item {
                rule: Some(rule.clone()),
                priority,
                ..joined_item(&formed)
            };
            write.put(
                Place::Item(formed.target.clone()).path(),
                rec::write(&[item.to_record()]),
            );
        }
        Ok(())
    }

    /// The write of a reader's reading of the capture under `key`:
    /// `signals.rec`, the signals numbered from 1 in the order handed, or, for
    /// a reading of none, the one line that marks the capture read. Refused
    /// when the capture is not held, or has its own signal or a reading already
    /// (a-signals-identity-is-its-key-and-its-number); refused whole, naming
    /// each signal not taken and why, when any lacks a field or names a nature
    /// not of the five, when its position names, as `<path>:<line>`, no raw
    /// file the caller hands in, read from the capture's bank, and line of it,
    /// naming `position`, or when its excerpt does not stand there as one
    /// unbroken run of that file's text beginning on that line, line endings
    /// evened, naming `excerpt`
    /// (a-readers-excerpt-stands-as-millponds-statement-defines-it).
    pub fn read_capture(
        &self,
        key: &Key,
        signals: &[ReadSignal],
        raw: &[RawFile],
    ) -> Result<Write, Refused> {
        let Some(held) = self.captures.get(key) else {
            return Err(NotTaken::new(key, "is no capture the inbox holds").into());
        };
        if held.signals.is_some() {
            let why = if held.has_own_signal() {
                "has its own signal, and a capture whose offer carried an own excerpt takes no reading"
            } else {
                "has a reading, and a capture has at most one"
            };
            return Err(NotTaken::new(key, why).into());
        }
        let mut taken = Vec::with_capacity(signals.len());
        let mut not_taken = Vec::new();
        for (n, read) in (1..).zip(signals) {
            let id = SignalId::new(key.clone(), n);
            match read.to_signal(id.clone()) {
                Err(failures) => not_taken.extend(
                    failures
                        .into_iter()
                        .map(|(field, why)| NotTaken::field(&id, field, why)),
                ),
                Ok(signal) => match stands(&signal.excerpt, &signal.position, raw) {
                    Ok(()) => taken.push(signal),
                    Err((field, why)) => not_taken.push(NotTaken::field(&id, field, why)),
                },
            }
        }
        if !not_taken.is_empty() {
            return Err(Refused(not_taken));
        }
        let mut write = Write::new();
        write.put(Place::Signals(key.clone()).path(), signals_rec(&taken));
        self.check(&write)?;
        Ok(write)
    }

    /// The write of one move: a record appended to `moves.rec`, and, for a join
    /// naming a name no item has had, that item's `item.rec`
    /// (a-signal-has-at-most-one-standing-move). Refused naming the move's
    /// signal when its word is not one of the six, its consequence is missing
    /// or no item's name where it is one, its signal is not held, the signal
    /// has a standing move it does not replace by number, it joins an item sent
    /// or in progress, or it attaches to what is neither sent nor, by the
    /// caller's word, in progress ([`InboxAt::with_in_progress`]).
    pub fn make_move(&self, new: &NewMove) -> Result<Write, Refused> {
        let taken = new
            .to_move(None)
            .map_err(|(field, why)| NotTaken::field(&new.signal, field, why))?;
        let effect = self
            .check_move(&taken, Checked::Formed)
            .map_err(|not| not.of(&new.signal))?;
        let mut write = Write::new();
        let moves = Place::Moves.path();
        write.put(&moves, self.appended(&moves, &[taken.to_record()]));
        if effect == Effect::MakesItem {
            write.put(
                Place::Item(taken.target.clone()).path(),
                rec::write(&[joined_item(&taken).to_record()]),
            );
        }
        self.check(&write)?;
        Ok(write)
    }

    /// The write of a proposed batch: its file alone, holding its proposal
    /// and its moves, each naming the batch, none of which stands while it
    /// is proposed
    /// (a-batch-is-written-whole-and-an-unmoved-signal-is-never-deleted).
    /// Refused naming the batch when its
    /// name is not a name or one a batch of the inbox has had, when it
    /// names no proposer or no time, or holds no move; refused whole,
    /// naming each move not taken and why, when any is invalid on this tip
    /// as [`InboxAt::make_move`] says or two name one signal.
    pub fn propose_batch(
        &self,
        batch: &str,
        by: &str,
        at: &str,
        moves: &[NewMove],
    ) -> Result<Write, Refused> {
        check_name(batch).map_err(|why| NotTaken::field(batch, "batch", why))?;
        if self.batches.contains_key(batch) {
            return Err(NotTaken::new(batch, "is a name a batch of the inbox has had").into());
        }
        if by.is_empty() {
            return Err(NotTaken::field(
                batch,
                "proposed_by",
                "is missing, and a batch names who proposed it",
            )
            .into());
        }
        check_time(at).map_err(|why| NotTaken::field(batch, "proposed_at", why))?;
        if moves.is_empty() {
            return Err(NotTaken::new(
                batch,
                "holds no move, and a batch is the moves proposed together",
            )
            .into());
        }
        let mut taken = Vec::with_capacity(moves.len());
        let mut not_taken = Vec::new();
        let mut moved = BTreeSet::new();
        for new in moves {
            let proposed = match new.to_move(Some(batch)) {
                Ok(proposed) => proposed,
                Err((field, why)) => {
                    not_taken.push(NotTaken::field(&new.signal, field, why));
                    continue;
                }
            };
            if !moved.insert(proposed.signal.clone()) {
                not_taken.push(NotTaken::new(
                    &proposed.signal,
                    "is moved twice in the batch, and a signal has at most one standing move",
                ));
                continue;
            }
            match self.check_move(&proposed, Checked::Formed) {
                Ok(_) => taken.push(proposed),
                Err(not) => not_taken.push(not.of(&proposed.signal)),
            }
        }
        if !not_taken.is_empty() {
            return Err(Refused(not_taken));
        }
        let proposal = Proposal {
            batch: batch.to_string(),
            proposed_by: by.to_string(),
            proposed_at: at.to_string(),
        };
        let mut records = vec![proposal.to_record()];
        records.extend(taken.iter().map(Move::to_record));
        let mut write = Write::new();
        write.put(Place::Batch(batch.to_string()).path(), rec::write(&records));
        self.check(&write)?;
        Ok(write)
    }

    /// The write of a batch's decision: the decision appended to its file
    /// and, when it stands, its moves appended to `moves.rec` with the item
    /// each join naming a new name makes, in one write
    /// (a-batch-is-written-whole-and-an-unmoved-signal-is-never-deleted).
    /// Refused when the batch is not held or is decided already; refused
    /// whole, naming each move and why, when standing and any of its moves
    /// can no longer be taken on this tip.
    pub fn decide_batch(
        &self,
        batch: &str,
        stands: bool,
        by: &str,
        at: &str,
    ) -> Result<Write, Refused> {
        let Some(held) = self.batches.get(batch) else {
            return Err(NotTaken::new(batch, "is no batch the inbox holds").into());
        };
        if let Some(decision) = &held.decision {
            return Err(NotTaken::field(
                batch,
                "stands",
                format!("is decided already: {}", decision.describe()),
            )
            .into());
        }
        if by.is_empty() {
            return Err(NotTaken::field(
                batch,
                "decided_by",
                "is missing, and a decision names who decided",
            )
            .into());
        }
        check_time(at).map_err(|why| NotTaken::field(batch, "decided_at", why))?;
        let decision = Decision {
            batch: batch.to_string(),
            stands,
            decided_by: by.to_string(),
            decided_at: at.to_string(),
        };
        let mut write = Write::new();
        let path = Place::Batch(batch.to_string()).path();
        write.put(&path, self.appended(&path, &[decision.to_record()]));
        if stands {
            // The batch's signals are distinct, so no move of it changes
            // what another's check reads but the items its joins make.
            let mut made = BTreeSet::new();
            let mut not_taken = Vec::new();
            for taken in &held.moves {
                match self.check_move(taken, Checked::Formed) {
                    Err(not) => not_taken.push(not.of(&taken.signal)),
                    Ok(Effect::MakesItem) if made.insert(taken.target.clone()) => write.put(
                        Place::Item(taken.target.clone()).path(),
                        rec::write(&[joined_item(taken).to_record()]),
                    ),
                    Ok(_) => {}
                }
            }
            if !not_taken.is_empty() {
                return Err(Refused(not_taken));
            }
            let records: Vec<Record> = held.moves.iter().map(Move::to_record).collect();
            let moves = Place::Moves.path();
            write.put(&moves, self.appended(&moves, &records));
        }
        self.check(&write)?;
        Ok(write)
    }

    /// The write of an item made from the work an accepted conclusion
    /// proposed: its `item.rec`, naming the conclusion, proposed and with no
    /// signals. Refused naming the name when it is empty, `.`, `..` or holds
    /// a `/`, or is one an item of the inbox has had
    /// (an-items-signals-and-weight-are-read-from-standing-moves), and when
    /// it names no conclusion, no namer or no time.
    pub fn propose_item(
        &self,
        name: &str,
        conclusion: &str,
        by: &str,
        at: &str,
    ) -> Result<Write, Refused> {
        check_name(name).map_err(|why| NotTaken::field(name, "item", why))?;
        if self.items.contains_key(name) {
            return Err(NotTaken::new(name, "is a name an item of the inbox has had").into());
        }
        if conclusion.is_empty() {
            return Err(NotTaken::field(
                name,
                "conclusion",
                "is missing, and an item made from a conclusion names it",
            )
            .into());
        }
        if by.is_empty() {
            return Err(NotTaken::field(
                name,
                "named_by",
                "is missing, and an item names who named it",
            )
            .into());
        }
        check_time(at).map_err(|why| NotTaken::field(name, "named_at", why))?;
        let item = Item {
            item: name.to_string(),
            made_by: MadeBy::Conclusion(conclusion.to_string()),
            named_by: by.to_string(),
            named_at: at.to_string(),
            rule: None,
            priority: None,
            closed_at: None,
        };
        let mut write = Write::new();
        write.put(
            Place::Item(name.to_string()).path(),
            rec::write(&[item.to_record()]),
        );
        self.check(&write)?;
        Ok(write)
    }

    /// The write of the brief of the item `item`: `brief.md`, its first line
    /// naming `weir-brief/1` and the rest the text handed, unchanged, rewriting
    /// that file alone (a-capture-a-signal-and-a-move-never-change). The crate
    /// composes no brief: it records the text curation or the operator hands
    /// (an-items-signals-and-weight-are-read-from-standing-moves). Refused when
    /// the item is not held.
    pub fn write_brief(&self, item: &str, text: &str) -> Result<Write, Refused> {
        if !self.items.contains_key(item) {
            return Err(NotTaken::new(item, "is no item the inbox holds").into());
        }
        let mut write = Write::new();
        write.put(
            Place::Brief(item.to_string()).path(),
            format!("{}\n{text}", Format::brief_line()),
        );
        self.check(&write)?;
        Ok(write)
    }

    /// The write of the close of the rule's item `item` at `closed_at`
    /// (closing-a-rules-item-writes-its-item-record-again-with-its-close,
    /// an-items-signals-and-weight-are-read-from-standing-moves): its
    /// `item.rec` again, as it was with `closed_at` added, the one change a
    /// tip's `item.rec` ever takes, and, where it holds signals, its
    /// `brief.md`, their excerpts as they stand, in the order of their
    /// captures' event times, compared as instants, then of their names, each
    /// after a blank line from the one before, with no word added. Once closed
    /// it takes no more of its rule's joins, so the rule's next join makes its
    /// next item (take-reads-the-policy-in-the-captures-write). Whether its
    /// window has come is the caller's to read, by cadence
    /// (cadence-reads-a-schedule-the-last-run-and-now-alone). Refused when the
    /// item is not held, no rule made it, it is closed already, or `closed_at`
    /// is not a time.
    pub fn close_rule_item(&self, item: &str, closed_at: &str) -> Result<Write, Refused> {
        let Some(held) = self.items.get(item) else {
            return Err(NotTaken::new(item, "is no item the inbox holds").into());
        };
        if held.item.rule.is_none() {
            return Err(NotTaken::field(
                item,
                "rule",
                "is missing: only a rule's item has a window that closes",
            )
            .into());
        }
        if let Some(earlier) = &held.item.closed_at {
            return Err(NotTaken::field(
                item,
                "closed_at",
                format!("is `{earlier}` already, and an item closes once"),
            )
            .into());
        }
        check_time(closed_at).map_err(|why| NotTaken::field(item, "closed_at", why))?;
        let closed = Item {
            closed_at: Some(closed_at.to_string()),
            ..held.item.clone()
        };
        let mut write = Write::new();
        write.put(
            Place::Item(item.to_string()).path(),
            rec::write(&[closed.to_record()]),
        );
        let mut excerpts: Vec<(Option<OffsetDateTime>, &SignalId, &str)> = self
            .item_signals(item)
            .into_iter()
            .filter_map(|id| {
                let signal = self.signal(id)?;
                let event_at = self
                    .capture(&id.key)
                    .and_then(|capture| OffsetDateTime::parse(&capture.event_at, &Rfc3339).ok());
                Some((event_at, id, signal.excerpt.as_str()))
            })
            .collect();
        excerpts.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        if !excerpts.is_empty() {
            let text = excerpts
                .iter()
                .map(|(_, _, excerpt)| *excerpt)
                .collect::<Vec<_>>()
                .join("\n\n");
            write.put(
                Place::Brief(item.to_string()).path(),
                format!("{}\n{text}", Format::brief_line()),
            );
        }
        self.check(&write)?;
        Ok(write)
    }

    /// The write of one send of `items` to `target`: a `weir-send/1` record
    /// appended to each item's `sends.rec`, with the brief as it stands now and
    /// the outcome `open`, so the send keeps the brief whatever it becomes
    /// (an-items-signals-and-weight-are-read-from-standing-moves). Refused
    /// whole, naming each item and why, when an item is not held, has no brief,
    /// is named twice, or was sent to the target at that time already, so a
    /// target and a time name one send; refused when it hands no item, names no
    /// target or no time.
    pub fn send(&self, items: &[&str], target: &str, sent_at: &str) -> Result<Write, Refused> {
        let what = items.join(", ");
        if items.is_empty() {
            return Err(
                NotTaken::new(target, "is handed no item, and a send hands one or more").into(),
            );
        }
        if target.is_empty() {
            return Err(NotTaken::field(
                what,
                "target",
                "is missing, and a send hands its items to one target",
            )
            .into());
        }
        check_time(sent_at).map_err(|why| NotTaken::field(&what, "sent_at", why))?;
        let mut sends = Vec::with_capacity(items.len());
        let mut not_taken = Vec::new();
        for (n, name) in items.iter().enumerate() {
            let Some(item) = self.items.get(*name) else {
                not_taken.push(NotTaken::new(name, "is no item the inbox holds"));
                continue;
            };
            let Some(brief) = &item.brief else {
                not_taken.push(NotTaken::new(
                    name,
                    "has no brief, and a send keeps the brief as it was handed",
                ));
                continue;
            };
            if items[..n].contains(name) {
                not_taken.push(NotTaken::new(name, "is handed twice in one send"));
                continue;
            }
            if send_named(&item.sends, target, sent_at).is_some() {
                not_taken.push(NotTaken::new(
                    name,
                    format!("was sent to `{target}` at `{sent_at}` already"),
                ));
                continue;
            }
            sends.push(SendRecord {
                item: name.to_string(),
                target: target.to_string(),
                brief: Some(brief.clone()),
                sent_at: sent_at.to_string(),
                outcome: Outcome::Open,
            });
        }
        if !not_taken.is_empty() {
            return Err(Refused(not_taken));
        }
        let mut write = Write::new();
        for send in sends {
            let path = Place::Sends(send.item.clone()).path();
            write.put(&path, self.appended(&path, &[send.to_record()]));
        }
        self.check(&write)?;
        Ok(write)
    }

    /// The write of what became of the send of `item` to `target` at `sent_at`:
    /// a record appended after it in `sends.rec`, naming the send by its target
    /// and time and giving the outcome, the send staying as written
    /// (a-capture-a-signal-and-a-move-never-change). Refused when the item is
    /// not held, has no such send or has it settled already, or when the
    /// outcome is `open` or a landing or a conclusion naming nothing.
    pub fn settle_send(
        &self,
        item: &str,
        target: &str,
        sent_at: &str,
        outcome: &Outcome,
    ) -> Result<Write, Refused> {
        let Some(held) = self.items.get(item) else {
            return Err(NotTaken::new(item, "is no item the inbox holds").into());
        };
        match outcome {
            Outcome::Open => {
                return Err(NotTaken::field(
                    item,
                    "outcome",
                    "is open, and a send is settled by a landing, a conclusion or abandoned",
                )
                .into())
            }
            Outcome::Landing(what) | Outcome::Conclusion(what) if what.is_empty() => {
                return Err(NotTaken::field(
                    item,
                    "outcome",
                    format!("is `{outcome}`, which names nothing"),
                )
                .into())
            }
            _ => {}
        }
        let Some(settled) = send_named(&held.sends, target, sent_at) else {
            return Err(
                NotTaken::new(item, format!("has no send to `{target}` at `{sent_at}`")).into(),
            );
        };
        if let Some(earlier) = settled {
            return Err(NotTaken::field(
                item,
                "outcome",
                format!(
                    "of the send to `{target}` at `{sent_at}` is `{}` already",
                    earlier.outcome
                ),
            )
            .into());
        }
        let record = SendRecord {
            item: item.to_string(),
            target: target.to_string(),
            brief: None,
            sent_at: sent_at.to_string(),
            outcome: outcome.clone(),
        };
        let path = Place::Sends(item.to_string()).path();
        let mut write = Write::new();
        write.put(&path, self.appended(&path, &[record.to_record()]));
        self.check(&write)?;
        Ok(write)
    }
}

/// The send of `sends` to `target` at `sent_at`, with what became of it
/// where that is recorded: none when there is no such send.
fn send_named<'a>(
    sends: &'a [SendRecord],
    target: &str,
    sent_at: &str,
) -> Option<Option<&'a SendRecord>> {
    let names_it = |record: &&SendRecord| record.target == target && record.sent_at == sent_at;
    sends.iter().filter(|r| r.is_send()).find(names_it)?;
    Some(sends.iter().filter(|r| !r.is_send()).find(names_it))
}

/// Whether `text` is the item record `tip` with `closed_at` added and
/// nothing else changed, of a rule's item not closed yet: the close of
/// its window
/// (closing-a-rules-item-writes-its-item-record-again-with-its-close).
fn closes(tip: &str, text: &str) -> bool {
    let item = |text: &str| -> Option<Item> {
        match rec::read(text).ok()?.as_slice() {
            [record] => Item::from_record(record).ok(),
            _ => None,
        }
    };
    match (item(tip), item(text)) {
        (Some(before), Some(after)) => {
            before.rule.is_some()
                && before.closed_at.is_none()
                && after.closed_at.is_some()
                && Item {
                    closed_at: None,
                    ..after
                } == before
        }
        _ => false,
    }
}

/// Whether `text` is `tip` with records appended: it begins with the tip's
/// text, and every record the tip holds reads in it as it was, so the
/// appended text starts after a record's end. A text recutils cannot read
/// is the read's to refuse.
fn appends(tip: &str, text: &str) -> bool {
    text.starts_with(tip)
        && match (rec::read(tip), rec::read(text)) {
            (Ok(before), Ok(after)) => after.starts_with(&before),
            _ => true,
        }
}
