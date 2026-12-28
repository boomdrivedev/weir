//! The one set of patterns that finds a path of the computer and a secret in
//! words ([`find`]), and the cleaning of words that come from outside by the
//! same set ([`clean`]), so that what a tool cleans always passes the check of
//! its events (a-pattern-lives-in-code-that-agents-call,
//! no-tool-repeats-a-secret-or-a-private-name,
//! a-rule-two-tools-apply-has-one-owner).
//!
//! A tool's deciding function cleans words before it makes an event, so the
//! crate has no dependency
//! (decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database). It
//! reads no file and no variable, and keeps nothing: a caller that knows a
//! folder or a secret hands it over in [`Known`].
//!
//! A name out of a repository, such as a check's or a file's, has a narrower
//! form of path ([`name_holds_path`]) and a cleaning by it ([`clean_name`]).
#![deny(missing_docs)]

mod clean;
mod paths;
mod secrets;

use std::fmt;
use std::ops::Range;

use clean::Form;

pub use clean::{clean, clean_name, Cleaned, Folder, Known};

#[cfg(test)]
mod tests;

/// What words hold that no event may repeat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// A secret by its form: an issuer's token, a private key, a JSON web
    /// token or a bearer token. An issuer's token and a JSON web token count
    /// inside a run too, behind a `-` or a `_`, in names and in words alike. A
    /// time such as `20261119T101000Z` between two of those counts for no part
    /// of an issuer's token.
    Secret,
    /// 32 or more letters, digits, `_` and `-` with upper case, lower case and
    /// a digit among them. An identifier, such as a digest in base64, can look
    /// like one. The capitals of a time such as `20261119T101000Z` do not count,
    /// so a name of small letters that ends in a time is none.
    MixedRun,
    /// A path of the computer.
    Path,
}

/// The first of [`Held`], in its order, that `words` hold, or none.
#[must_use]
pub fn find(words: &str) -> Option<Held> {
    [Held::Secret, Held::MixedRun, Held::Path]
        .into_iter()
        .find(|held| holds(words, *held))
}

/// Whether `words` hold `held`, whatever else they hold, for a field in which
/// a tool allows one of the others.
#[must_use]
pub fn holds(words: &str, held: Held) -> bool {
    match held {
        Held::Secret => !secrets::known_forms(words).is_empty(),
        Held::MixedRun => !secrets::mixed_runs(words).is_empty(),
        Held::Path => paths::open_in(words, 0, &secrets::fingerprints(words)).is_some(),
    }
}

/// The line of `words` on which the first `held` opens, counted from 1, or none
/// where they hold none. A line ends at a line feed. A refusal can name the line
/// to whoever wrote the words, since a number repeats no part of them
/// (no-tool-repeats-a-secret-or-a-private-name).
#[must_use]
pub fn line_of(words: &str, held: Held) -> Option<usize> {
    // The known forms are found one form after another, not by their place.
    let opens = match held {
        Held::Secret => first(secrets::known_forms(words)),
        Held::MixedRun => first(secrets::mixed_runs(words)),
        Held::Path => {
            paths::open_in(words, 0, &secrets::fingerprints(words)).map(|path| path.span.start)
        }
    }?;
    Some(line_at(words, opens))
}

/// Where the first of `found` opens.
fn first(found: Vec<Range<usize>>) -> Option<usize> {
    found.into_iter().map(|held| held.start).min()
}

/// The line of `words` that holds the byte `at`, counted from 1.
fn line_at(words: &str, at: usize) -> usize {
    1 + words[..at].matches('\n').count()
}

/// The form of a secret, whose text says it in plain words. A refusal can name
/// the form to whoever wrote the words, so that they know what to change, since
/// it repeats no part of them (no-tool-repeats-a-secret-or-a-private-name).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecretForm {
    /// A private key's block. [`Held::Secret`] counts it.
    PrivateKey,
    /// A token that a known opening tells: an issuer's prefix, that of a JSON
    /// web token, or `bearer`. [`Held::Secret`] counts it.
    Token,
    /// A mixed run, [`Held::MixedRun`].
    MixedRun,
}

impl fmt::Display for SecretForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SecretForm::PrivateKey => "a private key",
            SecretForm::Token => "a token with a known opening",
            SecretForm::MixedRun => "a long run of mixed characters",
        })
    }
}

/// The first line of `words` on which a secret of one of `forms` opens, counted
/// as [`line_of`] counts it, with the secret's form, or none where they hold
/// none. Of more than one form on that line it gives the first in the order of
/// [`SecretForm`], so a token inside a mixed run is a token.
#[must_use]
pub fn first_secret(words: &str, forms: &[SecretForm]) -> Option<(usize, SecretForm)> {
    first_of(words, forms, |_| true)
}

/// The first line of `words`, which somebody wrote for others, on which a secret
/// of any form opens, and its form, as [`first_secret`] gives them. Such words
/// name branches and files, so a mixed run passes here where each of its parts
/// between `-` and `_` is one of these:
///
/// - letters all small, all capitals, or up to three words that each begin with
///   a capital and go on small, the first of which can be small whole;
/// - digits alone, fewer than 16;
/// - digits with letters of one case, fewer than 16 in all;
/// - a time such as `20261119T101000Z`.
///
/// A key parted by hyphens has a part of another shape. A known form of secret
/// is found whatever its parts are. [`INSTEAD_OF_A_MIXED_RUN`] says what to
/// write in place of a run that is found.
#[must_use]
pub fn first_secret_in_written(words: &str) -> Option<(usize, SecretForm)> {
    let forms = [
        SecretForm::PrivateKey,
        SecretForm::Token,
        SecretForm::MixedRun,
    ];
    first_of(words, &forms, |run| !secrets::is_plain_name(run))
}

/// What a refusal can tell whoever wrote words for others to write in place of a
/// mixed run: a document's title for its link, and a digest with its label.
pub const INSTEAD_OF_A_MIXED_RUN: &str = secrets::INSTEAD;

/// What [`first_secret`] gives, where only those mixed runs count that `counts`
/// takes.
fn first_of(
    words: &str,
    forms: &[SecretForm],
    counts: impl Fn(&str) -> bool,
) -> Option<(usize, SecretForm)> {
    let lines = forms.iter().filter_map(|form| {
        let opens = first(match form {
            SecretForm::PrivateKey => secrets::private_keys(words),
            SecretForm::Token => secrets::tokens(words),
            SecretForm::MixedRun => {
                let mut runs = secrets::mixed_runs(words);
                runs.retain(|run| counts(&words[run.clone()]));
                runs
            }
        })?;
        Some((line_at(words, opens), *form))
    });
    lines.min()
}

/// Whether `words` hold `folder`, a folder's absolute path. One of two or more
/// names counts wherever it stands in them and whatever stands before it. One
/// of a single name, such as `/root`, counts only as a whole, since a part of
/// an ordinary name can look like it: where a word can begin before it and its
/// name ends behind it, so not in `fix/root-cause`. An empty path or `/` alone
/// is in no words.
#[must_use]
pub fn holds_folder(words: &str, folder: &str) -> bool {
    folder_in(words, folder, Form::Words)
}

/// Whether `name`, a name out of a repository, holds `folder`, as
/// [`holds_folder`] says of words. But one of a single name counts only where
/// [`name_holds_path`] lets a path open, so `/root` not in `//root/x:test`.
#[must_use]
pub fn name_holds_folder(name: &str, folder: &str) -> bool {
    folder_in(name, folder, Form::Name)
}

fn folder_in(words: &str, folder: &str, form: Form) -> bool {
    let folder = clean::bare(folder);
    if folder.is_empty() {
        return false;
    }
    let one = clean::is_one_name(folder);
    let ends = |at: usize| !clean::goes_on(&words[at + folder.len()..]);
    clean::places(words, folder, form).any(|at| !one || ends(at))
}

/// Whether `name`, a name out of a repository, holds a path of the computer.
/// Such a name, as of a check, a task, a step, a test, a branch or a file in
/// the repository, comes from a tree that every computer shares, so a slash in
/// it is mostly no path: `//home/web:test`, `rootfs/etc/passwd`,
/// `GET /api/users`. A path counts here only where it opens a word and begins
/// with `/Users/`, `/home/`, `/var/home/`, `/root/`, `/private/`,
/// `/var/folders/`, `/tmp/`, `/Volumes/`, `~/`, `~` and a user's name, or
/// `file:/`. A word opens at the start and after white space, a control
/// character, a quote, an opening bracket, `=`, `:`, `,`, `;`, `|`, `&`, `>`,
/// `-`, `_`, a line's end or a tab as an escape writes it (`\n`, `\r`, `\t`)
/// and a terminal's code, such as one for a colour.
///
/// A `//` is the root of a label, and no path, at the start, after white space,
/// a quote, an opening bracket, `=`, `,`, such an escape or such a code, and
/// behind the name of a repository that stands there and begins with `@`.
/// Behind any other word, and in `:///`, a path opens at the last slash, and
/// in `://` none does. A caller looks for a folder that it knows with
/// [`name_holds_folder`].
#[must_use]
pub fn name_holds_path(name: &str) -> bool {
    paths::open_in_name(name, 0).is_some()
}

/// Whether `word` opens with a folder of a computer's root, such as `/etc/`,
/// so that it is a path though it could be base64 by its characters.
#[must_use]
pub fn opens_at_a_root(word: &str) -> bool {
    paths::opens_at_a_root(word)
}

/// The JSON Pointer `at` as a refusal can show it: it ends before the first
/// part in which [`find`] finds anything or that holds one of `folders`, those
/// that the caller knows ([`holds_folder`]), so that the object that holds such
/// a key stands for all within it.
#[must_use]
pub fn shown_place<'a, F: AsRef<str>>(at: &'a str, folders: &[F]) -> &'a str {
    let mut end = 0;
    for part in at.split('/').skip(1) {
        let key = part.replace("~1", "/").replace("~0", "~");
        let mut folders = folders.iter();
        if find(&key).is_some() || folders.any(|folder| holds_folder(&key, folder.as_ref())) {
            break;
        }
        end += 1 + part.len();
    }
    &at[..end]
}
