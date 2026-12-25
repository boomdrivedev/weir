//! The forms of a path of the computer: each opens a word.

use std::ops::Range;

use crate::clean::STAND_INS;
use crate::secrets;

/// A path of the computer in words.
#[derive(Debug)]
pub(crate) struct Open {
    /// Where the path stands, to the end of its word.
    pub span: Range<usize>,
    /// The length of the `~` that opens it, where it is of the reader's own
    /// home.
    pub home: usize,
}

/// The first path of `words` that opens at `from` or after it.
pub(crate) fn open_in(words: &str, from: usize) -> Option<Open> {
    let public = secrets::fingerprints(words);
    words[from..].char_indices().find_map(|(at, first)| {
        let at = from + at;
        let home = opens(words, at, first)?;
        (!public.iter().any(|held| held.contains(&at))).then(|| Open {
            span: at..end(words, at),
            home,
        })
    })
}

/// Whether a path opens at `at`, where `first` stands, and the length of its
/// `~` where that is the reader's home.
fn opens(words: &str, at: usize, first: char) -> Option<usize> {
    if !['/', '~', 'f', 'F'].contains(&first) {
        return None;
    }
    let before = &words[..at];
    if before
        .chars()
        .next_back()
        .is_some_and(|last| last.is_alphanumeric() || "_-.~/*%@$".contains(last))
    {
        return None;
    }
    let after = &words[at + 1..];
    match first {
        '/' => {
            let named = after.chars().next().is_some_and(opens_a_name);
            let rest = STAND_INS.iter().any(|held| before.ends_with(held));
            (named && !rest).then_some(0)
        }
        '~' if after.starts_with('/') => Some(1),
        '~' => {
            let user = after.split('/').next().unwrap_or_default();
            let named = user.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                && user
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))
                && user.len() < after.len();
            named.then_some(0)
        }
        _ => words
            .as_bytes()
            .get(at..at + 6)
            .is_some_and(|held| held.eq_ignore_ascii_case(b"file:/"))
            .then_some(0),
    }
}

/// Whether `first` can open the name of a file or a folder.
fn opens_a_name(first: char) -> bool {
    first.is_alphanumeric() || "_.-~@$%+".contains(first)
}

/// Where the path that opens at `at` ends: at white space, a quote, a bracket
/// or a mark that parts words, less the marks that end a sentence.
fn end(words: &str, at: usize) -> usize {
    let whole = &words[at..];
    // A `file:` address holds a colon of its own.
    let from = if whole.starts_with(['/', '~']) { 1 } else { 6 };
    let long = whole[from..]
        .find(|c: char| c.is_whitespace() || c.is_control() || "\"'`<>|;,:()[]{}".contains(c))
        .map_or(whole.len(), |long| from + long);
    let kept = whole[..long].trim_end_matches(['.', '!', '?']).len();
    at + kept.max(from)
}
