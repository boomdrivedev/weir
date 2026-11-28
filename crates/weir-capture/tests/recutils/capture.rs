use super::common::{recfix, recsel_value};
use weir_capture::*;

fn from_a_run() -> Capture {
    Capture {
        key: Key::parse("release/mise/2026.10.10").unwrap(),
        source: "release".into(),
        event_at: "2026-10-10T14:02:11Z".into(),
        title: Some("mise 2026.10.10".into()),
        url: Some("https://github.com/jdx/mise/releases/tag/v2026.10.10".into()),
        pointer: Some("deneb:/data/inbox/release/mise/2026.10.10".into()),
        came_in: CameIn::Run("releases".into()),
        machine: "deneb".into(),
        taken_at: "2026-10-17T04:30:05Z".into(),
        unread: false,
        facts: Facts::new(),
    }
}

#[test]
fn a_capture_from_a_run() {
    let capture = from_a_run();
    let written = capture.to_rec();
    assert_eq!(
        written,
        "format: weir-capture/1\n\
         key: release/mise/2026.10.10\n\
         source: release\n\
         event_at: 2026-10-10T14:02:11Z\n\
         title: mise 2026.10.10\n\
         url: https://github.com/jdx/mise/releases/tag/v2026.10.10\n\
         pointer: deneb:/data/inbox/release/mise/2026.10.10\n\
         came_in: run:releases\n\
         machine: deneb\n\
         taken_at: 2026-10-17T04:30:05Z\n\
         unread: no\n"
    );
    recfix(&written);
    assert_eq!(Capture::from_rec(&written), Ok(capture));
}

#[test]
fn a_multi_line_value_stays_one_field() {
    let capture = Capture {
        title: Some("mise 2026.10.10\nthe shim fixed".into()),
        ..from_a_run()
    };
    let written = capture.to_rec();
    assert!(
        written.contains("title: mise 2026.10.10\n+ the shim fixed\n"),
        "{written}"
    );
    recfix(&written);
    assert_eq!(
        recsel_value(&written, "title"),
        "mise 2026.10.10\nthe shim fixed"
    );
    assert_eq!(Capture::from_rec(&written), Ok(capture));
}

#[test]
fn stated_facts_read_back() {
    let facts = Facts::stated(&serde_json::json!({
        "length": 900,
        "attendee": ["dana@acme.com", "kim@globex.com"],
        "recorded": true,
        "released": "2026-11-14",
    }))
    .unwrap();
    let capture = Capture {
        facts,
        ..from_a_run()
    };
    let written = capture.to_rec();
    assert!(
        written.ends_with(
            "unread: no\n\
             fact: attendee \"dana@acme.com\"\n\
             fact: attendee \"kim@globex.com\"\n\
             fact: length 900\n\
             fact: recorded true\n\
             fact: released \"2026-11-14\"\n"
        ),
        "{written}"
    );
    recfix(&written);
    assert_eq!(Capture::from_rec(&written), Ok(capture));
}

#[test]
fn a_field_with_no_value_is_left_out() {
    let capture = Capture {
        title: None,
        url: None,
        pointer: None,
        came_in: CameIn::Intake,
        unread: true,
        ..from_a_run()
    };
    let written = capture.to_rec();
    for name in ["title", "url", "pointer"] {
        assert!(!written.contains(&format!("{name}:")), "{written}");
    }
    assert!(written.contains("came_in: intake\n"), "{written}");
    assert!(written.ends_with("unread: yes\n"), "{written}");
    recfix(&written);
    assert_eq!(Capture::from_rec(&written), Ok(capture));
}

#[test]
fn every_way_in_reads_back() {
    for came_in in [
        CameIn::Run("releases".into()),
        CameIn::Intake,
        CameIn::Import("partition-x".into()),
    ] {
        let capture = Capture {
            came_in: came_in.clone(),
            ..from_a_run()
        };
        let written = capture.to_rec();
        recfix(&written);
        assert_eq!(Capture::from_rec(&written), Ok(capture), "{came_in}");
    }
    assert_eq!(CameIn::parse("run:"), None);
    assert_eq!(CameIn::parse("import:"), None);
    assert_eq!(CameIn::parse("cron"), None);
}
