//! The words of a refusal, of a stop and of a head that counts for nothing,
//! where an entry holds a character that steers a terminal (ledger-read).

use serde_json::{json, Value};

use super::local::first;
use super::log::plain;
use super::words;
use crate::{Fault, HeadFault, HeadWriter, Known, Ledger, LogEntry, StoreHead, Uncounted, Unread};

/// A name that clears a terminal, ends its line and turns the text after it.
const STEERS: &str = "v9.Note\u{1b}[2J\r\n\u{9b}1m\u{2028}\u{202e}Written";

/// [`STEERS`] as the words give it.
const SHOWN: &str = "v9.Note\\u{1b}[2J\\r\\n\\u{9b}1m\\u{2028}\\u{202e}Written";

fn entry(number: u64, name: &str, args: Value) -> LogEntry {
    LogEntry {
        number,
        parent: number - 1,
        name: name.to_string(),
        args,
        client: "c".to_string(),
        session: "s".to_string(),
    }
}

/// Asserts that `said` quotes [`STEERS`] by its escapes, on one line.
fn shown(said: &str) {
    assert!(said.contains(SHOWN), "{said:?}");
    assert!(!said.chars().any(char::is_control), "{said:?}");
}

#[test]
fn the_words_of_an_entry_steer_no_terminal() {
    let read = |entries| Ledger::read_entries(entries, &Known::Nothing, &words());
    let a = plain(1);
    let ledger = read(vec![
        entry(1, "v1.LocalDomainMade", first(&a, &a)),
        entry(2, STEERS, json!({})),
    ])
    .expect("the read stops before entry 2");
    let stop = ledger.stop().expect("a stop");
    assert_eq!(stop.event, STEERS);
    shown(&stop.to_string());

    // No local domain's first entry, and one out of its place.
    for number in [1, 2] {
        let unread = read(vec![entry(number, STEERS, json!({}))]).expect_err("a refusal");
        shown(&unread.to_string());
    }
    let why = Fault::KeyLine {
        line: STEERS.to_string(),
        why: "no key".to_string(),
    };
    shown(&why.to_string());
    let unread = Unread::Entry {
        number: 2,
        event: "v1.LocalOwnerKeyRegistered".to_string(),
        why,
    };
    shown(&unread.to_string());
}

#[test]
fn the_words_of_a_head_that_counts_for_nothing_steer_no_terminal() {
    let why = HeadFault::Origin {
        named: STEERS.to_string(),
        origin: "example.dev/notes/d1".to_string(),
    };
    shown(&why.to_string());
    let head = StoreHead {
        entry: 3,
        store: "notes".to_string(),
        drive: "d1".to_string(),
        writer: HeadWriter::Cloud,
        size: 1,
        root: String::new(),
        checkpoint: STEERS.to_string(),
    };
    shown(&Uncounted { head, why }.to_string());
}

#[test]
fn other_words_are_given_as_they_are() {
    let why = Fault::NameHeld {
        name: "caf\u{e9} \\ \u{1f469}\u{200d}\u{1f52c}".to_string(),
        holder: "t".to_string(),
    };
    assert!(why
        .to_string()
        .contains("`caf\u{e9} \\ \u{1f469}\u{200d}\u{1f52c}`"));
}
