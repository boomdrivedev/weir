use proptest::prelude::*;
use textwrap::core::display_width;

use super::{colored, column, page, plain};
use crate::{Item, Look, State, Weight, Words};

#[test]
fn the_codes_of_each_state_and_weight() {
    let states = [
        (State::Done, "\u{1b}[32m", "✓", "done"),
        (State::AtWork, "\u{1b}[36m", "▶", "at work"),
        (State::Waits, "\u{1b}[33m", "?", "waits for you"),
        (State::Failed, "\u{1b}[31m", "✗", "failed"),
        (State::Next, "\u{1b}[2m", "·", "next"),
    ];
    for (state, code, mark, word) in states {
        assert_eq!(state.style().render().to_string(), code, "{state:?}");
        assert_eq!((state.mark(), state.word()), (mark, word));
    }
    let weights = [
        (Weight::Bold, " \u{1b}[1mwords\u{1b}[0m\n"),
        (Weight::Plain, " words\n"),
        (Weight::Dim, " \u{1b}[2mwords\u{1b}[0m\n"),
        (Weight::Command, " \u{1b}[36mwords\u{1b}[0m\n"),
    ];
    for (weight, text) in weights {
        let page = page(Words::new(weight, "words"));
        assert_eq!(page.render(&Look::color(92)), text, "{weight:?}");
        assert_eq!(page.render(&Look::plain(92)), " words\n");
    }
}

#[test]
fn a_name_with_hyphens() {
    let item = Item::numbered(4, "One command")
        .words("rules: a-kind-declares-the-one-input-it-takes, a-chore-may-stand-with-no-branch");
    let lines = plain(item, 58);
    assert_eq!(
        lines[1..],
        [
            "    rules: a-kind-declares-the-one-input-it-takes,",
            "    a-chore-may-stand-with-no-branch",
        ]
    );
    assert_eq!(column(&lines[0], "One"), column(&lines[2], "a-chore"));
}

#[test]
fn a_word_longer_than_the_line() {
    let long = "a-name-of-more-letters-than-the-line-holds";
    assert_eq!(
        plain(Words::new(Weight::Plain, format!("see {long} there")), 30),
        [" see".to_owned(), format!(" {long}"), " there".to_owned()]
    );
}

#[test]
fn a_wide_letter() {
    // Each letter takes two columns, so four of the words fill 18 with the
    // spaces between them, and a fifth does not fit.
    assert_eq!(
        plain(Words::new(Weight::Plain, "漢字 漢字 漢字 漢字 漢字"), 21),
        [" 漢字 漢字 漢字 漢字", " 漢字"]
    );
}

#[test]
fn a_style_ends_on_its_line() {
    assert_eq!(
        colored(Words::new(Weight::Dim, "words that go on and on"), 20),
        [" <dim>words that go on</>", " <dim>and on</>"]
    );
}

proptest! {
    #[test]
    fn any_words(
        words in prop::collection::vec("[a-z漢\\-]{1,30}", 1..20),
        width in 20usize..=96,
        inset in 0usize..6,
    ) {
        let text = words.join(" ");
        let lines = plain(Words::new(Weight::Plain, &text).inset(inset), width);
        for line in &lines {
            let shown = line.trim_start();
            prop_assert_eq!(line.len() - shown.len(), inset + 1);
            prop_assert!(display_width(line) < width || !shown.contains(' '), "{line:?}");
        }
        let read: Vec<&str> = lines.iter().flat_map(|line| line.split_whitespace()).collect();
        prop_assert_eq!(read, words);
    }
}
