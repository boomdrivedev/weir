//! The cleaning of words from outside.

use std::ops::Range;

use crate::{find, holds, name_holds_path, paths, secrets, Held};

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
    /// Folders by their absolute paths, each with its stand-in. Each is
    /// replaced wherever it stands, whatever stands before it, and the rest of
    /// a path in it is kept. One of a single name, such as `/root`, is replaced
    /// only where a word can begin before it, and a longer name that opens with
    /// it goes there too, since a cut could leave the folder of it.
    pub folders: &'a [(&'a str, Folder)],
    /// Secrets of the caller's own, whatever their form.
    pub secrets: &'a [&'a str],
}

/// Words that hold no path of the computer and no secret, by the check of their
/// form, nor does any beginning of them, so a tool can cut them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cleaned {
    /// The words.
    pub words: String,
    /// Whether they differ from the words that were given.
    pub changed: bool,
}

/// What words are, which says what counts in them.
#[derive(Clone, Copy)]
pub(crate) enum Form {
    /// Ordinary words, in which [`find`] finds nothing once they are clean.
    Words,
    /// A name out of a repository, in which a path is narrower and a mixed run
    /// is no secret.
    Name,
}

impl Form {
    /// Whether `words` hold a secret or a path of the computer.
    fn finds(self, words: &str) -> bool {
        match self {
            Form::Words => find(words).is_some(),
            Form::Name => holds(words, Held::Secret) || name_holds_path(words),
        }
    }
}

/// `words` with a stand-in for each secret and each path of the computer:
/// `<secret>`, the stand-in of each folder of `known` with the rest of its
/// path, `<home>` for `~`, and `<path>`. What `known` names goes first,
/// wherever it stands, and then what the patterns find. Words that still hold
/// one after 4 rounds give way to `<secret>` whole.
#[must_use]
pub fn clean(words: &str, known: &Known<'_>) -> Cleaned {
    cleaned(words, known, Form::Words)
}

/// `name`, a name out of a repository, cleaned as [`clean`] cleans words, but
/// of those paths alone that [`name_holds_path`] finds, and with each mixed run
/// left as it is, since a long name can look like one. What `known` names goes
/// wherever it stands, but a folder of a single name only where a word opens,
/// as [`name_holds_folder`](crate::name_holds_folder) says.
#[must_use]
pub fn clean_name(name: &str, known: &Known<'_>) -> Cleaned {
    cleaned(name, known, Form::Name)
}

fn cleaned(words: &str, known: &Known<'_>, form: Form) -> Cleaned {
    let mut own: Vec<&str> = known.secrets.to_vec();
    own.retain(|secret| !secret.is_empty());
    own.sort_by_key(|secret| std::cmp::Reverse(secret.len()));
    let mut folders: Vec<(&str, Folder)> = known
        .folders
        .iter()
        .map(|(folder, stands)| (bare(folder), *stands))
        .filter(|(folder, _)| !folder.is_empty())
        .collect();
    folders.sort_by_key(|(folder, _)| std::cmp::Reverse(folder.len()));

    let mut held = words.to_string();
    for _ in 0..=ROUNDS {
        let named = own.iter().any(|secret| held.contains(secret))
            || folders
                .iter()
                .any(|(folder, _)| places(&held, folder, form).next().is_some());
        if !named && !form.finds(&held) {
            return Cleaned {
                changed: held != words,
                words: held,
            };
        }
        for secret in &own {
            held = held.replace(secret, SECRET);
        }
        held = without_folders(&held, &folders, form);
        held = without_secrets(&held, form);
        held = without_paths(&held, form);
    }
    Cleaned {
        words: SECRET.to_string(),
        changed: words != SECRET,
    }
}

fn without_secrets(words: &str, form: Form) -> String {
    let mut spans = secrets::known_forms(words);
    if matches!(form, Form::Words) {
        spans.extend(secrets::mixed_runs(words));
    }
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

/// `words` with the stand-in of each of `folders` in its place, which come
/// longest first. A longer name beside a folder is another folder, which
/// nobody named, so `<path>` stands for its whole path.
fn without_folders(words: &str, folders: &[(&str, Folder)], form: Form) -> String {
    let mut found: Vec<(usize, bool, &str, Folder)> = Vec::new();
    for (folder, stands) in folders {
        for at in places(words, folder, form) {
            let longer = !ends_a_name(&words[at + folder.len()..]);
            found.push((at, longer, *folder, *stands));
        }
    }
    // Of the folders at one place, the longest that ends its name there.
    found.sort_by_key(|(at, longer, folder, _)| (*at, *longer, std::cmp::Reverse(folder.len())));
    let mut cleaned = String::with_capacity(words.len());
    let mut done = 0;
    for (at, longer, folder, stands) in found {
        if at < done {
            continue;
        }
        cleaned.push_str(&words[done..at]);
        if longer {
            cleaned.push_str(PATH);
            done = paths::end(words, at, folder.len());
        } else {
            cleaned.push_str(stands.stand_in());
            done = at + folder.len();
        }
    }
    cleaned.push_str(&words[done..]);
    cleaned
}

fn without_paths(words: &str, form: Form) -> String {
    // Once for the words, since a log can hold many paths.
    let public = match form {
        Form::Words => secrets::fingerprints(words),
        Form::Name => Vec::new(),
    };
    let open_in = |at| match form {
        Form::Words => paths::open_in(words, at, &public),
        Form::Name => paths::open_in_name(words, at),
    };
    let mut cleaned = String::with_capacity(words.len());
    let mut at = 0;
    while let Some(open) = open_in(at) {
        cleaned.push_str(&words[at..open.span.start]);
        let (stand_in, end) = match open.home {
            0 => (PATH, open.span.end),
            home => (Folder::Home.stand_in(), open.span.start + home),
        };
        cleaned.push_str(stand_in);
        at = end;
    }
    cleaned.push_str(&words[at..]);
    cleaned
}

/// The path of `folder` without the `/` at its end.
pub(crate) fn bare(folder: &str) -> &str {
    folder.trim_end_matches('/')
}

/// Where `folder`, the bare path of a known folder, stands in `words`: each
/// place of one of two or more names, and of one of a single name each before
/// which a word can begin in words of `form`.
pub(crate) fn places<'a>(
    words: &'a str,
    folder: &'a str,
    form: Form,
) -> impl Iterator<Item = usize> + 'a {
    let one = is_one_name(folder);
    let begins = match form {
        Form::Words => paths::begins_after,
        Form::Name => paths::opens_in_name,
    };
    words
        .match_indices(folder)
        .map(|(at, _)| at)
        .filter(move |at| !one || begins(&words[..*at]))
}

/// Whether the bare path `folder` is of a single name, right under the root.
pub(crate) fn is_one_name(folder: &str) -> bool {
    folder.matches('/').count() == 1
}

/// Whether the name of a folder goes on in `rest`, so that it is a longer one.
/// A mark behind which no letter or digit stands can be the sentence's.
pub(crate) fn goes_on(rest: &str) -> bool {
    rest.trim_start_matches(['_', '-', '.'])
        .starts_with(char::is_alphanumeric)
}

/// Whether a folder's name ends before `rest`, so that a longer name beside
/// it is another folder.
fn ends_a_name(rest: &str) -> bool {
    !rest.starts_with(|c: char| c.is_alphanumeric() || "_-.".contains(c))
}
