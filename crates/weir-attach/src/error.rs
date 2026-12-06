//! Why a call to the cloud's Worker returned no answer: it was refused
//! before it was sent, or it was sent and failed. No error message and no
//! debug output contains a code, a key, a statement, a signature or a
//! token.

use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use crate::attachment::AttachmentError;
use crate::key::KeyError;

/// A version 1 call to the cloud's Worker.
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
    /// The call's name as error messages write it.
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

    /// The name that follows `<statement prefix>.v1 ` in the call's signed
    /// context.
    pub(crate) fn context_name(self) -> &'static str {
        match self {
            Call::Attach => "attach",
            Call::SyncToken => "sync",
            Call::ForgeToken => "forge token",
        }
    }
}

/// How a call that was attempted failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The caller's halt was set, so nothing was sent.
    Halted,
    /// The request ran past its timeout and was stopped.
    Stopped {
        /// The timeout it ran past.
        limit: Duration,
    },
    /// No connection was made, or the connection broke before an answer.
    Unreached(String),
    /// The Worker answered with a status other than 200 and a refusal.
    Refused {
        /// The answer's status.
        status: u16,
        /// The name of the check that refused the call.
        refused: String,
        /// The refusal's message: one sentence for a person to read.
        words: String,
    },
    /// A 200 answer that fails its schema, does not parse, or does not
    /// answer what was asked; or another status whose body is not a
    /// refusal.
    Unreadable(String),
}

/// Why a call to the cloud's Worker returned no answer. A tool retries a
/// call, on its own backoff, only when [`CallError::is_tried_again`] says
/// so.
#[derive(Debug)]
pub enum CallError {
    /// Something the caller gave was refused before any call, so nothing
    /// was sent: the call labels, a code, a machine name, a store id or a
    /// repository.
    Given(String),
    /// No `host.toml` is at the path, so the host is not attached and
    /// nothing was sent.
    NotAttached(PathBuf),
    /// `host.toml` could not be read, so nothing was sent.
    Attachment(AttachmentError),
    /// The host's key could not be made, stored or read, or belongs to
    /// another host, so nothing was sent.
    Key(KeyError),
    /// The call was attempted and failed.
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
    /// How the call failed, if it was attempted.
    pub fn failure(&self) -> Option<&Failure> {
        match self {
            CallError::Failed { failure, .. } => Some(failure),
            _ => None,
        }
    }

    /// Whether a tool should retry the call on its own backoff: only when
    /// the call was attempted and failed as `Halted`, `Stopped` or
    /// `Unreached`
    /// (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff).
    /// A refusal from the Worker, a host that is not attached, an
    /// unreadable `host.toml` or key, and an unreadable answer are not
    /// retried.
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
