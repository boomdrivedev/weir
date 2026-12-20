//! The words of the cloud's heads and the read of its tree-head key.
//!
//! The domain of each signed head's origin and the word of the head key's
//! address name the family's distribution, so weir takes both from its
//! caller, as it takes the calls' first word and scheme
//! (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller,
//! weirs-code-names-no-tool-of-the-family-and-no-source). [`HeadWords`]
//! checks their form before any call.

use crate::error::CallError;

/// The two words of the cloud's heads, both its caller's: the domain of
/// each signed head's origin, `<domain>/<class>/<store id>`, and the word
/// of the head key's address, `/.well-known/<word>/tree-head-key`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadWords {
    domain: String,
    word: String,
}

impl HeadWords {
    /// Checks and keeps the two words. `domain` must not be empty and must
    /// hold no `/`, no `+`, no space and no control character, as a C2SP
    /// signed note's key name allows; `word` must be lowercase ASCII
    /// letters, digits and `-`, starting with a letter. A word that fails
    /// its check is refused, by name, before any call is made.
    pub fn new(domain: &str, word: &str) -> Result<HeadWords, CallError> {
        let domain_ok = !domain.is_empty()
            && !domain
                .chars()
                .any(|c| c == '/' || c == '+' || c.is_whitespace() || c.is_control());
        if !domain_ok {
            return Err(CallError::Given(format!(
                "`{}` is no domain of the cloud's heads: not empty, with no `/`, `+`, space or control character",
                domain.escape_debug()
            )));
        }
        let word_ok = word.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && word
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !word_ok {
            return Err(CallError::Given(format!(
                "`{}` is no word of the head key's address: lowercase letters, digits and `-`, starting with a letter",
                word.escape_debug()
            )));
        }
        Ok(HeadWords {
            domain: domain.to_string(),
            word: word.to_string(),
        })
    }

    /// The domain of each signed head's origin.
    pub fn domain(&self) -> &str {
        &self.domain
    }

    /// The word of the head key's address.
    pub fn word(&self) -> &str {
        &self.word
    }

    /// The origin of each signed head of the store `store` of the object
    /// class `class`, and the key name each is signed under:
    /// `<domain>/<class>/<store>`.
    pub fn origin(&self, class: &str, store: &str) -> String {
        format!("{}/{class}/{store}", self.domain)
    }

    /// The path of the head key's address at the cloud's origin.
    pub(crate) fn key_path(&self) -> String {
        format!("/.well-known/{}/tree-head-key", self.word)
    }
}
