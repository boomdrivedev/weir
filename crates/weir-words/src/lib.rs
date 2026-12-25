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
#![deny(missing_docs)]

mod clean;
mod paths;
mod secrets;

pub use clean::{clean, Cleaned, Folder, Known};

#[cfg(test)]
mod tests;

/// What words hold that no event may repeat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// A secret by its form: an issuer's token, a private key, a JSON web
    /// token or a bearer token.
    Secret,
    /// 32 or more letters, digits, `_` and `-` with upper case, lower case and
    /// a digit among them. It is the one form of secret that an identifier,
    /// such as a digest in base64, can look like.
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
        Held::Path => paths::open_in(words, 0).is_some(),
    }
}
