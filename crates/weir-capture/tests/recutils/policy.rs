//! A take given a policy reads it in the capture's write: the rules' moves
//! land with the capture and its signals, and two hosts given the same
//! lines write the same records, through the fakes of a host's inbox and
//! bank (take-reads-the-policy-in-the-captures-write,
//! a-capture-its-own-signal-and-a-rules-move-land-in-one-write,
//! two-hosts-given-the-same-lines-write-the-same-records,
//! a-signals-excerpt-stands-verbatim-in-its-raw-material).

use std::io::Write as _;
use std::process::Command;

use jiff::tz::TimeZone;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_capture::take::{take, Take, Taken};
use weir_capture::{CameIn, Capture};
use weir_policy::{People, Policy, Value};

use super::fakes::host;

const C9: &str = include_str!("../../../weir-policy/tests/c9.toml");

const TAKEN_AT: &str = "2026-11-12T10:05:00Z";

fn bare_take(came_in: CameIn) -> Take {
    let at = OffsetDateTime::parse(TAKEN_AT, &Rfc3339).unwrap();
    Take::new("deneb", at, 8192, came_in).unwrap()
}

/// A take on deneb at 10:05, given `settings`' policy and people list, read
/// in UTC.
fn take_with(settings: &str, came_in: CameIn) -> Take {
    bare_take(came_in).with_policy(
        Policy::read(settings).expect("a policy"),
        People::read(settings).expect("a people list"),
        TimeZone::UTC,
    )
}

/// What one write hands the inbox of a take of `lines`.
fn written(lines: &[String], how: &Take) -> Vec<Taken> {
    let (mut inbox, mut bank, _) = host();
    let report = take(lines, None, how, &mut inbox, &mut bank);
    assert_eq!(report.refused, [], "{report:?}");
    inbox.written
}

/// A meeting's offer titled `title`, with no excerpt, stating `facts`.
fn meeting(key: &str, title: &str, facts: &str) -> String {
    format!(
        r#"{{"capture": {{"key": "{key}", "source": "meeting", "event_at": "2026-11-12T09:00:00Z", "title": "{title}", "facts": {facts}}}}}"#
    )
}

/// Holds `record` to `recfix --check`, as a write is held before it lands
/// (records-are-recutils-at-rest-and-json-in-flight).
fn recfix_check(record: &str) {
    let mut file = tempfile::NamedTempFile::new().expect("a temporary file");
    file.write_all(record.as_bytes())
        .expect("the record written");
    file.flush().expect("the record flushed");
    let output = Command::new("recfix")
        .arg("--check")
        .arg(file.path())
        .output()
        .unwrap_or_else(|error| panic!("recfix is not on PATH: {error}"));
    assert!(
        output.status.success(),
        "recfix refused:\n{record}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_captures_stated_facts_are_written_with_it() {
    let line = meeting(
        "meeting/file/planning",
        "Planning",
        r#"{"length": 900, "attendee": ["dana@acme.com"]}"#,
    );
    let written = written(&[line], &take_with(C9, CameIn::Run("meetings".into())));
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    let record = taken.capture.to_rec();
    assert!(
        record.ends_with("unread: yes\nfact: attendee \"dana@acme.com\"\nfact: length 900\n"),
        "{record}"
    );
    assert!(!record.contains("attendee."), "{record}");
    recfix_check(&record);
    let read = Capture::from_rec(&record).expect("the record read back");
    assert_eq!(read, taken.capture);
    assert_eq!(
        read.facts.get("attendee"),
        Some(&[Value::Text("dana@acme.com".into())][..])
    );
}
