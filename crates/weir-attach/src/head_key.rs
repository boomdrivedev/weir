//! The words of the cloud's heads and the read of its tree-head key.
//!
//! The domain of each signed head's origin and the word of the head key's
//! address name the family's distribution, so weir takes both from its
//! caller, as it takes the calls' first word and scheme
//! (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller,
//! weirs-code-names-no-tool-of-the-family-and-no-source). [`HeadWords`]
//! checks their form before any call.
//!
//! [`tree_head_key`] reads the cloud's one tree-head key at
//! `<origin>/.well-known/<word>/tree-head-key`, at the origin that the host
//! syncs with, so over the connection the host syncs by, with no
//! credential. Its answer is one line, the base64 of the byte 1 and the
//! key's 32 bytes, which [`weir_tree::HeadKey::served`] reads. The read
//! is async on its caller's tokio runtime, each try within the family's
//! limit and its caller's halt, and it tries again under the sync token
//! call's policy after a busy answer and a try that reached no cloud
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
//! every-call-to-a-remote-runs-under-one-retry-policy). Any other status
//! ends it at once, naming the status. weir keeps nothing of the key past
//! the call (no-crate-keeps-state-or-outlives-its-call).

use std::time::Duration;

use weir_bounded::{Halt, TRY_FOR};
use weir_tree::HeadKey;

use crate::calls::{fetched, fetched_status, Answered, Fetch};
use crate::error::{Call, CallError, Failure};
use crate::origin::Origin;
use crate::policy::Policy;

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

/// The cloud's tree-head key, read at `origin`, the cloud's origin that the
/// host syncs with, at the address that `words` gives, with no credential.
/// A 200 answer of type `text/plain` whose body is one line, with or
/// without its newline, gives the key that the line writes; any other 200
/// fails as unreadable, naming why. The read tries again under the sync
/// token call's policy, and ends at `halt`.
pub async fn tree_head_key(
    origin: &Origin,
    words: &HeadWords,
    halt: &Halt,
) -> Result<HeadKey, CallError> {
    tree_head_key_within(origin, words, halt, TRY_FOR, &Policy::default()).await
}

/// [`tree_head_key`] with each try's timeout set to `limit` and its policy
/// `policy`, so a test can use shorter ones.
pub(crate) async fn tree_head_key_within(
    origin: &Origin,
    words: &HeadWords,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<HeadKey, CallError> {
    let fetch = Fetch::new(Call::TreeHeadKey, origin, &words.key_path(), None, limit)?;
    fetched(fetch, key_of_answer, halt, Some(policy)).await
}

/// The key in a try's answer: a 200 of type `text/plain` whose body is one
/// line, the base64 of the byte 1 and the key's 32 bytes.
fn key_of_answer(answered: &Answered) -> Result<HeadKey, Failure> {
    fetched_status(answered)?;
    let unreadable = |why: String| Failure::Unreadable(why);
    let kind = answered.content_type().unwrap_or_default();
    let essence = kind.split(';').next().unwrap_or_default().trim();
    if !essence.eq_ignore_ascii_case("text/plain") {
        return Err(unreadable(if kind.is_empty() {
            "its 200 answer has no type, and the key is text/plain".into()
        } else {
            format!("its 200 answer is of the type {kind}, and the key is text/plain")
        }));
    }
    let text = std::str::from_utf8(answered.bytes())
        .map_err(|_| unreadable("its 200 answer is not UTF-8 text".into()))?;
    let line = text.strip_suffix('\n').unwrap_or(text);
    if line.contains(['\n', '\r']) {
        return Err(unreadable(
            "its 200 answer holds more than one line, and the key is one".into(),
        ));
    }
    HeadKey::served(line).map_err(unreadable)
}
