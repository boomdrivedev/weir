use std::ffi::OsStr;

use crate::Look;

/// The look of a terminal of `width` columns, with neither variable set.
fn terminal(width: usize) -> Look {
    Look::decide(Some(width), None, None)
}

#[test]
fn widths() {
    let looks = [
        terminal(58),
        terminal(92),
        terminal(200),
        Look::decide(None, None, None),
    ];
    assert_eq!(looks.map(|look| look.width()), [58, 92, 96, 96]);
    assert_eq!(Look::color(200).width(), 96);
    assert_eq!(Look::plain(200).width(), 96);
}

#[test]
fn each_cause_of_plain_output() {
    let decide = |terminal, no_color: Option<&str>, term: Option<&str>| {
        Look::decide(terminal, no_color.map(OsStr::new), term.map(OsStr::new)).has_color()
    };
    assert!(decide(Some(92), None, None));
    assert!(decide(Some(92), None, Some("xterm-256color")));
    assert!(!decide(Some(92), Some("1"), None));
    assert!(decide(Some(92), Some(""), None));
    assert!(!decide(Some(92), None, Some("dumb")));
    assert!(!decide(None, None, Some("xterm-256color")));
}

#[test]
fn a_width_under_20() {
    assert_eq!(terminal(19).width(), 20);
    assert_eq!(terminal(0).width(), 20);
    assert_eq!(Look::color(3), Look::color(20));
    assert_eq!(Look::plain(3), Look::plain(20));
}
