use proptest::prelude::*;

use super::clean::texts;
use super::{lines, tagged};
use crate::{Command, Heading, Item, Line, Look, Page, Part, State, Weight, Words};

fn any_state() -> impl Strategy<Value = State> {
    prop::sample::select(vec![
        State::Done,
        State::AtWork,
        State::Waits,
        State::Failed,
        State::Next,
    ])
}

fn any_weight() -> impl Strategy<Value = Weight> {
    prop::sample::select(vec![
        Weight::Bold,
        Weight::Plain,
        Weight::Dim,
        Weight::Command,
    ])
}

fn any_item() -> impl Strategy<Value = Item> {
    let item = prop_oneof![
        (any_state(), texts()).prop_map(|(state, title)| Item::new(state, title)),
        (any::<usize>(), texts()).prop_map(|(number, title)| Item::numbered(number, title)),
    ];
    let words = prop::collection::vec(texts(), 0..3);
    (item, texts(), words, 0usize..4, any::<bool>()).prop_map(|(item, note, words, inset, bold)| {
        let item = words
            .into_iter()
            .fold(item.note(note).inset(inset), |item, words| {
                item.words(words)
            });
        if bold {
            item.bold()
        } else {
            item
        }
    })
}

fn any_command() -> impl Strategy<Value = Command> {
    let pieces = || prop::collection::vec(texts(), 0..5);
    (
        texts(),
        pieces(),
        texts(),
        pieces(),
        any_weight(),
        0usize..12,
    )
        .prop_map(|(label, first, other, second, weight, inset)| {
            Command::new(label, first)
                .and(other, second)
                .label_weight(weight)
                .inset(inset)
        })
}

fn any_part() -> impl Strategy<Value = Part> {
    prop_oneof![
        (texts(), texts()).prop_map(|(text, note)| Heading::new(text).note(note).into()),
        any_item().prop_map(Part::from),
        (texts(), texts()).prop_map(|(time, title)| Line::title(time, title).into()),
        (texts(), any_state(), texts())
            .prop_map(|(time, state, words)| Line::state(time, state, words).into()),
        (texts(), texts()).prop_map(|(time, words)| Line::words(time, words).into()),
        any_command().prop_map(Part::from),
        (any_weight(), texts(), 0usize..4).prop_map(|(weight, text, inset)| Words::new(
            weight, text
        )
        .inset(inset)
        .into()),
    ]
}

/// A page with any text in every field of every part.
fn any_page() -> impl Strategy<Value = Page> {
    prop::collection::vec(prop::option::of(any_part()), 0..6).prop_map(|parts| {
        let mut page = Page::new();
        for part in parts {
            match part {
                Some(part) => page.push(part),
                None => page.blank(),
            }
        }
        page
    })
}

proptest! {
    #[test]
    fn only_the_looks_codes(page in any_page(), width in 20usize..=96) {
        let text = page.render(&Look::color(width));
        // A code that is none of the look's own fails here.
        tagged(&text);
        for line in text.lines() {
            let mut rest = line;
            while let Some((_, styled)) = rest.split_once('\u{1b}') {
                let (code, styled) = styled.split_once('m').expect("the end of a code");
                let (words, after) = styled.split_once("\u{1b}[0m").expect("the end of a style");
                prop_assert!(!words.contains('\u{1b}'), "a style in another: {line:?}");
                let mark = match code {
                    "[31" => Some("✗"),
                    "[32" => Some("✓"),
                    "[33" => Some("?"),
                    _ => None,
                };
                prop_assert!(mark.is_none_or(|mark| mark == words), "{line:?}");
                rest = after;
            }
        }
    }

    #[test]
    fn any_text_in_any_part(page in any_page(), width in 20usize..=96) {
        for line in lines(&page.render(&Look::plain(width))) {
            prop_assert!(!line.chars().any(char::is_control), "{line:?}");
            for mark in "\u{61c}\u{200e}\u{200f}\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\u{2028}\
                         \u{2029}\u{2066}\u{2067}\u{2068}\u{2069}".chars() {
                prop_assert!(!line.contains(mark), "{line:?}");
            }
        }
    }
}
