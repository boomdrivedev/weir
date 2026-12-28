//! The forms of a path of the computer: each opens a word. The wide form is
//! for ordinary words, and the narrow one for a name out of a repository, in
//! which a slash is mostly no path of a computer. Each search takes a time that
//! grows with the length of the words alone, as those of a secret do.

use std::ops::Range;

use crate::clean::STAND_INS;
use crate::secrets;

/// A path of the computer in words.
#[derive(Debug)]
pub(crate) struct Open {
    /// Where the path stands, to the end of its word, or its `~` alone where
    /// that is the reader's own home.
    pub span: Range<usize>,
    /// Whether it opens with the `~` of the reader's own home.
    pub home: bool,
}

impl Open {
    /// The path that opens `words` at `at` with `first`, where `home` is the
    /// length of the `~` of the reader's own home. The word behind such a `~`
    /// is not read here, since it can hold the next path.
    fn new(words: &str, at: usize, first: char, home: usize) -> Open {
        let end = match home {
            // A `file:` address holds a colon of its own.
            0 => end(words, at, if "/~".contains(first) { 1 } else { 6 }),
            home => at + home,
        };
        Open {
            span: at..end,
            home: home > 0,
        }
    }
}

/// The folders in the root folder of a computer. After a mark that ordinary
/// words put before a slash too, only one of these opens a path. Beside each
/// stand the folders in it that name a person or their computer, which alone
/// open a path in a name out of a repository.
const ROOTS: [(&str, &[&str]); 10] = [
    ("/Users/", &["/Users/"]),
    ("/home/", &["/home/"]),
    ("/private/", &["/private/"]),
    ("/tmp/", &["/tmp/"]),
    ("/var/", &["/var/folders/", "/var/home/"]),
    ("/opt/", &[]),
    ("/etc/", &[]),
    ("/Volumes/", &["/Volumes/"]),
    ("/nix/", &[]),
    ("/root/", &["/root/"]),
];

/// The marks after which a word begins in a name out of a repository, and
/// after which a `//` there is the root of a label.
const BEFORE_A_LABEL: &str = "\"'`\u{201c}\u{2018}([{<=,";

/// The first path that opens at `from` or after it in `name`, a name out of a
/// repository: one that opens a word with a folder of [`ROOTS`] that names a
/// person or their computer, with a home's `~`, or as a `file:` address.
pub(crate) fn open_in_name(name: &str, from: usize) -> Option<Open> {
    name[from..].char_indices().find_map(|(at, first)| {
        let at = from + at;
        let whole = &name[at..];
        let home = match first {
            '/' => names_a_computer(whole).then_some(0),
            '~' => home(&whole[1..]),
            _ => is_file_address(whole).then_some(0),
        }?;
        opens_in_name(&name[..at]).then(|| Open::new(name, at, first, home))
    })
}

/// Whether a path can open right after `before` in a name out of a repository:
/// where a word opens, or at the last slash of two or more that are neither the
/// root of a label nor the `//` of an address.
pub(crate) fn opens_in_name(before: &str) -> bool {
    if let Some(before) = before.strip_suffix('/') {
        // Behind two slashes, as in `:///`, the third is a path's own.
        return before.ends_with('/') || !(before.ends_with(':') || ends_before_a_label(before));
    }
    // What follows a stand-in is the rest of a known folder's path.
    if STAND_INS.iter().any(|held| before.ends_with(held)) {
        return false;
    }
    begins_a_label(before)
        || before.ends_with(|last: char| last.is_control() || ":;|&>-_".contains(last))
}

/// Whether a `//` right after `before` is the root of a label: where one
/// begins, or behind the name of a repository, as in `@my-repo//home/web:test`,
/// that stands there.
fn ends_before_a_label(before: &str) -> bool {
    let other =
        before.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || "@-_.~+".contains(c));
    begins_a_label(before) || (before[other.len()..].starts_with('@') && begins_a_label(other))
}

/// Whether a label can begin right after `before`.
fn begins_a_label(before: &str) -> bool {
    let last = before.chars().next_back();
    last.is_none_or(|last| last.is_whitespace() || BEFORE_A_LABEL.contains(last))
        || secrets::ends_a_mark(before)
}

/// Whether `words` open with a folder that names a person or their computer.
fn names_a_computer(words: &str) -> bool {
    let mut own = ROOTS.iter().flat_map(|(_, own)| *own);
    own.any(|own| words.starts_with(own))
}

/// The first path of `words` that opens at `from` or after it, where `public`
/// are the fingerprints of `words`.
pub(crate) fn open_in(words: &str, from: usize, public: &[Range<usize>]) -> Option<Open> {
    words[from..].char_indices().find_map(|(at, first)| {
        let at = from + at;
        let home = opens(words, at, first)?;
        // A hash can hold a slash, but no folder of a computer behind it.
        let hash = secrets::is_within(&(at..at + 1), public) && !opens_at_a_root(&words[at..]);
        (!hash).then(|| Open::new(words, at, first, home))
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
        '~' => self::home(after),
        _ => is_file_address(&words[at..]).then_some(0),
    }
}

/// The length of the `~` before `after` where it is the reader's own home, 0
/// where a user's name follows it, or none where it opens no path.
fn home(after: &str) -> Option<usize> {
    if after.starts_with('/') {
        return Some(1);
    }
    let rest = after.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || "_-.".contains(c));
    let named =
        after.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && rest.starts_with('/');
    named.then_some(0)
}

/// Whether `words` open with a `file:` address.
fn is_file_address(words: &str) -> bool {
    let held = words.as_bytes().get(..6);
    held.is_some_and(|held| held.eq_ignore_ascii_case(b"file:/"))
}

/// Whether a word can begin right after `before` in ordinary words, so that a
/// known folder of a single name there is the folder and no part of a longer
/// path or of a web address. Where that can't be told, as after a bracket, it can.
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
    ROOTS.iter().any(|(root, _)| words.starts_with(root))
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
    secrets::works(long);
    let kept = whole[..long].trim_end_matches(['.', '!', '?']).len();
    at + kept.max(from)
}
