//! Sync tokens and forge tokens. A sync token lets a store on an attached
//! host's drive sync; the caller holds it, and weir renews it before it
//! expires. A forge token is used for one call to the forge.
//!
//! Each call is async, on its caller's tokio runtime
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy).
//! `host.toml` and the host's key are read once, before the first try. The
//! key's read is awaited, so it blocks no thread of that runtime, and ends
//! at its own limit or its caller's halt; a halted one sends no try
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds). Each try runs to the family's limit and to its
//! caller's halt
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
//! an-in-process-call-to-a-remote-reads-its-halt-before-its-try).
//!
//! Both calls try again under the family's one policy, `backon`'s
//! exponential backoff with jitter: five tries at most, from one second to
//! sixteen between them and thirty seconds of waits in all, each wait at
//! least the `Retry-After` the cloud names
//! (weirs-retry-policy-is-the-familys-backon,
//! every-call-to-a-remote-runs-under-one-retry-policy,
//! an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff). They
//! try again after a try that reached no Worker, a try at its limit, and a
//! busy answer; each try signs a statement of its own. A refusal ends the
//! call at once, and so does a `Retry-After` past thirty seconds. A caller
//! keeps no backoff of its own for these calls: a failure that
//! [`CallError::is_tried_again`] answers true for is one weir tried again
//! already, and the caller calls again on its own schedule.
//!
//! `weir-attach` keeps no token after a call returns
//! (a-sync-token-is-renewed-five-minutes-before-its-end). A caller that
//! syncs holds its own token and asks again before each connection,
//! passing the token it holds; weir returns that same token until it is
//! due for renewal. The sync of an open store in `weir-resident` works this
//! way: it holds its store's token in memory between connections, and
//! never writes it to a file, a terminal or a log. The caller supplies the
//! time; the crate never reads a clock
//! (no-crate-keeps-state-or-outlives-its-call).
//!
//! A sync token keeps the drive's registry that its answer names, as
//! [`DriveRegistry`], so a tool learns the registry from the one ask for its
//! store's token and makes no call of its own for it
//! (a-timber-sync-tokens-answer-names-the-drives-registry).

use std::fmt;
use std::path::Path;
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::{Halt, TRY_FOR};

use crate::attachment::{read_attachment, Attachment};
use crate::bodies::v7;
use crate::calls::{ask_forge_token, ask_sync_token, ForgeToken};
use crate::error::{Call, CallError, Failure};
use crate::key::{key_of, HostKey, KeyError};
use crate::keychain::KeyStore;
use crate::policy::Policy;
use crate::statement::CallLabels;

/// How long before it expires a sync token is due for renewal: a third of
/// its fifteen-minute life, and the same as the window in which the Worker
/// accepts a statement's time. A host whose clock is off by less than that
/// still renews before the Worker's clock reaches the expiry
/// (a-sync-token-is-renewed-five-minutes-before-its-end).
pub const RENEW_BEFORE: time::Duration = time::Duration::minutes(5);

/// The registry of a drive, as the cloud's answer to a sync token's ask
/// names it: where the drive's versions are published. It is a plain value
/// and holds no secret and no credential of the registry
/// (a-timber-sync-tokens-answer-names-the-drives-registry).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriveRegistry {
    /// The registry's name, its host and path.
    pub name: String,
    /// The drive's path in the registry.
    pub path: String,
    /// Whether it is the cloud's hosted registry. Another registry is
    /// reached with the caller's own credential.
    pub hosted: bool,
}

/// A sync token: the token the Worker gave, the store it is for, when it
/// expires, and the drive's registry where the answer named one. It is a
/// plain value, so a caller can rebuild one from what it held. Its debug
/// output shows the store, the expiry and the registry, never the token.
#[derive(Clone, PartialEq, Eq)]
pub struct SyncToken {
    token: String,
    store: String,
    ends: OffsetDateTime,
    /// The drive's registry that the answer named, or none. The cloud names
    /// one only for the store that publishes the drive's versions, and only
    /// where the drive has one
    /// (a-timber-sync-tokens-answer-names-the-drives-registry).
    registry: Option<DriveRegistry>,
}

impl SyncToken {
    /// The token `token` for the store `store`, expiring at `ends`, with no
    /// registry.
    pub fn new(token: &str, store: &str, ends: OffsetDateTime) -> SyncToken {
        SyncToken {
            token: token.to_string(),
            store: store.to_string(),
            ends,
            registry: None,
        }
    }

    /// The token with `registry` as its drive's registry, for a caller that
    /// rebuilds a token whose answer named one.
    pub fn with_registry(self, registry: DriveRegistry) -> SyncToken {
        SyncToken {
            registry: Some(registry),
            ..self
        }
    }

    /// The token itself, which is a secret.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// The id of the store the token is for.
    pub fn store(&self) -> &str {
        &self.store
    }

    /// When the token expires.
    pub fn ends(&self) -> OffsetDateTime {
        self.ends
    }

    /// The drive's registry that the token's answer named, or none where it
    /// named none: the drive has none, or the token is for a store that does
    /// not publish the drive's versions
    /// (a-timber-sync-tokens-answer-names-the-drives-registry).
    pub fn registry(&self) -> Option<&DriveRegistry> {
        self.registry.as_ref()
    }

    /// Whether the token is due for renewal at `now`, which it is from
    /// five minutes before it expires.
    pub fn due(&self, now: OffsetDateTime) -> bool {
        now >= self.ends - RENEW_BEFORE
    }

    /// The token in the Worker's answer to a request for the store
    /// `asked`, with the registry that the answer names. Refused if the answer is for another store or its expiry
    /// does not parse.
    pub(crate) fn of_answer(answer: v7::SyncTokenAnswer, asked: &str) -> Result<SyncToken, String> {
        if answer.store != asked {
            return Err(format!(
                "it gives a token for the store {}, and the ask was for {asked}",
                answer.store
            ));
        }
        let ends = OffsetDateTime::parse(&answer.expires_at, &Rfc3339).map_err(|_| {
            format!(
                "its end, `{}`, is not in RFC 3339",
                answer.expires_at.as_str()
            )
        })?;
        Ok(SyncToken {
            token: answer.token,
            store: answer.store,
            ends,
            registry: answer.registry.map(|registry| DriveRegistry {
                name: registry.name,
                path: registry.path,
                hosted: registry.hosted,
            }),
        })
    }
}

impl fmt::Debug for SyncToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SyncToken")
            .field("store", &self.store)
            .field("ends", &self.ends)
            .field("registry", &self.registry)
            .finish_non_exhaustive()
    }
}

/// A sync token for the store `store_id`, for the host attached by the
/// `host.toml` at `path`. If `held` is a token for that store that is not
/// due at `now`, weir returns it without calling anything. Otherwise weir
/// asks the Worker at the file's `cloud_origin`, signing with the key that
/// `store` keeps for the file, and returns the new token. If no `host.toml`
/// is at the path, the host is not attached and nothing is sent. The ask
/// tries again under weir's policy.
pub async fn sync_token(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    store_id: &str,
    held: Option<SyncToken>,
    now: OffsetDateTime,
    halt: &Halt,
) -> Result<SyncToken, CallError> {
    sync_token_within(
        labels,
        path,
        store,
        store_id,
        held,
        now,
        halt,
        TRY_FOR,
        &Policy::default(),
    )
    .await
}

/// [`sync_token`] with each try's timeout set to `limit` and its policy
/// `policy`, so a test can use shorter ones.
pub(crate) async fn sync_token_within(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    store_id: &str,
    held: Option<SyncToken>,
    now: OffsetDateTime,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<SyncToken, CallError> {
    let attachment = attached(path)?;
    if let Some(held) = held.filter(|held| held.store == store_id && !held.due(now)) {
        return Ok(held);
    }
    let key = key_for_call(Call::SyncToken, path, &attachment, store, halt).await?;
    let origin = &attachment.cloud_origin;
    ask_sync_token(
        labels,
        origin,
        &key,
        store_id,
        now.unix_timestamp(),
        halt,
        limit,
        policy,
    )
    .await
}

/// A forge token for `repository`, an `owner/name`, for the host attached
/// by the `host.toml` at `path`. weir asks the Worker at the file's
/// `cloud_origin`, signing a statement at `now` with the key that `store`
/// keeps for the file. The token goes to the caller, and weir never stores
/// it. The ask tries again under weir's policy.
pub async fn forge_token(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    repository: &str,
    now: OffsetDateTime,
    halt: &Halt,
) -> Result<ForgeToken, CallError> {
    forge_token_within(
        labels,
        path,
        store,
        repository,
        now,
        halt,
        TRY_FOR,
        &Policy::default(),
    )
    .await
}

/// [`forge_token`] with each try's timeout set to `limit` and its policy
/// `policy`.
pub(crate) async fn forge_token_within(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    repository: &str,
    now: OffsetDateTime,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<ForgeToken, CallError> {
    let attachment = attached(path)?;
    let key = key_for_call(Call::ForgeToken, path, &attachment, store, halt).await?;
    let origin = &attachment.cloud_origin;
    ask_forge_token(
        labels,
        origin,
        &key,
        repository,
        now.unix_timestamp(),
        halt,
        limit,
        policy,
    )
    .await
}

/// The key that signs `call`, made under `attachment`, the `host.toml` at
/// `path`. A read that the caller's `halt` ended fails the call as halted,
/// with no try sent.
pub(crate) async fn key_for_call(
    call: Call,
    path: &Path,
    attachment: &Attachment,
    store: &dyn KeyStore,
    halt: &Halt,
) -> Result<HostKey, CallError> {
    key_of(path, attachment, store, halt)
        .await
        .map_err(|error| match error {
            KeyError::Halted { .. } => {
                let origin = attachment.cloud_origin.as_str();
                CallError::failed(call, origin, Failure::Halted).after(0)
            }
            error => CallError::Key(error),
        })
}

/// The attachment in the `host.toml` at `path`, or
/// [`CallError::NotAttached`] when no file is there.
pub(crate) fn attached(path: &Path) -> Result<Attachment, CallError> {
    read_attachment(path)?.ok_or_else(|| CallError::NotAttached(path.to_path_buf()))
}
