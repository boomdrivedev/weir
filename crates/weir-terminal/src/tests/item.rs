use super::{colored, column, lines, page, plain, tagged};
use crate::{Item, Look, Page, State};

const STATES: [State; 5] = [
    State::Done,
    State::AtWork,
    State::Waits,
    State::Failed,
    State::Next,
];

/// A list with an item in each state, each with a note.
fn list() -> Page {
    let mut page = Page::new();
    for state in STATES {
        page.push(Item::new(state, "a title").note("a note").inset(2));
    }
    page
}

#[test]
fn the_five_marks() {
    let marks = STATES.map(|state| colored(Item::new(state, "a title").bold(), 58).concat());
    assert_eq!(
        marks,
        [
            " <green>✓</> <dim>a title</>",
            " <cyan>▶</> <bold>a title</>",
            " <yellow>?</> <bold>a title</>",
            " <red>✗</> <bold>a title</>",
            " <dim>·</> <bold>a title</>",
        ]
    );
}

#[test]
fn empty_words() {
    for title in ["", "\u{7}", " \n", "\u{200b}"] {
        let item = Item::new(State::Failed, title);
        assert_eq!(colored(item.clone(), 58), [" <red>✗</> failed"]);
        assert_eq!(plain(item, 58), [" failed         failed"]);
    }
    for (state, word) in
        STATES
            .into_iter()
            .zip(["done", "at work", "waits for you", "failed", "next"])
    {
        assert!(colored(Item::new(state, ""), 58)[0].contains(word));
    }
}

#[test]
fn the_weights_of_a_list() {
    let gap = " ".repeat(92 - 2 - 4 - "a title".len() - "a note".len());
    assert_eq!(
        lines(&tagged(&list().render(&Look::color(92)))),
        [
            format!("   <green>✓</> <dim>a title</>{gap}<dim>a note</>"),
            format!("   <cyan>▶</> a title{gap}<dim>a note</>"),
            format!("   <yellow>?</> a title{gap}<bold>a note</>"),
            format!("   <red>✗</> a title{gap}<bold>a note</>"),
            format!("   <dim>·</> a title{gap}<dim>a note</>"),
        ]
    );
}

#[test]
fn a_title_that_wraps() {
    let title = "A title that is longer than the line, so that it goes on under itself and never \
                 under the note";
    let item = Item::numbered(1, title).note("change, 2 points");
    let shown = plain(item.clone(), 92);
    assert_eq!(
        shown,
        [
            " 1  A title that is longer than the line, so that it goes on under itself  \
             change, 2 points",
            "    and never under the note",
        ]
    );
    assert_eq!(shown[0].len(), 91);
    let shown = colored(item, 92);
    assert!(shown[0].starts_with(" <cyan>1</>  <bold>A title"));
    assert!(shown[0].ends_with("<dim>change, 2 points</>"));
    assert_eq!(shown[1], "    <bold>and never under the note</>");
}

#[test]
fn either_side_of_70_columns() {
    let item = Item::new(State::AtWork, "a title").note("a note").inset(2);
    assert_eq!(
        colored(item.clone(), 69),
        ["   <cyan>▶</> a title", "     <dim>a note</>"]
    );
    let wide = plain(item, 70);
    assert_eq!(wide.len(), 1);
    assert_eq!(wide[0].len(), 69);
    assert!(wide[0].ends_with("a note"));
}

#[test]
fn a_note_longer_than_half_of_the_line() {
    // Half of a line of 90 columns is 45.
    let item = |note: usize| Item::numbered(1, "a title").note("n".repeat(note));
    assert_eq!(plain(item(45), 92).len(), 1);
    assert_eq!(
        plain(item(46), 92),
        [" 1  a title".to_owned(), format!("    {}", "n".repeat(46))]
    );
}

#[test]
fn a_word_that_would_run_under_the_note() {
    let word = "a-name-of-a-rule-".repeat(5);
    assert_eq!(
        plain(
            Item::numbered(1, format!("the rule {word}")).note("a note"),
            92
        ),
        [
            " 1  the rule".to_owned(),
            format!("    {word}"),
            "    a note".to_owned()
        ]
    );
}

#[test]
fn a_number_of_three_digits() {
    let shown = |number| {
        let item = Item::numbered(number, "a title").words("words under it");
        page(item).render(&Look::plain(58))
    };
    assert_eq!(shown(7), " 7  a title\n    words under it\n");
    assert_eq!(shown(42), " 42 a title\n    words under it\n");
    assert_eq!(shown(100), " 100 a title\n     words under it\n");
}

#[test]
fn a_list_for_a_script() {
    let shown = lines(&list().render(&Look::plain(96)));
    for (line, word) in shown
        .iter()
        .zip(["done", "at work", "waits for you", "failed", "next"])
    {
        assert!(line.starts_with(&format!("   {word}  ")), "{line:?}");
        assert_eq!(column(line, "a title"), 2 + 15);
        assert!(line.ends_with("a note"));
        assert!(!line.contains(['✓', '▶', '?', '✗', '·']));
    }
    assert_eq!(shown.len(), 5);
}
