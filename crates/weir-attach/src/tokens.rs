//! A sync token for a store of an attached host's drive, which the caller
//! holds and weir renews before its end, and a forge token, which the
//! caller keeps for one call (host-sync-tokens).
//!
//! `weir-attach` keeps no token past a call. A caller that syncs holds its
//! token and asks again before each connection, giving the token it holds,
//! which weir gives back until it is due. An open store's sync, in
//! `weir-resident`, is such a caller: it holds its store's token in memory
//! between its connections, and in no file, line or log. The time is the
//! caller's: the crate reads no clock
//! (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;
use std::path::Path;
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::{Halt, TRY_FOR};

use crate::attachment::{read_attachment, Attachment};
use crate::bodies::v1;
use crate::calls::{ask_forge_token, ask_sync_token, ForgeToken};
use crate::error::{Call, CallError, Failure};
use crate::key::key_of;
use crate::keychain::KeyStore;
use crate::statement::CallLabels;

/// How long before its end a sync token is due for renewal: a third of its
/// fifteen minutes, and the statement's window, so a host whose clock is
/// within it renews before the Worker's clock reaches the end
/// (a-sync-token-is-renewed-five-minutes-before-its-end).
pub const RENEW_BEFORE: time::Duration = time::Duration::minutes(5);

/// A sync token: the token the Worker gave, the store it is for, and its
/// end. It is a plain value, so a caller makes one from what it held. Its
/// debug form shows its store and its end, and no part of the token.
#[derive(Clone, PartialEq, Eq)]
pub struct SyncToken {
    token: String,
    store: String,
    ends: OffsetDateTime,
}

impl SyncToken {
    /// The token `token` for the store `store`, ending at `ends`.
    pub fn new(token: &str, store: &str, ends: OffsetDateTime) -> SyncToken {
        SyncToken {
            token: token.to_string(),
            store: store.to_string(),
            ends,
        }
    }

    /// The token, a secret.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// The id of the store it is for.
    pub fn store(&self) -> &str {
        &self.store
    }

    /// When it ends.
    pub fn ends(&self) -> OffsetDateTime {
        self.ends
    }

    /// Whether it is due for renewal at `now`: from five minutes before its
    /// end.
    pub fn due(&self, now: OffsetDateTime) -> bool {
        now >= self.ends - RENEW_BEFORE
    }

    /// The token of the Worker's answer to an ask for `asked`, refused
    /// where it is for another store or its end does not read.
    pub(crate) fn of_answer(answer: v1::SyncTokenAnswer, asked: &str) -> Result<SyncToken, String> {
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
        })
    }
}

impl fmt::Debug for SyncToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SyncToken")
            .field("store", &self.store)
            .field("ends", &self.ends)
            .finish_non_exhaustive()
    }
}

/// A sync token of the store `store_id` for the host attached by the
/// `host.toml` at `path`. Where the caller holds a token for that store
/// that is not due at `now`, weir gives it back and calls nothing.
/// Otherwise it asks the Worker at the file's `cloud_origin`, signed by the
/// key that `store` keeps for the file, and gives the new token. Where no
/// `host.toml` is at the path, the host is not attached, and nothing is
/// sent.
pub fn sync_token(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    store_id: &str,
    held: Option<SyncToken>,
    now: OffsetDateTime,
    halt: &Halt,
) -> Result<SyncToken, CallError> {
    sync_token_within(labels, path, store, store_id, held, now, halt, TRY_FOR)
}

/// [`sync_token`], its try held to `limit`, which a test gives shorter.
pub(crate) fn sync_token_within(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    store_id: &str,
    held: Option<SyncToken>,
    now: OffsetDateTime,
    halt: &Halt,
    limit: Duration,
) -> Result<SyncToken, CallError> {
    let attachment = attached(path)?;
    if let Some(held) = held.filter(|held| held.store == store_id && !held.due(now)) {
        return Ok(held);
    }
    let key = key_of(path, &attachment, store)?;
    let origin = &attachment.cloud_origin;
    let answer = ask_sync_token(
        labels,
        origin,
        &key,
        store_id,
        now.unix_timestamp(),
        halt,
        limit,
    )?;
    SyncToken::of_answer(answer, store_id).map_err(|why| {
        CallError::failed(Call::SyncToken, origin.as_str(), Failure::Unreadable(why))
    })
}

/// A forge token of `repository`, an `owner/name`, for the host attached by
/// the `host.toml` at `path`, asked of the Worker at its `cloud_origin`
/// under a statement of the key that `store` keeps for it at `now`. weir
/// gives the token to its caller and keeps it nowhere.
pub fn forge_token(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    repository: &str,
    now: OffsetDateTime,
    halt: &Halt,
) -> Result<ForgeToken, CallError> {
    forge_token_within(labels, path, store, repository, now, halt, TRY_FOR)
}

/// [`forge_token`], its try held to `limit`.
pub(crate) fn forge_token_within(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    repository: &str,
    now: OffsetDateTime,
    halt: &Halt,
    limit: Duration,
) -> Result<ForgeToken, CallError> {
    let attachment = attached(path)?;
    let key = key_of(path, &attachment, store)?;
    let origin = &attachment.cloud_origin;
    ask_forge_token(
        labels,
        origin,
        &key,
        repository,
        now.unix_timestamp(),
        halt,
        limit,
    )
}

/// The attachment of the `host.toml` at `path`, or the refusal that the
/// host is not attached.
pub(crate) fn attached(path: &Path) -> Result<Attachment, CallError> {
    read_attachment(path)?.ok_or_else(|| CallError::NotAttached(path.to_path_buf()))
}
