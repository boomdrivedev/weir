//! Why a call to the cloud's Worker returned no answer: it was refused
//! before it was sent, or it was sent and failed. No error message and no
//! debug output contains a code, a sign-in's secret, a key, a statement, a
//! signature, a token, an upload's URL or a download's URL
//! (no-record-of-weirs-holds-a-secret). The flow, [`crate::attach_machine`],
//! gives a failed call's words whole in its own refusal.

use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use crate::attachment::AttachmentError;
use crate::key::KeyError;
use crate::policy::LONGEST_WAIT;

/// A call to the cloud: a version 7 call to its Worker, posted to
/// `/host/v7/<call>`, of the newest version alone
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format),
/// or a call at one of the cloud's other doors: the read of its tree-head
/// key, a store's snapshot ask, the change of a host's facts and the read of
/// a store's connected hosts.
/// Its statement keeps the form `<word>.v1 <name>` at every version of the
/// calls, and the socket's upgrade keeps `/host/v1/connect`. Each call but
/// the two file calls and the two sign-in calls carries a statement that
/// the host's key signs, which weir-attach alone forms: its context's name,
/// then the origin, the key, the time and the nonce, then the fields of what
/// the call asks
/// (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// `POST /host/v7/attach`.
    Attach,
    /// `POST /host/v7/sync-token`.
    SyncToken,
    /// `POST /host/v7/forge-token`.
    ForgeToken,
    /// `POST /host/v7/file-uploads`, made on a store's sync token with no
    /// statement.
    FileUploads,
    /// `POST /host/v7/file-downloads`, made on a store's sync token with no
    /// statement.
    FileDownloads,
    /// `POST /host/v7/follow-releases`, a host's read of one follow's
    /// releases, under a statement over the following drive, the follow and
    /// the repository.
    FollowReleases,
    /// `POST /host/v7/sign-in-code`, the ask for a sign-in code, with no
    /// credential.
    SignInCode,
    /// `POST /host/v7/attach-code`, the ask for a sign-in's attach code,
    /// with the sign-in's secret as its body and no other credential.
    AttachCode,
    /// `GET /.well-known/<word>/tree-head-key`, the read of the cloud's
    /// tree-head keys, with no credential.
    TreeHeadKey,
    /// `GET /sync/snapshot?storeId=<id>`, a store's snapshot ask, made on
    /// the store's sync token with no statement.
    Snapshot,
    /// `POST /sync/hosts?storeId=<id>`, the change of what the host says of
    /// itself to a store, made on the store's sync token with no statement.
    HostFacts,
    /// `GET /sync/hosts?storeId=<id>`, the read of the hosts connected to a
    /// store, made on the store's sync token with no statement.
    ConnectedHosts,
}

impl Call {
    /// The call's name as error messages write it.
    pub fn words(self) -> &'static str {
        match self {
            Call::Attach => "the attach",
            Call::SyncToken => "the sync token call",
            Call::ForgeToken => "the forge token call",
            Call::FileUploads => "the file uploads call",
            Call::FileDownloads => "the file downloads call",
            Call::FollowReleases => "the follow releases call",
            Call::SignInCode => "the sign-in code call",
            Call::AttachCode => "the attach code call",
            Call::TreeHeadKey => "the read of the tree-head key",
            Call::Snapshot => "the snapshot ask",
            Call::HostFacts => "the change of the host's facts",
            Call::ConnectedHosts => "the read of the connected hosts",
        }
    }

    /// The call's path under `<origin>/host/v7/`, or none for the
    /// calls at the cloud's other doors, which each form their own.
    pub(crate) fn path(self) -> Option<&'static str> {
        match self {
            Call::Attach => Some("attach"),
            Call::SyncToken => Some("sync-token"),
            Call::ForgeToken => Some("forge-token"),
            Call::FileUploads => Some("file-uploads"),
            Call::FileDownloads => Some("file-downloads"),
            Call::FollowReleases => Some("follow-releases"),
            Call::SignInCode => Some("sign-in-code"),
            Call::AttachCode => Some("attach-code"),
            Call::TreeHeadKey | Call::Snapshot | Call::HostFacts | Call::ConnectedHosts => None,
        }
    }

    /// The name that follows `<statement prefix>.v1 ` in the call's signed
    /// context, or none for a call that signs no statement: the store's
    /// sync token is the credential of the file uploads and file downloads
    /// calls (a-store-syncs-with-its-object-while-host-toml-names-its-drive),
    /// and the two sign-in calls carry none.
    pub(crate) fn context_name(self) -> Option<&'static str> {
        match self {
            Call::Attach => Some("attach"),
            Call::SyncToken => Some("sync"),
            Call::ForgeToken => Some("forge token"),
            Call::FollowReleases => Some("follow releases"),
            Call::FileUploads
            | Call::FileDownloads
            | Call::SignInCode
            | Call::AttachCode
            | Call::TreeHeadKey
            | Call::Snapshot
            | Call::HostFacts
            | Call::ConnectedHosts => None,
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
    /// The Worker, or an edge in front of it, answered 429, 502, 503 or
    /// 504, whatever its body: it cannot answer now. A call that holds a
    /// policy tries again after it, unless the cloud asked for a wait past
    /// the policy's bound.
    Busy {
        /// The answer's status.
        status: u16,
        /// The wait the cloud's `Retry-After` asked for, where it is past
        /// the policy's bound, so the call ended at once.
        wait: Option<Duration>,
    },
    /// A 200 answer that fails its schema, does not parse, or does not
    /// answer what was asked; or another status whose body is not a
    /// refusal.
    Unreadable(String),
}

/// Why a call to the cloud's Worker returned no answer. weir has tried
/// every call but the attach again under its policy already, where [`CallError::is_tried_again`] says so;
/// a tool that calls again later calls on its own schedule, never at once.
#[derive(Debug)]
pub enum CallError {
    /// Something the caller gave was refused before any call, so nothing
    /// was sent: the call labels, a code, a machine name, a store id, a
    /// repository, the files of an ask for uploads or for downloads, or a
    /// field of a relay's offer.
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
        /// How its last try failed.
        failure: Failure,
        /// How many tries the call sent, each under its policy: none where
        /// its caller's halt ended the read of the host's key before them.
        tries: usize,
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

    /// Whether the call failed in a way that passes, so a later call may
    /// succeed: only when the call was attempted and failed as `Halted`,
    /// `Stopped`, `Unreached` or `Busy`
    /// (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff),
    /// or when the read of the host's key was stopped at its limit or by
    /// its caller's halt.
    /// weir has tried the call again under its policy already
    /// (weirs-retry-policy-is-the-familys-backon), so a tool calls again on
    /// its own schedule, never at once. A refusal from the Worker, a host
    /// that is not attached, an unreadable `host.toml` or key, and an
    /// unreadable answer are not tried again within the call.
    pub fn is_tried_again(&self) -> bool {
        match self {
            CallError::Key(error) => error.passes(),
            CallError::Failed { failure, .. } => matches!(
                failure,
                Failure::Halted
                    | Failure::Stopped { .. }
                    | Failure::Unreached(_)
                    | Failure::Busy { .. }
            ),
            _ => false,
        }
    }

    /// The failure of a call of one try.
    pub(crate) fn failed(call: Call, origin: &str, failure: Failure) -> CallError {
        CallError::Failed {
            call,
            origin: origin.to_string(),
            failure,
            tries: 1,
        }
    }

    /// This error, naming `sent` as the tries its call sent where it failed.
    pub(crate) fn after(self, sent: usize) -> CallError {
        match self {
            CallError::Failed {
                call,
                origin,
                failure,
                ..
            } => CallError::Failed {
                call,
                origin,
                failure,
                tries: sent,
            },
            other => other,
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
                tries,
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
                    Failure::Busy { status, wait } => {
                        write!(
                            f,
                            "{call} with {origin} was answered {status}: the Worker cannot answer now"
                        )?;
                        match wait {
                            Some(wait) => write!(
                                f,
                                ", and the cloud asked for a wait of {} seconds, past the {} that weir waits",
                                wait.as_secs(),
                                weir_bounded::span(LONGEST_WAIT)
                            ),
                            None => Ok(()),
                        }
                    }
                    Failure::Unreadable(why) => {
                        write!(
                            f,
                            "{call} with {origin} gave an answer weir does not read: {why}"
                        )
                    }
                }?;
                if *tries > 1 {
                    write!(f, "; the call made {tries} tries")?;
                }
                Ok(())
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
