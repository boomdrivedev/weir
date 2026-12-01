//! The import operation, held to the scenarios of inbox-import: captures
//! read before their inbox existed, written as the body gave them, held by
//! key like any other, taken whole or not at all, in one write with its
//! report, each move keeping its note and the one word read as a join
//! taken as one (an-import-is-written-by-the-import-operation-alone).

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_capture::CameIn;
use weir_signals::{Imported, ImportedCapture, ImportedSignal, InboxAt, ReadSignal};

use super::common::{after, empty, key, recsel_value};

const BODY: &str = "import:crew-folders";

fn imported_at() -> OffsetDateTime {
    OffsetDateTime::parse("2026-10-25T11:30:00+02:00", &Rfc3339).unwrap()
}

fn read_signal(n: u64, kind: &str) -> ImportedSignal {
    ImportedSignal {
        n,
        signal: ReadSignal {
            kind: kind.into(),
            asserted_by: "the operator".into(),
            assertion: format!("assertion {n}"),
            subjects: vec!["mise".into()],
            argues_with: Vec::new(),
            excerpt: format!("words {n}, as the body read them, standing in no bank"),
            position: format!("signal {n} of the folder"),
        },
    }
}

/// An imported capture under `key` with `signals` signals and no moves.
fn line(key: &str, signals: u64) -> ImportedCapture {
    ImportedCapture {
        key: key.into(),
        source: key.split('/').next().unwrap_or_default().into(),
        event_at: "2026-10-10T14:02:11Z".into(),
        title: Some(format!("{key}, the title")),
        url: None,
        pointer: Some(format!("mac-studio:~/.local/state/crew/{key}")),
        came_in: CameIn::Import("crew-folders".into()),
        signals: (1..=signals).map(|n| read_signal(n, "ask")).collect(),
        moves: Vec::new(),
    }
}

fn import(inbox: &InboxAt, captures: &[ImportedCapture]) -> Imported {
    inbox
        .import(captures, "deneb", imported_at())
        .unwrap_or_else(|refused| panic!("{refused}"))
}

#[test]
fn a_release_capture_imported() {
    let mut release = line("release/mise/2026.10.10", 0);
    release.pointer = Some("mac-studio:~/.local/state/crew/x".into());
    let Imported { write, report } = import(&empty(), &[release]);
    let write = write.unwrap();
    assert_eq!(
        write.files.keys().collect::<Vec<_>>(),
        ["inbox/captures/release/mise/2026.10.10/capture.rec"]
    );
    let text = &write.files["inbox/captures/release/mise/2026.10.10/capture.rec"];
    assert_eq!(recsel_value(text, "key"), "release/mise/2026.10.10");
    assert_eq!(
        recsel_value(text, "pointer"),
        "mac-studio:~/.local/state/crew/x"
    );
    assert_eq!(recsel_value(text, "came_in"), BODY);
    assert_eq!(recsel_value(text, "machine"), "deneb");
    assert_eq!(recsel_value(text, "taken_at"), "2026-10-25T09:30:00Z");
    assert_eq!(recsel_value(text, "unread"), "yes");
    assert_eq!(report.written, [key("release/mise/2026.10.10")]);
    let inbox = after(&empty(), &write);
    let capture = inbox.capture(&key("release/mise/2026.10.10")).unwrap();
    assert_eq!(
        capture.title.as_deref(),
        Some("release/mise/2026.10.10, the title")
    );
    assert_eq!(capture.event_at, "2026-10-10T14:02:11Z");
    assert!(inbox.is_unread(&key("release/mise/2026.10.10")));
}
