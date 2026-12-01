//! Why a call to the cloud's Worker gave no answer: refused before it was
//! sent, or tried and failed (host-calls). No error and no debug
//! form holds a code, a key, a statement, a signature or a token.

use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use crate::attachment::AttachmentError;
use crate::key::KeyError;

/// A call of version 1 to the cloud's Worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// `POST /host/v1/attach`.
    Attach,
    /// `POST /host/v1/sync-token`.
    SyncToken,
    /// `POST /host/v1/forge-token`.
    ForgeToken,
}

impl Call {
    /// The call in words, as an error names it.
    pub fn words(self) -> &'static str {
        match self {
            Call::Attach => "the attach",
            Call::SyncToken => "the sync token call",
            Call::ForgeToken => "the forge token call",
        }
    }

    /// The call's path under `<origin>/host/v1/`.
    pub(crate) fn path(self) -> &'static str {
        match self {
            Call::Attach => "attach",
            Call::SyncToken => "sync-token",
            Call::ForgeToken => "forge-token",
        }
    }

    /// The name of the call's context, after `<word>.v1 `.
    pub(crate) fn context_name(self) -> &'static str {
        match self {
            Call::Attach => "attach",
            Call::SyncToken => "sync",
            Call::ForgeToken => "forge token",
        }
    }
}

/// How a call that was tried failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The caller's halt was set, and nothing was sent.
    Halted,
    /// The try passed its limit, and was stopped.
    Stopped {
        /// The limit it passed.
        limit: Duration,
    },
    /// No connection was made, or it broke before an answer.
    Unreached(String),
    /// The Worker answered other than 200, with a refusal.
    Refused {
        /// The answer's status.
        status: u16,
        /// The check that refused the call.
        refused: String,
        /// The refusal's words, one sentence a person reads.
        words: String,
    },
    /// A 200 answer that its schema refuses, that does not read, or that is
    /// not the answer to what was asked; or another status whose body is no
    /// refusal.
    Unreadable(String),
}

/// Why a call to the cloud's Worker gave no answer. A tool tries a call
/// again on its own backoff only where [`CallError::is_tried_again`] says
/// so.
#[derive(Debug)]
pub enum CallError {
    /// What the caller gave is refused before any call, and nothing was
    /// sent: the calls' words, a code, a machine's name, a store id or a
    /// repository.
    Given(String),
    /// No `host.toml` is at the path, so the host is not attached, and
    /// nothing was sent.
    NotAttached(PathBuf),
    /// `host.toml` could not be read, and nothing was sent.
    Attachment(AttachmentError),
    /// The host's key could not be made, kept or read, or is another
    /// host's, and nothing was sent.
    Key(KeyError),
    /// The call was tried and failed.
    Failed {
        /// The call.
        call: Call,
        /// The Worker's origin.
        origin: String,
        /// How it failed.
        failure: Failure,
    },
}

impl CallError {
    /// How the call failed, where it was tried.
    pub fn failure(&self) -> Option<&Failure> {
        match self {
            CallError::Failed { failure, .. } => Some(failure),
            _ => None,
        }
    }

    /// Whether a tool tries the call again on its own backoff: only where
    /// it was tried and failed `Halted`, `Stopped` or `Unreached`
    /// (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff).
    /// A refusal of the Worker, a host that is not attached, a `host.toml`
    /// or a key that does not read, and an answer that does not read are
    /// not tried again.
    pub fn is_tried_again(&self) -> bool {
        matches!(
            self.failure(),
            Some(Failure::Halted | Failure::Stopped { .. } | Failure::Unreached(_))
        )
    }

    pub(crate) fn failed(call: Call, origin: &str, failure: Failure) -> CallError {
        CallError::Failed {
            call,
            origin: origin.to_string(),
            failure,
        }
    }
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CallError::Given(words) => f.write_str(words),
            CallError::NotAttached(path) => write!(
                f,
                "the host is not attached: no host.toml is at {}, and nothing was sent",
                path.display()
            ),
            CallError::Attachment(error) => error.fmt(f),
            CallError::Key(error) => error.fmt(f),
            CallError::Failed {
                call,
                origin,
                failure,
            } => {
                let call = call.words();
                match failure {
                    Failure::Halted => f.write_str(&weir_bounded::halted(call, origin)),
                    Failure::Stopped { limit } => {
                        f.write_str(&weir_bounded::stopped(call, origin, *limit))
                    }
                    Failure::Unreached(why) => {
                        write!(f, "{call} with {origin} did not reach the Worker: {why}")
                    }
                    Failure::Refused {
                        status,
                        refused,
                        words,
                    } => write!(
                        f,
                        "{call} with {origin} was refused {status}, `{refused}`: {words}"
                    ),
                    Failure::Unreadable(why) => {
                        write!(
                            f,
                            "{call} with {origin} gave an answer weir does not read: {why}"
                        )
                    }
                }
            }
        }
    }
}

impl std::error::Error for CallError {}

impl From<AttachmentError> for CallError {
    fn from(error: AttachmentError) -> Self {
        CallError::Attachment(error)
    }
}

impl From<KeyError> for CallError {
    fn from(error: KeyError) -> Self {
        CallError::Key(error)
    }
}
