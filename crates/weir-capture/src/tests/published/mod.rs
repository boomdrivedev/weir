//! The reader of an adapter's lines in the last published host: `line.rs`
//! is `crates/weir-capture/src/line.rs` of weir's commit `d9d6029e`,
//! v0.2.2, without its own tests and unchanged otherwise. It stands to
//! prove that a host built on that reader reads past what a completion
//! lists as not taken, and reads the rest as it did
//! (a-run-is-recorded-whole). A test of today's reader would say nothing of
//! the published one once the two differ. Never edit the copy: it goes,
//! with this folder, once no published host has that reader.

// The copy is whole, and the test calls its reader alone.
#[allow(dead_code)]
mod line;

use crate::{Completion, Failure, Key, Line, NotTaken};

#[test]
fn a_host_of_the_last_published_reader() {
    let mut done = Completion {
        listed: 2,
        failed: vec![Failure {
            what: "github:acme".into(),
            why: "HTTP 502".into(),
        }],
        not_taken: vec![NotTaken {
            key: Key::parse("release/acme/2.1").unwrap(),
            repository: Some("example/site".into()),
            version: Some("2.1".into()),
            why: "all that is new in it came of example/site".into(),
        }],
    };
    let listing = Line::Done(done.clone()).to_json();
    assert!(listing.contains("not_taken"), "{listing}");
    done.not_taken.clear();
    let without = Line::Done(done).to_json();
    assert!(!without.contains("not_taken"), "{without}");

    let read = line::read_line(&listing);
    assert_eq!(read, line::read_line(&without));
    assert_eq!(
        read,
        Ok(line::Line::Done(line::Completion {
            listed: 2,
            failed: vec![line::Failure {
                what: "github:acme".into(),
                why: "HTTP 502".into(),
            }],
        }))
    );
}
