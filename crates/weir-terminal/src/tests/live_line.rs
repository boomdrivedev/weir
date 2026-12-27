use std::time::Duration;

use textwrap::core::display_width;

use super::tagged;
use crate::live_line::time_so_far;
use crate::{LiveLine, Look};

/// `line` at its first turn after 13 minutes, each code as its tag.
fn shown(line: &LiveLine, width: usize) -> String {
    tagged(&line.render(&Look::color(width), 0, Duration::from_secs(13 * 60)))
}

#[test]
fn each_form() {
    let forms = [
        (0, "0 s"),
        (59, "59 s"),
        (60, "1 min"),
        (59 * 60 + 59, "59 min"),
        (60 * 60, "1 h"),
        (125 * 60, "2 h 5 min"),
        (50 * 60 * 60, "50 h"),
    ];
    for (seconds, form) in forms {
        assert_eq!(time_so_far(Duration::from_secs(seconds)), form);
    }
    assert_eq!(time_so_far(Duration::from_millis(59_999)), "59 s");
}

#[test]
fn a_narrow_terminal() {
    let line = LiveLine::new("1 at work for", ", 1 asks you")
        .note("Ctrl-C: nothing new starts, begun work goes on");
    let gap = " ".repeat(10);
    assert_eq!(
        shown(&line, 92),
        format!(
            " <cyan>⠋</> 1 at work for 13 min, 1 asks you{gap}\
             <dim>Ctrl-C: nothing new starts, begun work goes on</>"
        )
    );
    assert_eq!(
        shown(&line, 58),
        " <cyan>⠋</> 1 at work for 13 min, 1 asks you"
    );
    assert_eq!(shown(&line, 20), " <cyan>⠋</> 1 at work ...");
    for width in 20..=96 {
        let text = line.render(&Look::plain(width), 0, Duration::from_secs(13 * 60));
        assert!(!text.contains('\n'));
        assert!(display_width(&text) < width, "{width}: {text:?}");
    }
}

#[test]
fn a_first_word_longer_than_the_line() {
    let line = LiveLine::new("a-name-of-a-rule-in-one-word", "");
    assert_eq!(shown(&line, 20), " <cyan>⠋</> a-name-of-a- ...");
}

#[test]
fn words_from_outside() {
    let line = LiveLine::new("\u{1b}[31m1 at\nwork for", "\u{202e},\u{7} 1 asks you\n")
        .note("\u{1b}]0;a title\u{7}Ctrl-C:\tleaves");
    let gap = " ".repeat(92 - 2 - 34 - 14);
    assert_eq!(
        shown(&line, 92),
        format!(" <cyan>⠋</> 1 at work for 13 min, 1 asks you{gap}<dim>Ctrl-C: leaves</>")
    );
}
