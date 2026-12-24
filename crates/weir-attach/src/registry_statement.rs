//! A host's statement for the cloud's registry: the text that a program
//! sends as the host's refresh token there, signed by the host's key
//! (a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
//!
//! The statement is formed here, like every call's statement, so no caller
//! writes or signs its own
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! weir sends it nowhere: the caller gives it to the program that asks. weir
//! makes no connection and keeps nothing after the call, and the caller
//! supplies the time (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;
use std::path::Path;

use time::OffsetDateTime;
use weir_bounded::Halt;

use crate::error::CallError;
use crate::key::key_of;
use crate::keychain::KeyStore;
use crate::origin::Origin;
use crate::statement::{registry, CallLabels};
use crate::tokens::attached;

/// A host's registry statement, with the origin and the time that it is
/// for. The cloud takes it at that origin alone, for each ask within 300
/// seconds of its time. The text is a credential, so the debug output shows
/// only the origin and the time (no-record-of-weirs-holds-a-secret).
pub struct RegistryStatement {
    text: String,
    origin: Origin,
    time: i64,
}

impl RegistryStatement {
    /// The statement's text, `host.<key>.<time>.<signature>`. It is a
    /// credential.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The origin that the statement is for.
    pub fn origin(&self) -> &Origin {
        &self.origin
    }

    /// The time that the key signed, in whole Unix seconds.
    pub fn time(&self) -> i64 {
        self.time
    }
}

impl fmt::Debug for RegistryStatement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegistryStatement")
            .field("origin", &self.origin)
            .field("time", &self.time)
            .finish_non_exhaustive()
    }
}

/// The registry statement of the host attached by the `host.toml` at
/// `path`, for `origin` at `now`, signed by the key that `store` keeps for
/// the file. `origin` is the one that the statement's call reaches, which
/// need not be the file's `cloud_origin`, as the cloud checks the origin
/// that the call reached. The path picks the account, since a key is kept
/// for each `host.toml` (a-hosts-key-is-kept-under-the-path-of-its-host-toml).
/// If no `host.toml` is at the path, the host is not attached. weir sends
/// nothing. The key's read is awaited, and ends at its own limit or `halt`.
pub async fn registry_statement(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    origin: &Origin,
    now: OffsetDateTime,
    halt: &Halt,
) -> Result<RegistryStatement, CallError> {
    let attachment = attached(path)?;
    let key = key_of(path, &attachment, store, halt).await?;
    let time = now.unix_timestamp();
    Ok(RegistryStatement {
        text: registry(labels, &key, origin.as_str(), time),
        origin: origin.clone(),
        time,
    })
}
