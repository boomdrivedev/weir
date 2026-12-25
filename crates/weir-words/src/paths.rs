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

/// The names in the root folder of a computer. After a mark that ordinary words
/// put before a slash too, only one of these opens a path.
const ROOTS: [&str; 10] = [
    "Users", "home", "private", "tmp", "var", "opt", "etc", "Volumes", "nix", "root",
];

/// The first path of `words` that opens at `from` or after it, where `public`
/// are the fingerprints of `words`.
pub(crate) fn open_in(words: &str, from: usize, public: &[Range<usize>]) -> Option<Open> {
    words[from..].char_indices().find_map(|(at, first)| {
        let at = from + at;
        let home = opens(words, at, first)?;
        // A hash can hold a slash, but no folder of a computer behind it.
        let hash = public.iter().any(|held| held.contains(&at)) && !opens_at_a_root(&words[at..]);
        (!hash).then(|| Open {
            // A `file:` address holds a colon of its own.
            span: at..end(words, at, if "/~".contains(first) { 1 } else { 6 }),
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
    let last = before.chars().next_back();
    let is = |marks: &str| last.is_some_and(|last| marks.contains(last));
    let marked = secrets::ends_a_mark(before);
    // The `//` of a web address stands behind a colon, and its host after it.
    let doubled = before
        .strip_suffix('/')
        .is_some_and(|before| !before.ends_with(':'));
    if first == '/' && !marked && (is("*@_-%)}]\u{2026}+") || doubled) {
        return opens_at_a_root(&words[at..]).then_some(0);
    }
    let home = first == '~' && is("*@_-%");
    if !marked && !home && (is("_-.~/*%@$") || last.is_some_and(char::is_alphanumeric)) {
        return None;
    }
    let after = &words[at + 1..];
    match first {
        '/' => {
            let rest = STAND_INS.iter().any(|held| before.ends_with(held));
            // After `<` a name alone is a closing tag's, or one that a cut
            // left without its end.
            let named = if is("<") {
                let name = after.trim_start_matches(opens_a_name);
                name.len() < after.len() && name.starts_with('/')
            } else {
                after.starts_with(opens_a_name)
            };
            (named && !rest).then_some(0)
        }
        '~' if after.starts_with('/') => Some(1),
        '~' => {
            let rest =
                after.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || "_-.".contains(c));
            let named = after.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                && rest.starts_with('/');
            named.then_some(0)
        }
        _ => words
            .as_bytes()
            .get(at..at + 6)
            .is_some_and(|held| held.eq_ignore_ascii_case(b"file:/"))
            .then_some(0),
    }
}

/// Whether a word can begin right after `before`, so that a known folder of a
/// single name there is the folder and no part of a longer path or of a web
/// address. Where that can't be told, as after a bracket, it can.
pub(crate) fn begins_after(before: &str) -> bool {
    if secrets::ends_a_mark(before) {
        return true;
    }
    if let Some(before) = before.strip_suffix('/') {
        return !before.ends_with(':');
    }
    !before.ends_with(|last: char| last.is_alphanumeric() || ".~".contains(last))
        && !STAND_INS.iter().any(|held| before.ends_with(held))
}

/// Whether `words` open with a `/`, a name of the root folder of a computer and
/// a `/` behind it. Without the second slash the name could be the beginning
/// of a longer one that a cut left.
pub(crate) fn opens_at_a_root(words: &str) -> bool {
    words.strip_prefix('/').is_some_and(|after| {
        let mut roots = ROOTS.iter();
        roots.any(|root| {
            after
                .strip_prefix(root)
                .is_some_and(|rest| rest.starts_with('/'))
        })
    })
}

/// Whether `first` can open the name of a file or a folder.
fn opens_a_name(first: char) -> bool {
    first.is_alphanumeric() || "_.-~@$%+".contains(first)
}

/// Where the path that opens at `at` ends: at white space, a quote, a bracket
/// or a mark that parts words, less the marks that end a sentence. Its first
/// `from` bytes are the path's whatever they hold.
pub(crate) fn end(words: &str, at: usize, from: usize) -> usize {
    let whole = &words[at..];
    let long = whole[from..]
        .find(|c: char| c.is_whitespace() || c.is_control() || "\"'`<>|;,:()[]{}".contains(c))
        .map_or(whole.len(), |long| from + long);
    let kept = whole[..long].trim_end_matches(['.', '!', '?']).len();
    at + kept.max(from)
}
