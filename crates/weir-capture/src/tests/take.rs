//! Taking lines through a host's inbox and bank, with in-memory fakes of
//! both: what a host takes, holds and refuses, and the records it writes
//! for each line.

use std::fs;

use crate::take::{take, Bank, Inbox, OwnSignal, RawFile, Refused, Take, TakeError, Taken};
use crate::{
    closing_line, cut, CameIn, Capture, Facts, Key, Nature, NotTaken, Soaks, SMALLEST_LIMIT,
};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use super::fakes::{host, Banked, Call};

const LIMIT: usize = 8192;

fn at(time: &str) -> OffsetDateTime {
    OffsetDateTime::parse(time, &Rfc3339).unwrap()
}

fn take_on(machine: &str) -> Take {
    Take::new(
        machine,
        at("2026-10-17T06:30:05+02:00"),
        LIMIT,
        CameIn::Run("releases".into()),
    )
    .unwrap()
}

#[test]
fn a_take_is_made_from_what_the_host_hands_in() {
    let take = take_on("deneb");
    assert_eq!(take.machine(), "deneb");
    assert_eq!(take.taken_at(), "2026-10-17T04:30:05Z");
    assert_eq!(take.limit(), LIMIT);
    assert_eq!(take.came_in(), &CameIn::Run("releases".into()));
}

#[test]
fn a_limit_too_short_for_the_closing_line() {
    let at = at("2026-10-17T04:30:05Z");
    let refused = Take::new("deneb", at, SMALLEST_LIMIT - 1, CameIn::Intake);
    assert_eq!(refused, Err(TakeError::Limit(SMALLEST_LIMIT - 1)));
    assert_eq!(
        refused.unwrap_err().to_string(),
        format!(
            "the limit {} is too short for the closing line: the smallest it may be is {} \
             bytes, the closing line at its widest",
            SMALLEST_LIMIT - 1,
            SMALLEST_LIMIT
        )
    );
    assert!(Take::new("deneb", at, SMALLEST_LIMIT, CameIn::Intake).is_ok());
}

#[test]
fn a_machine_a_pointer_cannot_name_is_refused() {
    let at = at("2026-10-17T04:30:05Z");
    for machine in ["", "deneb:1", "de neb"] {
        assert_eq!(
            Take::new(machine, at, LIMIT, CameIn::Intake),
            Err(TakeError::Machine(machine.into()))
        );
    }
}

#[test]
fn the_fakes_record_every_call_in_order() {
    let (mut inbox, mut bank, calls) = host();
    let key = Key::parse("release/x").unwrap();
    inbox.held.insert("release/held".into());
    assert!(!inbox.holds(&key));
    assert!(inbox.holds(&Key::parse("release/held").unwrap()));
    let files = [RawFile {
        path: "notes.md".into(),
        bytes: b"notes".to_vec(),
    }];
    assert_eq!(
        bank.bank(&key, &files, None),
        Ok("/data/inbox/release/x".into())
    );
    let taken = Taken {
        capture: Capture {
            key: key.clone(),
            source: "release".into(),
            event_at: "2026-10-10T14:02:11Z".into(),
            title: None,
            url: None,
            pointer: Some("deneb:/data/inbox/release/x".into()),
            came_in: CameIn::Intake,
            machine: "deneb".into(),
            taken_at: "2026-10-17T04:30:05Z".into(),
            unread: true,
            wait: None,
            soaks: Soaks::new(),
            facts: Facts::new(),
        },
        own_signal: None,
        rule_move: None,
        rule_wait: None,
    };
    inbox
        .refuse
        .insert("release/x".into(), "the tip moved".into());
    assert!(inbox.write(&taken).is_err());
    bank.discard(&key);
    assert!(bank.banked.is_empty());
    assert_eq!(
        *calls.borrow(),
        [
            Call::Holds("release/x".into()),
            Call::Holds("release/held".into()),
            Call::Bank("release/x".into()),
            Call::Write("release/x".into()),
            Call::Discard("release/x".into()),
        ]
    );
}

/// An offer line of the release `key`, with `extra` fields after the three
/// it needs.
fn offer(key: &str, extra: &str) -> String {
    format!(
        r#"{{"capture": {{"key": "{key}", "source": "release", "event_at": "2026-10-10T14:02:11Z"{extra}}}}}"#
    )
}

const RAW_AND_EXCERPT: &str = r#", "raw": ["notes.md"], "excerpt": {"text": "the notes", "kind": "ask", "asserted_by": "jdx/mise", "assertion": "a release", "subjects": [], "argues_with": [], "position": "notes"}"#;

fn keys(report: &crate::Report) -> Vec<&str> {
    report.taken.iter().map(Key::as_str).collect()
}

#[test]
fn one_bad_key_among_fourteen() {
    let lines: Vec<String> = (1..=14)
        .map(|n| {
            if n == 5 {
                offer("moves/x", "")
            } else {
                offer(&format!("release/tool/{n}"), "")
            }
        })
        .collect();
    let (mut inbox, mut bank, _) = host();
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank);
    assert_eq!(report.taken.len(), 13);
    assert_eq!(inbox.written.len(), 13);
    assert!(!keys(&report).contains(&"moves/x"));
    assert_eq!(report.refused.len(), 1);
    let Refused { line, key, reason } = &report.refused[0];
    assert_eq!(*line, 5);
    assert_eq!(key.as_deref(), Some("moves/x"));
    assert!(reason.contains("`moves`"), "{reason}");
}

#[test]
fn a_line_that_is_not_json_is_named_and_passed() {
    let lines = [
        offer("release/a/1", ""),
        "not json".into(),
        offer("release/b/1", ""),
    ];
    let (mut inbox, mut bank, _) = host();
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank);
    assert_eq!(keys(&report), ["release/a/1", "release/b/1"]);
    assert_eq!(report.refused.len(), 1);
    assert_eq!(report.refused[0].line, 2);
    assert_eq!(report.refused[0].key, None);
    assert!(report.refused[0].reason.contains("not JSON"));
}

#[test]
fn an_import_line_is_named_among_the_refusals_and_the_next_line_taken() {
    let lines = [
        offer("release/a/1", ""),
        r#"{"import": {"capture": {"key": "release/b/1", "source": "release", "event_at": "2026-10-10T14:02:11Z"}, "came_in": "import:old-folders", "signals": [], "moves": []}}"#.into(),
        offer("release/c/1", ""),
    ];
    let (mut inbox, mut bank, _) = host();
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank);
    assert_eq!(keys(&report), ["release/a/1", "release/c/1"]);
    assert_eq!(inbox.written.len(), 2);
    assert_eq!(report.refused.len(), 1);
    assert_eq!(report.refused[0].line, 2);
    let reason = &report.refused[0].reason;
    assert!(
        reason.contains("an import line is read by a host's import operation and never taken"),
        "{reason}"
    );
}

#[test]
fn the_same_release_the_next_day() {
    let (mut inbox, mut bank, calls) = host();
    inbox.held.insert("release/mise/2026.10.10".into());
    let lines = [offer("release/mise/2026.10.10", RAW_AND_EXCERPT)];
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank);
    assert_eq!(report.held, 1);
    assert!(report.taken.is_empty());
    assert!(report.refused.is_empty());
    assert!(inbox.written.is_empty());
    assert!(bank.banked.is_empty());
    assert_eq!(
        *calls.borrow(),
        [Call::Holds("release/mise/2026.10.10".into())]
    );
}

#[test]
fn one_key_twice_in_one_run() {
    let (mut inbox, mut bank, calls) = host();
    let lines = [
        offer("deploy/a/1", ""),
        offer("deploy/a/1", r#", "title": "again""#),
    ];
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank);
    assert_eq!(keys(&report), ["deploy/a/1"]);
    assert_eq!(report.held, 1);
    assert_eq!(inbox.written.len(), 1);
    assert_eq!(inbox.written[0].capture.title, None);
    assert_eq!(
        *calls.borrow(),
        [
            Call::Holds("deploy/a/1".into()),
            Call::Write("deploy/a/1".into())
        ]
    );
}

fn raw_place(files: &[(&str, &[u8])]) -> tempfile::TempDir {
    let place = tempfile::tempdir().unwrap();
    for (path, bytes) in files {
        let path = place.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    place
}

fn raw(paths: &[&str]) -> String {
    let paths: Vec<String> = paths.iter().map(|path| format!("\"{path}\"")).collect();
    format!(r#", "raw": [{}]"#, paths.join(", "))
}

/// An own excerpt of `text`, which must need no JSON escape but newlines.
fn excerpt(text: &str) -> String {
    format!(
        r#", "excerpt": {{"text": "{}", "kind": "ask", "asserted_by": "jdx/mise", "assertion": "mise is released", "subjects": ["release", "mise"], "argues_with": [], "position": "release notes"}}"#,
        text.replace('\n', "\\n")
    )
}

const NOTES: &[u8] = b"## mise 2026.10.10\n\n- the shim\n";
const RELEASE: &[u8] = &[0x7b, 0x00, 0xff, 0xfe, 0x7d, 0x0a];

#[test]
fn the_bank_is_filled_before_the_inbox() {
    let place = raw_place(&[("m/notes.md", NOTES), ("m/release.json", RELEASE)]);
    let (mut inbox, mut bank, calls) = host();
    let lines = [offer(
        "release/mise/2026.10.10",
        &raw(&["m/notes.md", "m/release.json"]),
    )];
    let report = take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    );
    assert_eq!(keys(&report), ["release/mise/2026.10.10"]);
    assert_eq!(
        bank.banked["release/mise/2026.10.10"],
        Banked {
            files: vec![
                RawFile {
                    path: "m/notes.md".into(),
                    bytes: NOTES.to_vec()
                },
                RawFile {
                    path: "m/release.json".into(),
                    bytes: RELEASE.to_vec()
                },
            ],
            whole_excerpt: None,
        }
    );
    assert_eq!(
        *calls.borrow(),
        [
            Call::Holds("release/mise/2026.10.10".into()),
            Call::Bank("release/mise/2026.10.10".into()),
            Call::Write("release/mise/2026.10.10".into()),
        ]
    );
}

#[test]
fn a_raw_file_that_is_not_there() {
    let place = raw_place(&[("other.md", b"x")]);
    let (mut inbox, mut bank, calls) = host();
    let lines = [offer("release/a/1", &raw(&["notes.md"]))];
    let report = take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    );
    assert!(report.taken.is_empty());
    assert_eq!(report.refused.len(), 1);
    assert!(
        report.refused[0].reason.contains("`notes.md`"),
        "{}",
        report.refused[0].reason
    );
    assert!(bank.banked.is_empty());
    assert!(inbox.written.is_empty());
    assert_eq!(*calls.borrow(), [Call::Holds("release/a/1".into())]);
}

#[test]
fn intake_with_no_raw_place() {
    let (mut inbox, mut bank, _) = host();
    let intake = Take::new("deneb", at("2026-10-17T04:30:05Z"), LIMIT, CameIn::Intake).unwrap();
    let lines = [
        offer("deploy/a/1", &raw(&["deploy.log"])),
        offer("deploy/a/2", ""),
    ];
    let report = take(&lines, None, &intake, &mut inbox, &mut bank);
    assert_eq!(keys(&report), ["deploy/a/2"]);
    assert_eq!(report.refused[0].line, 1);
    let reason = &report.refused[0].reason;
    assert!(reason.contains("`deploy.log`"), "{reason}");
    assert!(reason.contains("no raw place"), "{reason}");
    assert!(bank.banked.is_empty());
}

#[cfg(unix)]
#[test]
fn a_raw_file_that_resolves_outside_the_raw_place() {
    let outside = raw_place(&[("secret.md", b"not the adapter's")]);
    let place = raw_place(&[]);
    std::os::unix::fs::symlink(
        outside.path().join("secret.md"),
        place.path().join("notes.md"),
    )
    .unwrap();
    let (mut inbox, mut bank, _) = host();
    let lines = [offer("release/a/1", &raw(&["notes.md"]))];
    let report = take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    );
    assert!(report.taken.is_empty());
    let reason = &report.refused[0].reason;
    assert!(reason.contains("outside the raw place"), "{reason}");
    assert!(bank.banked.is_empty());
}

#[test]
fn a_banked_capture_points_at_its_machine() {
    let place = raw_place(&[("notes.md", NOTES)]);
    let (mut inbox, mut bank, _) = host();
    let lines = [offer("release/mise/2026.10.10", &raw(&["notes.md"]))];
    take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    );
    assert_eq!(
        inbox.written[0].capture.pointer.as_deref(),
        Some("deneb:/data/inbox/release/mise/2026.10.10")
    );
}

#[test]
fn nothing_banked_no_pointer() {
    let (mut inbox, mut bank, calls) = host();
    let lines = [
        offer("release/a/1", ""),
        offer("release/a/2", &excerpt("a short excerpt, kept whole")),
    ];
    take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank);
    assert_eq!(inbox.written.len(), 2);
    assert!(inbox.written.iter().all(|t| t.capture.pointer.is_none()));
    assert!(!calls
        .borrow()
        .iter()
        .any(|call| matches!(call, Call::Bank(_))));
}

fn done(listed: u64, failed: &str) -> String {
    format!(r#"{{"done": {{"listed": {listed}, "failed": [{failed}]}}}}"#)
}

fn cursor(cursor: &str) -> String {
    format!(r#"{{"cursor": "{cursor}"}}"#)
}

/// Forty kibibytes of short lines.
fn forty_kibibytes() -> String {
    let mut text = String::new();
    let mut n = 0;
    while text.len() < 40 * 1024 {
        text.push_str(&format!("- change {n} of this release\n"));
        n += 1;
    }
    text
}

#[test]
fn notes_and_excerpt_both_banked() {
    let place = raw_place(&[("notes.md", NOTES)]);
    let (mut inbox, mut bank, calls) = host();
    let text = forty_kibibytes();
    let lines = [
        offer(
            "release/mise/2026.10.10",
            &format!("{}{}", raw(&["notes.md"]), excerpt(&text)),
        ),
        done(1, ""),
    ];
    let report = take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    )
    .finish(true);
    assert_eq!(keys(&report), ["release/mise/2026.10.10"]);
    assert!(report.complete);
    let banked = &bank.banked["release/mise/2026.10.10"];
    assert_eq!(banked.files[0].bytes, NOTES);
    assert_eq!(banked.whole_excerpt.as_deref(), Some(text.as_str()));
    assert_eq!(inbox.written.len(), 1);
    let written = &inbox.written[0];
    assert_eq!(
        written.capture.pointer.as_deref(),
        Some("deneb:/data/inbox/release/mise/2026.10.10")
    );
    assert!(!written.capture.unread);
    let signal = written.own_signal.as_ref().expect("one own signal");
    assert!(signal.excerpt.len() <= LIMIT);
    let left_out = signal.cut.expect("a cut signal");
    assert_eq!(signal.excerpt, cut(&text, LIMIT).text);
    assert!(signal.excerpt.ends_with(&closing_line(left_out)));
    let order: Vec<Call> = calls.borrow().clone();
    assert_eq!(
        order[1..],
        [
            Call::Bank("release/mise/2026.10.10".into()),
            Call::Write("release/mise/2026.10.10".into())
        ]
    );
}

#[test]
fn a_bank_that_refuses_writes_nothing() {
    let place = raw_place(&[("notes.md", NOTES)]);
    let (mut inbox, mut bank, calls) = host();
    bank.refuse = Some("the disk is full".into());
    let lines = [offer("release/a/1", &raw(&["notes.md"]))];
    let report = take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    );
    assert!(report.taken.is_empty());
    assert!(report.refused[0].reason.contains("the disk is full"));
    assert!(inbox.written.is_empty());
    assert_eq!(
        *calls.borrow(),
        [
            Call::Holds("release/a/1".into()),
            Call::Bank("release/a/1".into()),
            Call::Discard("release/a/1".into()),
        ]
    );
}

#[test]
fn a_raw_place_path_is_relative_to_the_place() {
    let place = raw_place(&[("deep/er/notes.md", NOTES)]);
    let (mut inbox, mut bank, _) = host();
    let lines = [offer("release/a/1", &raw(&["deep/er/notes.md"]))];
    let report = take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    );
    assert_eq!(keys(&report), ["release/a/1"]);
    assert_eq!(bank.banked["release/a/1"].files[0].path, "deep/er/notes.md");
}

#[test]
fn a_releases_notes_as_its_own_excerpt() {
    let (mut inbox, mut bank, calls) = host();
    let lines = [offer(
        "release/mise/2026.10.10",
        &excerpt("mise 2026.10.10 is out.\nIt fixes the shim."),
    )];
    take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank);
    assert_eq!(
        *calls.borrow(),
        [
            Call::Holds("release/mise/2026.10.10".into()),
            Call::Write("release/mise/2026.10.10".into())
        ]
    );
    let written = &inbox.written[0];
    assert!(!written.capture.unread);
    assert_eq!(
        written.own_signal,
        Some(OwnSignal {
            signal: "release/mise/2026.10.10#1".into(),
            kind: Some(Nature::Ask),
            asserted_by: "jdx/mise".into(),
            assertion: "mise is released".into(),
            subjects: vec!["release".into(), "mise".into()],
            argues_with: vec![],
            position: "release notes".into(),
            excerpt: "mise 2026.10.10 is out.\nIt fixes the shim.".into(),
            cut: None,
        })
    );
    assert_eq!(written.rule_move, None);
}

#[test]
fn a_meeting_with_no_excerpt() {
    let place = raw_place(&[(
        "transcript.vtt",
        b"WEBVTT\n\n00:00.000 --> 00:01.000\nhello\n",
    )]);
    let (mut inbox, mut bank, _) = host();
    let lines = [offer("meeting/file/abc", &raw(&["transcript.vtt"]))];
    take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    );
    let written = &inbox.written[0];
    assert!(written.capture.unread);
    assert_eq!(written.own_signal, None);
}

#[test]
fn the_inbox_refuses_a_write() {
    let place = raw_place(&[("notes.md", NOTES)]);
    let (mut inbox, mut bank, calls) = host();
    inbox.refuse.insert(
        "release/a/1".into(),
        "the record fails recfix at the tip".into(),
    );
    let lines = [
        offer("release/a/1", &raw(&["notes.md"])),
        offer("release/a/2", ""),
    ];
    let report = take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    );
    assert_eq!(keys(&report), ["release/a/2"]);
    assert_eq!(report.refused.len(), 1);
    let refused = &report.refused[0];
    assert_eq!(refused.line, 1);
    assert_eq!(refused.key.as_deref(), Some("release/a/1"));
    assert!(
        refused
            .reason
            .contains("the record fails recfix at the tip"),
        "{}",
        refused.reason
    );
    assert!(bank.banked.is_empty());
    assert_eq!(
        calls.borrow()[..4],
        [
            Call::Holds("release/a/1".into()),
            Call::Bank("release/a/1".into()),
            Call::Write("release/a/1".into()),
            Call::Discard("release/a/1".into()),
        ]
    );
}

#[test]
fn a_key_another_writer_lands_first_is_held_and_its_bank_let_go() {
    let place = raw_place(&[("notes.md", NOTES)]);
    let (mut inbox, mut bank, calls) = host();
    inbox.landed_first.insert("release/a/1".into());
    let lines = [
        offer("release/a/1", &raw(&["notes.md"])),
        offer("release/a/1", &raw(&["notes.md"])),
    ];
    let report = take(
        &lines,
        Some(place.path()),
        &take_on("deneb"),
        &mut inbox,
        &mut bank,
    );
    assert!(report.taken.is_empty(), "{:?}", report.taken);
    assert!(report.refused.is_empty(), "{:?}", report.refused);
    assert_eq!(report.held, 2);
    assert!(inbox.written.is_empty());
    assert!(bank.banked.is_empty());
    assert_eq!(
        calls.borrow()[..],
        [
            Call::Holds("release/a/1".into()),
            Call::Bank("release/a/1".into()),
            Call::Write("release/a/1".into()),
            Call::Discard("release/a/1".into()),
        ]
    );
}

#[test]
fn a_refused_write_with_nothing_banked_discards_nothing() {
    let (mut inbox, mut bank, calls) = host();
    inbox.refuse.insert("release/a/1".into(), "no".into());
    let lines = [offer("release/a/1", "")];
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank);
    assert_eq!(report.refused.len(), 1);
    assert!(!calls
        .borrow()
        .iter()
        .any(|call| matches!(call, Call::Discard(_))));
}

fn five() -> Vec<String> {
    (1..=5)
        .map(|n| offer(&format!("deploy/web/{n}"), ""))
        .collect()
}

#[test]
fn an_adapter_that_exits_without_its_completion() {
    let mut lines = five();
    lines.insert(3, cursor("c2"));
    for exited_ok in [true, false] {
        let (mut inbox, mut bank, _) = host();
        let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank).finish(exited_ok);
        assert_eq!(report.taken.len(), 5);
        assert_eq!(inbox.written.len(), 5);
        assert!(!report.complete);
        assert_eq!(report.cursor, None);
        assert_eq!(report.listed, None);
    }
}

#[test]
fn the_next_run_offers_the_five_again() {
    let (mut inbox, mut bank, calls) = host();
    for n in 1..=5 {
        inbox.held.insert(format!("deploy/web/{n}"));
    }
    let mut lines = five();
    lines.push(cursor("c3"));
    lines.push(done(5, ""));
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank).finish(true);
    assert_eq!(report.held, 5);
    assert!(report.taken.is_empty());
    assert!(inbox.written.is_empty());
    assert!(!calls
        .borrow()
        .iter()
        .any(|call| matches!(call, Call::Write(_) | Call::Bank(_))));
    assert!(report.complete);
    assert_eq!(report.cursor.as_deref(), Some("c3"));
}

#[test]
fn a_completion_with_failures_and_success() {
    let (mut inbox, mut bank, _) = host();
    let lines = [
        cursor("c1"),
        offer("release/a/1", ""),
        cursor("c2"),
        done(2, r#"{"what": "github:jdx/mise", "why": "HTTP 502"}"#),
    ];
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank).finish(true);
    assert!(report.complete);
    assert_eq!(report.cursor.as_deref(), Some("c2"));
    assert_eq!(report.listed, Some(2));
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].what, "github:jdx/mise");
    assert_eq!(report.failed[0].why, "HTTP 502");
}

const NOT_TAKEN: &str = r#"{"key": "release/acme/2.1", "repository": "example/site", "why": "all that is new in it came of example/site"}"#;

/// A completion that lists the failures `failed` and the items `not_taken`.
fn done_leaving(listed: u64, failed: &str, not_taken: &str) -> String {
    format!(
        r#"{{"done": {{"listed": {listed}, "failed": [{failed}], "not_taken": [{not_taken}]}}}}"#
    )
}

/// The report of a run of `lines` that exits reporting success, on a host
/// that holds nothing.
fn report_of(lines: &[String]) -> crate::Report {
    let (mut inbox, mut bank, _) = host();
    take(lines, None, &take_on("deneb"), &mut inbox, &mut bank).finish(true)
}

#[test]
fn a_run_that_took_nothing_and_says_why() {
    let report = report_of(&[cursor("c2"), done_leaving(1, "", NOT_TAKEN)]);
    assert!(report.complete);
    assert_eq!(report.cursor.as_deref(), Some("c2"));
    assert!(report.taken.is_empty());
    assert_eq!(report.failed, []);
    assert_eq!(
        report.not_taken,
        [NotTaken {
            key: Key::parse("release/acme/2.1").unwrap(),
            repository: Some("example/site".into()),
            version: None,
            why: "all that is new in it came of example/site".into(),
        }]
    );
}

#[test]
fn a_failure_beside_an_item_not_taken() {
    let failure = r#"{"what": "github:acme", "why": "HTTP 502"}"#;
    let report = report_of(&[done_leaving(2, failure, NOT_TAKEN)]);
    let failed: Vec<&str> = report.failed.iter().map(|f| f.what.as_str()).collect();
    assert_eq!(failed, ["github:acme"]);
    let left: Vec<&str> = report.not_taken.iter().map(|n| n.key.as_str()).collect();
    assert_eq!(left, ["release/acme/2.1"]);
}

#[test]
fn a_run_that_says_nothing_of_what_it_left() {
    let with = |completion| report_of(&[offer("release/a/1", ""), cursor("c2"), completion]);
    let silent = with(done(2, ""));
    assert_eq!(silent.not_taken, []);
    let mut listing = with(done_leaving(2, "", NOT_TAKEN));
    assert_eq!(listing.not_taken.len(), 1);
    listing.not_taken.clear();
    assert_eq!(silent, listing);
}

#[test]
fn a_completion_then_a_failing_exit() {
    let (mut inbox, mut bank, _) = host();
    let lines = [offer("release/a/1", ""), cursor("c2"), done(1, "")];
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank).finish(false);
    assert!(!report.complete);
    assert_eq!(report.cursor, None);
    assert_eq!(report.last_cursor.as_deref(), Some("c2"));
}

#[test]
fn an_intake_keeps_no_cursor() {
    let (mut inbox, mut bank, _) = host();
    let intake = Take::new("deneb", at("2026-10-17T04:30:05Z"), LIMIT, CameIn::Intake).unwrap();
    let lines = [offer("deploy/a/1", ""), cursor("c1"), done(1, "")];
    let report = take(&lines, None, &intake, &mut inbox, &mut bank).finish(true);
    assert!(report.complete);
    assert_eq!(report.cursor, None);
    assert_eq!(inbox.written[0].capture.came_in, CameIn::Intake);
}

#[test]
fn the_report_serializes_to_json() {
    let (mut inbox, mut bank, _) = host();
    inbox.held.insert("release/held/1".into());
    let lines = [
        offer("release/a/1", ""),
        offer("release/held/1", ""),
        offer("moves/x", ""),
        "not json".into(),
        cursor("c9"),
        done_leaving(4, r#"{"what": "x", "why": "HTTP 502"}"#, NOT_TAKEN),
    ];
    let report = take(&lines, None, &take_on("deneb"), &mut inbox, &mut bank).finish(true);
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(json["taken"], serde_json::json!(["release/a/1"]));
    assert_eq!(json["held"], 1);
    assert_eq!(json["refused"][0]["line"], 3);
    assert_eq!(json["refused"][0]["key"], "moves/x");
    assert_eq!(json["refused"][1]["line"], 4);
    assert!(json["refused"][1].get("key").is_none());
    assert_eq!(json["listed"], 4);
    assert_eq!(
        json["failed"],
        serde_json::json!([{"what": "x", "why": "HTTP 502"}])
    );
    assert_eq!(
        json["not_taken"],
        serde_json::json!([{
            "key": "release/acme/2.1",
            "repository": "example/site",
            "why": "all that is new in it came of example/site",
        }])
    );
    assert_eq!(json["complete"], true);
    assert_eq!(json["cursor"], "c9");
    assert!(json.get("last_cursor").is_none());
}

/// What one host writes of the lines of two_hosts: each capture's record,
/// and each own signal, in the order written.
fn one_host(machine: &str) -> (Vec<String>, Vec<Option<OwnSignal>>, crate::Report) {
    let text = forty_kibibytes();
    let lines = [
        offer(
            "release/mise/2026.10.10",
            &format!("{}{}", raw(&["mise/notes.md"]), excerpt(&text)),
        ),
        offer("release/mise/2026.9.18", &raw(&["mise/old.md"])),
        offer("moves/x", ""),
        offer(
            "release/mise/2026.10.10-title",
            r#", "title": "mise\nsecond line", "url": "https://example.org/m""#,
        ),
        cursor("c1"),
        done(4, ""),
    ];
    // Each host its own raw place, holding the same files.
    let place = raw_place(&[("mise/notes.md", NOTES), ("mise/old.md", b"old")]);
    let (mut inbox, mut bank, _) = host();
    inbox.held.insert("release/mise/2026.9.18".into());
    let report = take(
        &lines,
        Some(place.path()),
        &take_on(machine),
        &mut inbox,
        &mut bank,
    )
    .finish(true);
    let records = inbox
        .written
        .iter()
        .map(|taken| taken.capture.to_rec())
        .collect();
    let signals = inbox
        .written
        .iter()
        .map(|taken| taken.own_signal.clone())
        .collect();
    (records, signals, report)
}

#[test]
fn two_hosts_one_set_of_lines() {
    let (records, signals, report) = one_host("deneb");
    assert_eq!(report.taken.len(), 2);
    assert_eq!(report.held, 1);
    assert_eq!(report.refused.len(), 1);
    assert!(signals[0].as_ref().unwrap().cut.is_some());
    let (other_records, other_signals, other_report) = one_host("deneb");
    assert_eq!(records, other_records);
    assert_eq!(signals, other_signals);
    assert_eq!(report, other_report);
}

#[test]
fn only_the_machine_differs() {
    let (records, signals, _) = one_host("deneb");
    let (other_records, other_signals, _) = one_host("vega");
    assert_eq!(signals, other_signals);
    assert_eq!(records.len(), other_records.len());
    for (record, other) in records.iter().zip(&other_records) {
        let lines: Vec<&str> = record.lines().collect();
        let other_lines: Vec<&str> = other.lines().collect();
        assert_eq!(lines.len(), other_lines.len());
        for (line, other_line) in lines.iter().zip(&other_lines) {
            if line == other_line {
                continue;
            }
            if let Some(path) = line.strip_prefix("pointer: deneb:") {
                assert_eq!(other_line.strip_prefix("pointer: vega:"), Some(path));
            } else {
                assert_eq!(*line, "machine: deneb");
                assert_eq!(*other_line, "machine: vega");
            }
        }
        assert_ne!(record, other);
    }
}
