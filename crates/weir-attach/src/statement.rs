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
//!
//! One statement is no header and holds no nonce: the registry's, which
//! [`registry`] forms as the host's refresh token there. A client uses one
//! answer for several asks, so the cloud takes one statement for each ask
//! within 300 seconds of its time, and refuses none as used before
//! (a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
//!
//! The offer of a terminal's relay is no header either: [`terminal_relay`]
//! forms its bytes from the offer's fields, and the caller sends the
//! signature beside them.
//!
//! [`check_statement`] checks a host's signed statement of an attach, a
//! connect or a sync from its fields, as a ledger's entry carries it. It
//! rebuilds the context through the same [`context`] that the signing
//! calls use, so one owner holds the statement's form
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach,
//! a-rule-two-tools-apply-has-one-owner).

use std::fmt;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::error::{Call, CallError};
use crate::key::HostKey;
use crate::relay_offer::RelayOffer;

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

/// The context name for the statement with which a host signs in to the
/// registry. weir signs it but never sends it, so it is not a [`Call`].
pub(crate) const REGISTRY: &str = "registry";

/// A host's registry statement at `origin` at `time`:
/// `host.<key>.<time>.<signature>`, with each byte field in unpadded
/// base64url. The key signs the context made of the origin, the public key
/// and the time, and nothing after the time. The first part, `host`, is a
/// fixed part of the form, and the labels' auth scheme plays no part
/// (a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
pub(crate) fn registry(labels: &CallLabels, key: &HostKey, origin: &str, time: i64) -> String {
    let public = key.public();
    let time = time.to_string();
    let signature = key.sign(&context(
        labels,
        REGISTRY,
        &[origin.as_bytes(), &public, time.as_bytes()],
    ));
    format!(
        "host.{}.{time}.{}",
        URL_SAFE_NO_PAD.encode(public),
        URL_SAFE_NO_PAD.encode(signature)
    )
}

/// The context name for the offer of a terminal's relay. weir signs it but
/// never sends it, so it is not a [`Call`].
pub(crate) const TERMINAL_RELAY: &str = "terminal relay";

/// The bytes of a public key of a relay: an uncompressed P-256 point.
const RELAY_KEY_BYTES: usize = 65;

/// The bytes of the nonce in the ask for a relay.
const RELAY_NONCE_BYTES: usize = 16;

/// Refuses an offer with a field of no form, by the field's name: a text
/// that is empty or holds a NUL byte, or a key or a nonce of another length
/// than its own. A key or a nonce may hold a NUL byte, so its fixed length
/// is what keeps [`terminal_relay`]'s bytes unambiguous. An [`crate::Origin`]
/// always has its form.
pub(crate) fn check_offer(offer: &RelayOffer<'_>) -> Result<(), CallError> {
    for (what, value) in [
        ("relay", offer.relay),
        ("drive", offer.drive),
        ("place", offer.place),
        ("member", offer.member),
        ("end", offer.ends_at),
    ] {
        field(what, value)?;
    }
    for (what, value, length) in [
        ("browser's key", offer.browser_key, RELAY_KEY_BYTES),
        ("nonce", offer.nonce, RELAY_NONCE_BYTES),
        ("relay's key", offer.relay_key, RELAY_KEY_BYTES),
    ] {
        if value.len() != length {
            return Err(CallError::Given(format!(
                "the {what} is {} bytes and not {length}, and nothing was sent",
                value.len()
            )));
        }
    }
    Ok(())
}

/// The bytes that a host's key, whose public half is `public`, signs for an
/// `offer` that [`check_offer`] passed: the origin, the relay, the drive, the
/// place, the member, the browser's key, the nonce, the host's public key,
/// the relay's key and the end.
pub(crate) fn terminal_relay(
    labels: &CallLabels,
    public: &[u8; 32],
    offer: &RelayOffer<'_>,
) -> Vec<u8> {
    context(
        labels,
        TERMINAL_RELAY,
        &[
            offer.origin.as_str().as_bytes(),
            offer.relay.as_bytes(),
            offer.drive.as_bytes(),
            offer.place.as_bytes(),
            offer.member.as_bytes(),
            offer.browser_key,
            offer.nonce,
            public,
            offer.relay_key,
            offer.ends_at.as_bytes(),
        ],
    )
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

/// A host's signed statement of one call, by the fields that its context
/// binds beside the key, each as the statement's header or the attach's
/// body carried it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// The host's attach: the origin and the attach code's digest,
    /// `sha256:` and the lowercase hex of the code's SHA-256.
    Attach {
        /// The cloud's origin that the statement binds.
        origin: String,
        /// The attach code's digest.
        digest: String,
    },
    /// The host's socket upgrade: the origin, the time's digits and the
    /// nonce in base64url with no padding.
    Connect {
        /// The cloud's origin that the statement binds.
        origin: String,
        /// The statement's time, in seconds since the epoch, as digits.
        time: String,
        /// The statement's 16-byte nonce, in base64url with no padding.
        nonce: String,
    },
    /// The host's sync token call: the connect's fields, then the store.
    Sync {
        /// The cloud's origin that the statement binds.
        origin: String,
        /// The statement's time, in seconds since the epoch, as digits.
        time: String,
        /// The statement's 16-byte nonce, in base64url with no padding.
        nonce: String,
        /// The store that the sync opens, by its id.
        store: String,
    },
}

/// Why a host's statement was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatementRefused {
    /// A field of the statement is of no form: empty, holding a NUL byte,
    /// a time that is not digits, or a nonce or a signature that is not
    /// its bytes in base64url with no padding.
    Field {
        /// The field, by what it is.
        field: &'static str,
        /// Why it is of no form.
        why: String,
    },
    /// The key's 32 bytes are no Ed25519 key.
    Key,
    /// The signature does not verify, strictly, under the key over the
    /// statement's context.
    DoesNotVerify,
}

impl fmt::Display for StatementRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StatementRefused::Field { field, why } => {
                write!(f, "the statement's {field} is of no form: {why}")
            }
            StatementRefused::Key => write!(f, "the statement's key is no Ed25519 key"),
            StatementRefused::DoesNotVerify => write!(
                f,
                "the statement's signature does not verify under the host's key"
            ),
        }
    }
}

impl std::error::Error for StatementRefused {}

/// Refuses a text field that is empty or holds a NUL byte, so that no
/// field ends a context early.
fn text_field(what: &'static str, value: &str) -> Result<(), StatementRefused> {
    if value.is_empty() {
        return Err(StatementRefused::Field {
            field: what,
            why: "it is empty".to_string(),
        });
    }
    if value.contains('\0') {
        return Err(StatementRefused::Field {
            field: what,
            why: "it holds a NUL byte".to_string(),
        });
    }
    Ok(())
}

/// Refuses a time that is not one to twelve digits, as a header carries
/// it.
fn time_field(time: &str) -> Result<(), StatementRefused> {
    if time.is_empty() || time.len() > 12 || !time.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(StatementRefused::Field {
            field: "time",
            why: format!("`{}` is not 1 to 12 digits", time.escape_debug()),
        });
    }
    Ok(())
}

/// The `N` bytes that `value` gives in base64url with no padding, or the
/// field refused by what it is.
fn bytes_field<const N: usize>(
    what: &'static str,
    value: &str,
) -> Result<[u8; N], StatementRefused> {
    URL_SAFE_NO_PAD
        .decode(value)
        .ok()
        .and_then(|bytes| <[u8; N]>::try_from(bytes).ok())
        .ok_or_else(|| StatementRefused::Field {
            field: what,
            why: format!("it is not {N} bytes in base64url with no padding"),
        })
}

/// Checks a host's `statement`, signed by the Ed25519 key of the 32 bytes
/// `key` with `signature`, its 64 bytes in base64url with no padding. It
/// rebuilds the call's context with `labels`' first word, as weir forms
/// each statement: the attach's origin, digest and key; the connect's
/// origin, key, time and nonce; and the sync's, with its store after them.
/// It verifies the signature over that context with Ed25519's strict
/// verify. A field of no form is refused first, named by what it is.
pub fn check_statement(
    labels: &CallLabels,
    key: &[u8; 32],
    statement: &Statement,
    signature: &str,
) -> Result<(), StatementRefused> {
    let bytes = match statement {
        Statement::Attach { origin, digest } => {
            text_field("origin", origin)?;
            text_field("digest", digest)?;
            context(
                labels,
                Call::Attach.context_name().unwrap_or("attach"),
                &[origin.as_bytes(), digest.as_bytes(), key],
            )
        }
        Statement::Connect {
            origin,
            time,
            nonce,
        } => {
            text_field("origin", origin)?;
            time_field(time)?;
            let nonce = bytes_field::<16>("nonce", nonce)?;
            context(
                labels,
                CONNECT,
                &[origin.as_bytes(), key, time.as_bytes(), &nonce],
            )
        }
        Statement::Sync {
            origin,
            time,
            nonce,
            store,
        } => {
            text_field("origin", origin)?;
            time_field(time)?;
            let nonce = bytes_field::<16>("nonce", nonce)?;
            text_field("store", store)?;
            context(
                labels,
                Call::SyncToken.context_name().unwrap_or("sync"),
                &[
                    origin.as_bytes(),
                    key,
                    time.as_bytes(),
                    &nonce,
                    store.as_bytes(),
                ],
            )
        }
    };
    let signature = bytes_field::<64>("signature", signature)?;
    let key = VerifyingKey::from_bytes(key).map_err(|_| StatementRefused::Key)?;
    key.verify_strict(&bytes, &Signature::from_bytes(&signature))
        .map_err(|_| StatementRefused::DoesNotVerify)
}
