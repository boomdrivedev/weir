//! The statement that a host's key signs for each call, and the
//! `Authorization` header that carries it.
//!
//! The signed bytes, the context, are `<statement prefix>.v1 <name>`
//! followed by each field, with a NUL byte before each field: the
//! statement's form, version 1, at every version of the host calls. The
//! caller supplies the statement prefix and the header's auth scheme, fixed
//! parts of that form, so weir's code names no tool
//! (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).
//! The caller also supplies the time, in whole Unix seconds; the crate never
//! reads a clock.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};

use crate::error::{Call, CallError};
use crate::key::HostKey;

/// The two labels that every host call carries, both supplied by the
/// caller: the prefix of each signed statement and the scheme of the
/// `Authorization` header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallLabels {
    statement_prefix: String,
    auth_scheme: String,
}

impl CallLabels {
    /// Checks and keeps the two labels. `statement_prefix` must be
    /// lowercase ASCII letters and digits, starting with a letter;
    /// `auth_scheme` must be ASCII letters and digits, starting with a
    /// letter. A label that fails its check is refused, by name, before
    /// any call is made.
    pub fn new(statement_prefix: &str, auth_scheme: &str) -> Result<CallLabels, CallError> {
        let starts = |text: &str| text.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
        let prefix_ok = starts(statement_prefix)
            && statement_prefix
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        if !prefix_ok {
            return Err(CallError::Given(format!(
                "`{}` is no word of the calls: lowercase letters and digits, starting with a letter",
                statement_prefix.escape_debug()
            )));
        }
        if !(starts(auth_scheme) && auth_scheme.chars().all(|c| c.is_ascii_alphanumeric())) {
            return Err(CallError::Given(format!(
                "`{}` is no scheme of the calls: letters and digits, starting with a letter",
                auth_scheme.escape_debug()
            )));
        }
        Ok(CallLabels {
            statement_prefix: statement_prefix.to_string(),
            auth_scheme: auth_scheme.to_string(),
        })
    }

    /// The prefix that begins each signed statement.
    pub fn statement_prefix(&self) -> &str {
        &self.statement_prefix
    }

    /// The scheme of the `Authorization` header.
    pub fn auth_scheme(&self) -> &str {
        &self.auth_scheme
    }
}

/// The bytes that a key signs: `<statement prefix>.v1 <name>`, then each
/// field with a NUL byte before it.
pub(crate) fn context(labels: &CallLabels, name: &str, fields: &[&[u8]]) -> Vec<u8> {
    let mut bytes = format!("{}.v1 {name}", labels.statement_prefix).into_bytes();
    for field in fields {
        bytes.push(0);
        bytes.extend_from_slice(field);
    }
    bytes
}

/// 16 fresh bytes from the operating system's random source, used as one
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

/// Refuses an empty field of a statement, such as a store id, a drive, a
/// follow or a repository, or one that contains a NUL byte, so that no
/// field can end a context early. `what` names the value in the error.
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

/// The context name for the socket upgrade. weir signs the upgrade but
/// never sends it, so it is not a [`Call`].
pub(crate) const CONNECT: &str = "connect";

/// Builds the `Authorization` header for a statement at `origin` under the
/// context `name`: `<auth scheme> <key>.<time>.<nonce>.<signature>`, with
/// each byte field in unpadded base64url. The key signs the context made
/// of the origin, the public key, the time, the nonce, and then the fields
/// in `after`: one field for a token request, three for the follow's read,
/// none for the socket upgrade.
pub(crate) fn header(
    labels: &CallLabels,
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
    let signature = key.sign(&context(labels, name, &fields));
    format!(
        "{} {}.{time}.{}.{}",
        labels.auth_scheme,
        URL_SAFE_NO_PAD.encode(public),
        URL_SAFE_NO_PAD.encode(nonce),
        URL_SAFE_NO_PAD.encode(signature)
    )
}

/// The header for `call` at `origin` at `time`, under a fresh nonce, that
/// signs `fields` after the nonce, in order. Each field is a pair of what it
/// is and its value: the sync token and forge token calls give their one
/// field, the store id or the repository, and the follow's read gives the
/// drive, the follow and the repository. weir-attach alone forms the
/// statement, and no caller signs one
/// (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
/// An empty field, or one with a NUL byte, is refused first, named by what
/// it is.
pub(crate) fn statement(
    labels: &CallLabels,
    key: &HostKey,
    origin: &str,
    time: i64,
    call: Call,
    fields: &[(&str, &str)],
) -> Result<String, CallError> {
    for (what, value) in fields {
        field(what, value)?;
    }
    let name = call.context_name().ok_or_else(|| {
        CallError::Given(format!(
            "{} signs no statement, and nothing was sent",
            call.words()
        ))
    })?;
    let nonce = fresh_nonce()?;
    let after: Vec<&[u8]> = fields.iter().map(|(_, value)| value.as_bytes()).collect();
    Ok(header(labels, key, origin, time, &nonce, name, &after))
}

/// The header for the socket upgrade at `origin` at `time`, under a fresh
/// nonce, with no field after the nonce.
pub(crate) fn connect(
    labels: &CallLabels,
    key: &HostKey,
    origin: &str,
    time: i64,
) -> Result<String, CallError> {
    let nonce = fresh_nonce()?;
    Ok(header(labels, key, origin, time, &nonce, CONNECT, &[]))
}

/// `sha256:` followed by the lowercase hex SHA-256 digest of the code's
/// bytes. The attach's context carries this digest, not the code.
pub(crate) fn code_digest(code: &str) -> String {
    let digest = Sha256::digest(code.as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("sha256:{hex}")
}

/// Refuses an attach code that cannot go in a header: an empty one, or one
/// with a space or a control character. The error does not repeat the code.
pub(crate) fn sendable_code(code: &str) -> Result<(), CallError> {
    if code.is_empty() || code.chars().any(|c| c == ' ' || c.is_control()) {
        return Err(CallError::Given(
            "the attach code cannot be sent: it is empty, or holds a space or a control character, and nothing was sent".to_string(),
        ));
    }
    Ok(())
}

/// The key's signature for an attach at `origin` with `code`, in unpadded
/// base64url. It signs `<statement prefix>.v1 attach` with the origin, the
/// code's digest and the 32 bytes of the public key.
pub(crate) fn attach_signature(
    labels: &CallLabels,
    key: &HostKey,
    origin: &str,
    code: &str,
) -> String {
    let public = key.public();
    let digest = code_digest(code);
    let context = context(
        labels,
        Call::Attach.context_name().unwrap_or("attach"),
        &[origin.as_bytes(), digest.as_bytes(), &public],
    );
    URL_SAFE_NO_PAD.encode(key.sign(&context))
}
