//! Signals and readings: the record `weir-signal/1`, the own signal written
//! with its capture, and a reader's one reading
//! (a-capture-its-own-signal-and-a-rules-move-land-in-one-write,
//! a-signals-identity-is-its-key-and-its-number).

use weir_capture::rec::{self, Record};
use weir_capture::{LeftOut, Nature, OwnSignal, Taken};
use weir_signals::signal::{signals_rec, EMPTY_READING};
use weir_signals::{InboxAt, Signal, SignalId};

use super::common::{after, capture, empty, key, paths, recfix, recsel_value};

fn id(text: &str) -> SignalId {
    SignalId::parse(text).unwrap()
}

fn a_signal(signal: &str) -> Signal {
    Signal {
        signal: id(signal),
        kind: Some(Nature::Ask),
        asserted_by: "jdx/mise".into(),
        assertion: "mise 2026.10.10 is released; the repository pins 2026.9.18.".into(),
        subjects: vec!["release".into(), "mise".into()],
        argues_with: vec!["packages/mise/default.nix".into()],
        excerpt: "## Fixes\n\n- the shim no longer times out\n".into(),
        position: "release notes".into(),
        cut: None,
    }
}

fn own_signal(key: &str, cut: Option<LeftOut>) -> OwnSignal {
    let signal = a_signal(&format!("{key}#1"));
    OwnSignal {
        signal: signal.signal.to_string(),
        kind: signal.kind,
        asserted_by: signal.asserted_by,
        assertion: signal.assertion,
        subjects: signal.subjects,
        argues_with: signal.argues_with,
        position: signal.position,
        excerpt: signal.excerpt,
        cut,
    }
}

fn taken_with_own(key: &str, cut: Option<LeftOut>) -> Taken {
    Taken {
        capture: weir_capture::Capture {
            unread: false,
            ..capture(key)
        },
        own_signal: Some(own_signal(key, cut)),
        rule_move: None,
        rule_wait: None,
    }
}

/// A rule's own signal of the capture `key`, titled `title`: no nature,
/// its excerpt and assertion the title, asserted by its source, at
/// `title` (a-signals-excerpt-stands-verbatim-in-its-raw-material).
fn rules_signal(key: &str, title: &str, source: &str) -> Signal {
    Signal {
        signal: id(&format!("{key}#1")),
        kind: None,
        asserted_by: source.into(),
        assertion: title.into(),
        subjects: vec![],
        argues_with: vec![],
        excerpt: title.into(),
        position: "title".into(),
        cut: None,
    }
}

#[test]
fn a_signal_holds_every_field_in_order() {
    let signal = Signal {
        cut: Some(LeftOut {
            lines: 812,
            bytes: 39020,
        }),
        ..a_signal("release/mise/2026.10.10#1")
    };
    let written = signals_rec(std::slice::from_ref(&signal));
    assert_eq!(
        written,
        "format: weir-signal/1\n\
         signal: release/mise/2026.10.10#1\n\
         kind: ask\n\
         asserted_by: jdx/mise\n\
         assertion: mise 2026.10.10 is released; the repository pins 2026.9.18.\n\
         subjects: release\n\
         subjects: mise\n\
         argues_with: packages/mise/default.nix\n\
         excerpt: ## Fixes\n\
         +\n\
         + - the shim no longer times out\n\
         +\n\
         position: release notes\n\
         cut: 812 lines and 39020 bytes\n"
    );
    recfix(&written);
    assert_eq!(recsel_value(&written, "cut"), "812 lines and 39020 bytes");
    assert_eq!(recsel_value(&written, "excerpt"), signal.excerpt);
    let records = rec::read(&written).unwrap();
    assert_eq!(Signal::from_record(&records[0]), Ok(signal));
}

#[test]
fn empty_lists() {
    let signal = Signal {
        subjects: Vec::new(),
        argues_with: Vec::new(),
        ..a_signal("meeting/file/ab12#1")
    };
    let written = signals_rec(std::slice::from_ref(&signal));
    assert!(!written.contains("subjects:"), "{written}");
    assert!(!written.contains("argues_with:"), "{written}");
    assert!(!written.contains("cut:"), "{written}");
    recfix(&written);
    let read = Signal::from_record(&rec::read(&written).unwrap()[0]).unwrap();
    assert!(read.subjects.is_empty());
    assert!(read.argues_with.is_empty());
    assert_eq!(read, signal);
}

#[test]
fn a_signal_with_a_field_left_empty_is_refused_naming_it() {
    let record = a_signal("release/x#1").to_record();
    for field in ["asserted_by", "assertion", "excerpt", "position"] {
        let mut empty = Record::new();
        for (name, value) in record.fields() {
            empty.push(name, if name == field { "" } else { value.as_str() });
        }
        let error = Signal::from_record(&empty).unwrap_err();
        assert_eq!(error.field.as_deref(), Some(field), "{error}");
        assert_eq!(error.to_string(), format!("`{field}` is empty"));
    }
    // A tip holding one is refused, as a reading of one is.
    let read = weir_capture::Capture {
        unread: false,
        ..capture("release/a")
    }
    .to_rec();
    let written = signals_rec(&[a_signal("release/a#1")]);
    let files = |signals: &str| {
        vec![
            ("inbox/captures/release/a/capture.rec", read.clone()),
            ("inbox/captures/release/a/signals.rec", signals.to_string()),
        ]
    };
    InboxAt::read(files(&written)).unwrap();
    let emptied = written.replace("asserted_by: jdx/mise\n", "asserted_by:\n");
    recfix(&emptied);
    let error = InboxAt::read(files(&emptied)).unwrap_err();
    assert_eq!(error.path, "inbox/captures/release/a/signals.rec");
    assert_eq!(error.record, Some(1));
    assert_eq!(error.field.as_deref(), Some("asserted_by"));
    // And so is a write formed elsewhere that holds one.
    let inbox = after(
        &empty(),
        &empty()
            .take(&Taken {
                capture: capture("release/a"),
                own_signal: None,
                rule_move: None,
                rule_wait: None,
            })
            .unwrap(),
    );
    let mut write = weir_signals::Write::new();
    write.put("inbox/captures/release/a/signals.rec", emptied);
    let refused = inbox.check(&write).unwrap_err();
    assert_eq!(refused.0[0].what, "inbox/captures/release/a/signals.rec");
    assert_eq!(refused.0[0].field.as_deref(), Some("asserted_by"));
}

#[test]
fn every_nature_reads_back() {
    for kind in Nature::ALL {
        let signal = Signal {
            kind: Some(kind),
            ..a_signal("release/x#1")
        };
        let written = signals_rec(std::slice::from_ref(&signal));
        recfix(&written);
        assert_eq!(recsel_value(&written, "kind"), kind.as_str());
        assert_eq!(
            Signal::from_record(&rec::read(&written).unwrap()[0]),
            Ok(signal)
        );
    }
}

#[test]
fn a_reading_of_none_is_one_line_naming_the_format() {
    let written = signals_rec(&[]);
    assert_eq!(written, format!("{EMPTY_READING}\n"));
    assert_eq!(written, "# weir-signal/1: read, no signals\n");
    recfix(&written);
}

#[test]
fn a_cut_own_signal() {
    let left_out = LeftOut {
        lines: 812,
        bytes: 39020,
    };
    let taken = taken_with_own("release/mise/2026.10.10", Some(left_out));
    let inbox = empty();
    let write = inbox.take(&taken).unwrap();
    let signals = &write.files["inbox/captures/release/mise/2026.10.10/signals.rec"];
    assert_eq!(recsel_value(signals, "signal"), "release/mise/2026.10.10#1");
    assert_eq!(recsel_value(signals, "cut"), "812 lines and 39020 bytes");
    let inbox = after(&inbox, &write);
    let key = key("release/mise/2026.10.10");
    assert_eq!(inbox.capture(&key), Some(&taken.capture));
    let signals = inbox.signals(&key).unwrap();
    assert_eq!(signals.len(), 1);
    assert_eq!(signals[0].cut, Some(left_out));
    assert_eq!(
        signals[0],
        Signal::own(taken.own_signal.as_ref().unwrap()).unwrap()
    );
}

#[test]
fn an_unread_capture() {
    let taken = Taken {
        capture: capture("release/a"),
        own_signal: None,
        rule_move: None,
        rule_wait: None,
    };
    let inbox = empty();
    let write = inbox.take(&taken).unwrap();
    assert_eq!(paths(&write), ["inbox/captures/release/a/capture.rec"]);
    assert_eq!(
        recsel_value(
            &write.files["inbox/captures/release/a/capture.rec"],
            "unread"
        ),
        "yes"
    );
    let inbox = after(&inbox, &write);
    assert!(inbox.holds(&key("release/a")));
    assert_eq!(inbox.signals(&key("release/a")), None);
}

#[test]
fn an_own_signal_a_rule_made_has_no_nature() {
    let stand_up = weir_capture::Capture {
        title: Some("Daily stand-up".into()),
        source: "meeting".into(),
        unread: false,
        ..capture("meeting/file/standup")
    }
    .to_rec();
    let signal = rules_signal("meeting/file/standup", "Daily stand-up", "meeting");
    let written = signals_rec(std::slice::from_ref(&signal));
    assert!(!written.contains("kind:"), "{written}");
    recfix(&written);
    let files = |signals: &str| {
        vec![
            (
                "inbox/captures/meeting/file/standup/capture.rec",
                stand_up.clone(),
            ),
            (
                "inbox/captures/meeting/file/standup/signals.rec",
                signals.to_string(),
            ),
        ]
    };
    let inbox = InboxAt::read(files(&written)).unwrap();
    let read = inbox.signal(&id("meeting/file/standup#1")).unwrap();
    assert_eq!(read.kind, None);
    assert_eq!(read, &signal);

    // One that differs from a rule's own signal is refused naming the
    // field that differs.
    for (changed, field) in [
        (
            Signal {
                excerpt: "Weekly stand-up".into(),
                ..signal.clone()
            },
            "excerpt",
        ),
        (
            Signal {
                asserted_by: "calendar".into(),
                ..signal.clone()
            },
            "asserted_by",
        ),
        (
            Signal {
                position: "line 1".into(),
                ..signal.clone()
            },
            "position",
        ),
        (
            Signal {
                subjects: vec!["stand-up".into()],
                ..signal.clone()
            },
            "subjects",
        ),
    ] {
        let error = InboxAt::read(files(&signals_rec(&[changed]))).unwrap_err();
        assert_eq!(
            error.path,
            "inbox/captures/meeting/file/standup/signals.rec"
        );
        assert_eq!(error.field.as_deref(), Some(field), "{error}");
    }
    // A capture with no title is its own signal by its key.
    let untitled = weir_capture::Capture {
        title: None,
        source: "deploy".into(),
        unread: false,
        ..capture("deploy/web/42")
    }
    .to_rec();
    let by_key = signals_rec(&[rules_signal("deploy/web/42", "deploy/web/42", "deploy")]);
    InboxAt::read([
        (
            "inbox/captures/deploy/web/42/capture.rec",
            untitled.as_str(),
        ),
        ("inbox/captures/deploy/web/42/signals.rec", by_key.as_str()),
    ])
    .unwrap();
}

#[test]
fn a_signal_of_no_nature_that_no_rule_made() {
    let unread = capture("release/a").to_rec();
    let reading = signals_rec(&[Signal {
        kind: None,
        ..a_signal("release/a#1")
    }]);
    recfix(&reading);
    let error = InboxAt::read([
        ("inbox/captures/release/a/capture.rec", unread.as_str()),
        ("inbox/captures/release/a/signals.rec", reading.as_str()),
    ])
    .unwrap_err();
    assert_eq!(error.path, "inbox/captures/release/a/signals.rec");
    assert_eq!(error.record, Some(1));
    assert_eq!(error.field.as_deref(), Some("kind"));
    // Nor is the second signal of a capture's reading a rule's.
    let read = weir_capture::Capture {
        unread: false,
        ..capture("release/a")
    }
    .to_rec();
    let two = signals_rec(&[
        a_signal("release/a#1"),
        Signal {
            kind: None,
            ..a_signal("release/a#2")
        },
    ]);
    let error = InboxAt::read([
        ("inbox/captures/release/a/capture.rec", read.as_str()),
        ("inbox/captures/release/a/signals.rec", two.as_str()),
    ])
    .unwrap_err();
    assert_eq!(error.record, Some(2));
    assert_eq!(error.field.as_deref(), Some("kind"));
}
