//! The statement a host's key signs for a call: its context, and the
//! header that carries it (host-calls).
//!
//! A context is `<word>.v1 <name>`, then each field after a NUL byte. The
//! word and the header's scheme are the caller's, a fixed part of host
//! calls version 1, so weir names no tool
//! (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).
//! The time is the caller's, in whole Unix seconds: the crate reads no
//! clock.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};

use crate::error::{Call, CallError};
use crate::key::HostKey;

/// The calls' first word and the header's scheme, which the caller gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    word: String,
    scheme: String,
}

impl Words {
    /// The words `word`, lowercase letters and digits starting with a
    /// letter, and `scheme`, letters and digits starting with a letter,
    /// each refused, naming it, before any call.
    pub fn new(word: &str, scheme: &str) -> Result<Words, CallError> {
        let starts = |text: &str| text.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
        let word_ok = starts(word)
            && word
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        if !word_ok {
            return Err(CallError::Given(format!(
                "`{}` is no word of the calls: lowercase letters and digits, starting with a letter",
                word.escape_debug()
            )));
        }
        if !(starts(scheme) && scheme.chars().all(|c| c.is_ascii_alphanumeric())) {
            return Err(CallError::Given(format!(
                "`{}` is no scheme of the calls: letters and digits, starting with a letter",
                scheme.escape_debug()
            )));
        }
        Ok(Words {
            word: word.to_string(),
            scheme: scheme.to_string(),
        })
    }

    /// The statement's first word.
    pub fn word(&self) -> &str {
        &self.word
    }

    /// The header's scheme.
    pub fn scheme(&self) -> &str {
        &self.scheme
    }
}

/// The bytes of a context: `<word>.v1 <name>`, then each field after a NUL
/// byte.
pub(crate) fn context(words: &Words, name: &str, fields: &[&[u8]]) -> Vec<u8> {
    let mut bytes = format!("{}.v1 {name}", words.word).into_bytes();
    for field in fields {
        bytes.push(0);
        bytes.extend_from_slice(field);
    }
    bytes
}

/// 16 fresh bytes of the operating system's random source, for one
/// statement's nonce.
pub(crate) fn fresh_nonce() -> Result<[u8; 16], CallError> {
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).map_err(|error| {
        CallError::Given(format!(
            "the operating system's random source gave no nonce for a statement: {error}"
        ))
    })?;
    Ok(nonce)
}

/// Refuses a store id or a repository that is empty or holds a NUL byte,
/// naming it, so that no field of a context can end early.
pub(crate) fn field(what: &str, value: &str) -> Result<(), CallError> {
    if value.is_empty() {
        return Err(CallError::Given(format!(
            "the {what} is empty, and nothing was sent"
        )));
    }
    if value.contains('\0') {
        return Err(CallError::Given(format!(
            "the {what} `{}` holds a NUL byte, and nothing was sent",
            value.escape_debug()
        )));
    }
    Ok(())
}

/// The name of the connect's context, the upgrade of the host's socket,
/// which weir signs and never tries, so no [`Call`] names it.
pub(crate) const CONNECT: &str = "connect";

/// The `Authorization` header of a statement at `origin` under the
/// context named `name`: `<scheme> <key>.<time>.<nonce>.<signature>`, each
/// byte field in base64url with no padding, the signature the key's over
/// the context of the origin, the key, the time, the nonce and the fields
/// `after` the nonce: an ask's one field, and none for the connect.
pub(crate) fn header(
    words: &Words,
    key: &HostKey,
    origin: &str,
    time: i64,
    nonce: &[u8; 16],
    name: &str,
    after: &[&[u8]],
) -> String {
    let public = key.public();
    let time = time.to_string();
    let mut fields: Vec<&[u8]> = vec![origin.as_bytes(), &public, time.as_bytes(), nonce];
    fields.extend_from_slice(after);
    let signature = key.sign(&context(words, name, &fields));
    format!(
        "{} {}.{time}.{}.{}",
        words.scheme,
        URL_SAFE_NO_PAD.encode(public),
        URL_SAFE_NO_PAD.encode(nonce),
        URL_SAFE_NO_PAD.encode(signature)
    )
}

/// The header of an ask for `ask` at `origin` at `time`, under a fresh
/// nonce, `ask` refused first where it is empty or holds a NUL byte.
pub(crate) fn statement(
    words: &Words,
    key: &HostKey,
    origin: &str,
    time: i64,
    call: Call,
    what: &str,
    ask: &str,
) -> Result<String, CallError> {
    field(what, ask)?;
    let nonce = fresh_nonce()?;
    Ok(header(
        words,
        key,
        origin,
        time,
        &nonce,
        call.context_name(),
        &[ask.as_bytes()],
    ))
}

/// The header of the connect at `origin` at `time`, under a fresh nonce,
/// with no field after the nonce.
pub(crate) fn connect(
    words: &Words,
    key: &HostKey,
    origin: &str,
    time: i64,
) -> Result<String, CallError> {
    let nonce = fresh_nonce()?;
    Ok(header(words, key, origin, time, &nonce, CONNECT, &[]))
}

/// `sha256:` and the lowercase hex of the SHA-256 digest of the code's
/// bytes, as the attach's context holds it.
pub(crate) fn code_digest(code: &str) -> String {
    let digest = Sha256::digest(code.as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("sha256:{hex}")
}

/// Refuses a code that no header could carry: one that is empty, or holds
/// a space or a control character, with none of its bytes in the words.
pub(crate) fn sendable_code(code: &str) -> Result<(), CallError> {
    if code.is_empty() || code.chars().any(|c| c == ' ' || c.is_control()) {
        return Err(CallError::Given(
            "the attach code cannot be sent: it is empty, or holds a space or a control character, and nothing was sent".to_string(),
        ));
    }
    Ok(())
}

/// The key's signature of an attach at `origin` with `code`: over
/// `<word>.v1 attach`, the origin, the code's digest and the key's 32
/// bytes, in base64url with no padding.
pub(crate) fn attach_signature(words: &Words, key: &HostKey, origin: &str, code: &str) -> String {
    let public = key.public();
    let digest = code_digest(code);
    let context = context(
        words,
        Call::Attach.context_name(),
        &[origin.as_bytes(), digest.as_bytes(), &public],
    );
    URL_SAFE_NO_PAD.encode(key.sign(&context))
}
