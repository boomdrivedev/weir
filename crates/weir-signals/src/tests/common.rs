//! What the crate's unit tests share: the captures, inboxes and moves they
//! build. None runs a program: the records' passing `recfix` is proven by
//! the tests in `tests/recutils`, which run GNU recutils itself
//! (records-are-recutils-at-rest-and-json-in-flight).

#![allow(dead_code)]

use crate::{InboxAt, NewMove, ReadSignal, SignalId, Write};
use weir_capture::{CameIn, Capture, Facts, Key, RawFile, Soaks, Taken};

/// The key `text`, which the test expects the rule to take.
pub fn key(text: &str) -> Key {
    Key::parse(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// A capture under `key` from a run of the release adapter, unread.
pub fn capture(key_text: &str) -> Capture {
    Capture {
        key: key(key_text),
        source: key_text.split('/').next().unwrap_or("release").into(),
        event_at: "2026-10-10T14:02:11Z".into(),
        title: Some(format!("{key_text}, the title")),
        url: None,
        pointer: Some(format!("deneb:/data/inbox/{key_text}")),
        came_in: CameIn::Run("releases".into()),
        machine: "deneb".into(),
        taken_at: "2026-10-17T04:30:05Z".into(),
        unread: true,
        wait: None,
        soaks: Soaks::new(),
        facts: Facts::new(),
    }
}

/// The inbox a tip of `files` holds, which the test expects to read.
pub fn read(files: &[(&str, &str)]) -> InboxAt {
    InboxAt::read(files.iter().copied()).unwrap_or_else(|error| panic!("{error}"))
}

/// The inbox after `write`, which the test expects the check to take.
pub fn after(inbox: &InboxAt, write: &Write) -> InboxAt {
    inbox
        .check(write)
        .unwrap_or_else(|refused| panic!("{refused}"))
}

/// The paths `write` adds or replaces, in order.
pub fn paths(write: &Write) -> Vec<&str> {
    write.files.keys().map(String::as_str).collect()
}

/// An inbox with nothing in it.
pub fn empty() -> InboxAt {
    InboxAt::read(Vec::<(String, String)>::new()).unwrap()
}

/// `inbox` with the capture `key` taken, unread, and read into `n`
/// signals, the excerpt of each a line of its one raw file, `notes.md`, at
/// that line.
pub fn with_signals(inbox: &InboxAt, key_text: &str, n: usize) -> InboxAt {
    with_read(inbox, capture(key_text), n)
}

/// `inbox` with `taken` taken, unread, and read into `n` signals, the
/// excerpt of each a line of its one raw file, `notes.md`, at that line.
pub fn with_read(inbox: &InboxAt, taken: Capture, n: usize) -> InboxAt {
    let key_text = taken.key.to_string();
    let key_text = key_text.as_str();
    let inbox = after(
        inbox,
        &inbox
            .take(&Taken {
                capture: taken,
                own_signal: None,
                rule_move: None,
                rule_wait: None,
            })
            .unwrap_or_else(|refused| panic!("{refused}")),
    );
    let lines: Vec<String> = (1..=n)
        .map(|n| format!("line {n} of {key_text}, as it stands"))
        .collect();
    let raw = RawFile {
        path: "notes.md".into(),
        bytes: lines.join("\n").into_bytes(),
    };
    let reading: Vec<ReadSignal> = (1..)
        .zip(&lines)
        .map(|(n, line)| ReadSignal {
            kind: "ask".into(),
            asserted_by: "upstream".into(),
            assertion: format!("{line}, asserted"),
            subjects: Vec::new(),
            argues_with: Vec::new(),
            excerpt: line.clone(),
            position: format!("notes.md:{n}"),
        })
        .collect();
    let write = inbox
        .read_capture(&key(key_text), &reading, &[raw])
        .unwrap_or_else(|refused| panic!("{refused}"));
    after(&inbox, &write)
}

/// The signal `text` names.
pub fn signal(text: &str) -> SignalId {
    SignalId::parse(text).unwrap_or_else(|error| panic!("{error}"))
}

/// A move of `signal` with `word` and `target`, by `by` at `at`, given no
/// note.
pub fn a_move(signal_text: &str, word: &str, target: &str, by: &str, at: &str) -> NewMove {
    NewMove {
        signal: signal(signal_text),
        word: word.into(),
        target: target.into(),
        note: None,
        by: by.into(),
        at: at.into(),
        replaces: None,
    }
}

/// `inbox` after `new`, which the test expects to be taken.
pub fn moved(inbox: &InboxAt, new: &NewMove) -> InboxAt {
    after(
        inbox,
        &inbox
            .make_move(new)
            .unwrap_or_else(|refused| panic!("{refused}")),
    )
}
