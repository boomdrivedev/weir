use proptest::prelude::*;

use super::plain;
use crate::clean::clean;
use crate::{Item, State};

#[test]
fn words_that_would_steer_the_terminal() {
    let title =
        "\u{1b}[31mred\u{1b}[0m,\u{1b}]0;a title of the window\u{7} one\nline,\ta\u{7} tab \
                 and\r\na \u{202e}turn\u{9b}";
    assert_eq!(clean(title), "red, one line, a tab and a turn");
    assert_eq!(
        plain(Item::new(State::Next, title), 92),
        [" next           red, one line, a tab and a turn"]
    );
}

#[test]
fn each_mark_of_direction() {
    let marks = [
        '\u{61c}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}',
        '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
    ];
    for mark in marks {
        assert_eq!(clean(&format!("a{mark}b")), "ab", "{mark:?}");
    }
}

#[test]
fn a_code_with_no_end() {
    assert_eq!(clean("before\u{1b}]0;never closed"), "before");
    assert_eq!(clean("before\u{1b}[31"), "before");
    assert_eq!(clean("before\u{1b}"), "before");
}

#[test]
fn each_end_of_a_line_is_one_space() {
    for end in ["\n", "\r\n", "\r", "\u{85}", "\u{2028}", "\u{2029}"] {
        assert_eq!(clean(&format!("a{end}b")), "a b", "{end:?}");
    }
}

#[test]
fn other_characters_stay() {
    let text = "Crème brûlée, e\u{301}, 漢字, 👩\u{200d}🚀 \\ \"quoted\" <name>";
    assert_eq!(clean(text), text);
}

/// Characters among which those that steer a terminal are common.
pub(super) fn texts() -> impl Strategy<Value = String> {
    let part = prop_oneof![
        4 => any::<char>().prop_map(String::from),
        4 => "[a-z]{1,9}",
        2 => Just(" ".to_owned()),
        1 => proptest::char::range('\u{0}', '\u{9f}').prop_map(String::from),
        1 => proptest::char::range('\u{200b}', '\u{206f}').prop_map(String::from),
        1 => prop::sample::select(vec![
            "\u{1b}[", "\u{1b}]0;", "\u{1b}[31m", "\u{1b}[2J", "\u{1b}P", "\u{1b}\\", "\u{9b}2J",
        ])
        .prop_map(str::to_owned),
    ];
    prop::collection::vec(part, 0..12).prop_map(|parts| parts.concat())
}

proptest! {
    #[test]
    fn any_text(text in texts()) {
        let cleaned = clean(&text);
        prop_assert!(!cleaned.chars().any(char::is_control), "{cleaned:?}");
        for mark in "\u{61c}\u{200e}\u{200f}\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\u{2028}\
                     \u{2029}\u{2066}\u{2067}\u{2068}\u{2069}".chars() {
            prop_assert!(!cleaned.contains(mark), "{cleaned:?}");
        }
        prop_assert_eq!(clean(&cleaned), cleaned);
    }

    #[test]
    fn any_text_with_nothing_to_clean_stays(text in "[^\\p{C}\\p{Zl}\\p{Zp}]*") {
        prop_assert_eq!(clean(&text), text);
    }
}
