//! The cleaning of words from outside.

use std::ops::Range;

use crate::{find, paths, secrets};

/// The stand-in of a secret.
const SECRET: &str = "<secret>";

/// The stand-in of a path of no known folder.
const PATH: &str = "<path>";

/// Each stand-in. What follows one after a `/` is the rest of a known folder's
/// path.
pub(crate) const STAND_INS: [&str; 5] = [
    Folder::Home.stand_in(),
    Folder::Place.stand_in(),
    Folder::Repository.stand_in(),
    PATH,
    SECRET,
];

/// How often the words are cleaned before the whole gives way to `<secret>`.
const ROUNDS: usize = 4;

/// The stand-in of a known folder. The three are fixed, since a free one could
/// itself be a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folder {
    /// The home of the computer's user, `<home>`.
    Home,
    /// The folder that work is done in, `<place>`.
    Place,
    /// A repository's folder, `<repository>`.
    Repository,
}

impl Folder {
    const fn stand_in(self) -> &'static str {
        match self {
            Folder::Home => "<home>",
            Folder::Place => "<place>",
            Folder::Repository => "<repository>",
        }
    }
}

/// What a caller knows of the words that it cleans.
#[derive(Clone, Copy, Debug, Default)]
pub struct Known<'a> {
    /// Folders by their absolute paths, each with its stand-in. The rest of a
    /// path in one is kept.
    pub folders: &'a [(&'a str, Folder)],
    /// Secrets of the caller's own, whatever their form.
    pub secrets: &'a [&'a str],
}

/// Words that hold no path of the computer and no secret, nor does any
/// beginning of them, so a tool can cut them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cleaned {
    /// The words.
    pub words: String,
    /// Whether they differ from the words that were given.
    pub changed: bool,
}

/// `words` with a stand-in for each secret and each path of the computer:
/// `<secret>`, the stand-in of each folder of `known` with the rest of its
/// path, `<home>` for `~`, and `<path>`. Words that still hold one after 4
/// rounds give way to `<secret>` whole.
#[must_use]
pub fn clean(words: &str, known: &Known<'_>) -> Cleaned {
    let mut own: Vec<&str> = known.secrets.to_vec();
    own.retain(|secret| !secret.is_empty());
    own.sort_by_key(|secret| std::cmp::Reverse(secret.len()));
    let mut folders: Vec<(&str, Folder)> = known
        .folders
        .iter()
        .map(|(folder, stands)| (folder.trim_end_matches('/'), *stands))
        .filter(|(folder, _)| !folder.is_empty())
        .collect();
    folders.sort_by_key(|(folder, _)| std::cmp::Reverse(folder.len()));

    let mut held = words.to_string();
    for _ in 0..=ROUNDS {
        if find(&held).is_none() && !own.iter().any(|secret| held.contains(secret)) {
            return Cleaned {
                changed: held != words,
                words: held,
            };
        }
        for secret in &own {
            held = held.replace(secret, SECRET);
        }
        held = without_secrets(&held);
        held = without_paths(&held, &folders);
    }
    Cleaned {
        words: SECRET.to_string(),
        changed: words != SECRET,
    }
}

fn without_secrets(words: &str) -> String {
    let mut spans = secrets::known_forms(words);
    spans.extend(secrets::mixed_runs(words));
    spans.sort_by_key(|span| (span.start, span.end));
    let mut joined: Vec<Range<usize>> = Vec::new();
    for span in spans {
        match joined.last_mut() {
            Some(last) if span.start <= last.end => last.end = last.end.max(span.end),
            _ => joined.push(span),
        }
    }
    let mut cleaned = String::with_capacity(words.len());
    let mut at = 0;
    for span in joined {
        cleaned.push_str(&words[at..span.start]);
        cleaned.push_str(SECRET);
        at = span.end;
    }
    cleaned.push_str(&words[at..]);
    cleaned
}

fn without_paths(words: &str, folders: &[(&str, Folder)]) -> String {
    let mut cleaned = String::with_capacity(words.len());
    let mut at = 0;
    while let Some(open) = paths::open_in(words, at) {
        cleaned.push_str(&words[at..open.span.start]);
        let path = &words[open.span.start..];
        let folder = folders
            .iter()
            .find(|(folder, _)| path.strip_prefix(folder).is_some_and(ends_a_name));
        let (stand_in, long) = match folder {
            Some((folder, stands)) => (stands.stand_in(), folder.len()),
            None if open.home > 0 => (Folder::Home.stand_in(), open.home),
            None => (PATH, open.span.len()),
        };
        cleaned.push_str(stand_in);
        at = open.span.start + long;
    }
    cleaned.push_str(&words[at..]);
    cleaned
}

/// Whether a folder's name ends before `rest`, so that a longer name beside
/// it is another folder.
fn ends_a_name(rest: &str) -> bool {
    !rest.starts_with(|c: char| c.is_alphanumeric() || "_-.".contains(c))
}
