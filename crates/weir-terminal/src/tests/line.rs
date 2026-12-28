use super::{colored, column, lines, plain, tagged};
use crate::{Line, Look, Page, State};

#[test]
fn a_run() {
    let mut page = Page::new();
    page.push(Line::title("3:52", "It takes the present release"));
    page.push(Line::state("", State::AtWork, "an agent plans"));
    page.push(Line::words("3:55", "wrote: a fix"));
    page.push(Line::state("4:05", State::Waits, "asks you"));
    assert_eq!(
        lines(&tagged(&page.render(&Look::color(58)))),
        [
            " <dim>3:52</>  <bold>It takes the present release</>",
            "       <cyan>▶</> an agent plans",
            " <dim>3:55</>    wrote: a fix",
            " <dim>4:05</>  <yellow>?</> <bold>asks you</>",
        ]
    );
    let shown = lines(&page.render(&Look::plain(58)));
    assert_eq!(column(&shown[0], "It takes"), column(&shown[1], "at work"));
    assert_eq!(
        column(&shown[1], "an agent"),
        column(&shown[2], "wrote: a fix")
    );
    assert_eq!(column(&shown[1], "an agent"), 6 + 15);
}

#[test]
fn a_long_time() {
    assert_eq!(
        plain(Line::title("12:52", "a title"), 58),
        [" 12:52 a title"]
    );
    assert_eq!(
        colored(Line::state("12:52:07", State::Done, "landed"), 58),
        [" <dim>12:52:07</> <green>✓</> landed"]
    );
}

#[test]
fn words_that_wrap_behind_a_time() {
    let words = "wrote: fix: the local drive names no drive to anybody";
    assert_eq!(
        plain(Line::state("3:55", State::Failed, words), 58),
        [
            " 3:55  failed         wrote: fix: the local drive names",
            "                      no drive to anybody",
        ]
    );
    assert_eq!(
        colored(Line::words("3:55", words), 40),
        [
            " <dim>3:55</>    wrote: fix: the local drive",
            "         names no drive to anybody",
        ]
    );
}

#[test]
fn a_state_with_no_words() {
    for words in ["", "\u{7}"] {
        assert_eq!(
            colored(Line::state("4:02", State::Done, words), 58),
            [" <dim>4:02</>  <green>✓</> done"]
        );
    }
}
