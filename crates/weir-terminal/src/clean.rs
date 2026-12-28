use anstream::adapter::strip_str;
use textwrap::core::display_width;

/// `text` with nothing in it that steers a terminal: each code of the
/// terminal goes whole, each line's end and tab becomes a space, and each
/// other control character and each mark of text direction goes. All other
/// characters stay, the joiner that holds an emoji together among them.
pub(crate) fn clean(text: &str) -> String {
    strip_str(text)
        .to_string()
        // One line's end, not two.
        .replace("\r\n", "\n")
        .chars()
        .filter_map(|c| match c {
            '\n' | '\r' | '\t' | '\u{85}' | '\u{2028}' | '\u{2029}' => Some(' '),
            c if c.is_control() || turns_the_text(c) => None,
            c => Some(c),
        })
        .collect()
}

/// `text` cleaned, with no space at either end, or nothing where no
/// character that shows is left.
pub(crate) fn clean_words(text: &str) -> Option<String> {
    let text = clean(text);
    let words = text.trim_matches(' ');
    (!is_blank(words)).then(|| words.to_owned())
}

/// Whether `text` shows nothing.
pub(crate) fn is_blank(text: &str) -> bool {
    display_width(text.trim()) == 0
}

/// Whether `c` is one of the twelve marks of text direction.
fn turns_the_text(c: char) -> bool {
    matches!(
        c,
        '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}
