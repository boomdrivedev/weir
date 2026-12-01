//! A store's backend: the store's object in the cloud while `host.toml`
//! names its drive, and none otherwise; the sync's address; the sync token
//! that each connection carries; and the TLS of the sync's socket
//! (store-sync; design 5 to 7, 9).
//!
//! A store syncs only with its object, while its host is attached
//! (a-store-syncs-only-through-boomdrive-cloud).

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use time::OffsetDateTime;
use weir_attach::{read_attachment, sync_token, KeyStore, Origin, SyncToken, Words};
use weir_bounded::Halt;

use crate::store::{DriveId, OpenError};

/// A store's backend, which the opening answers and which stays fixed for
/// as long as the store is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// No backend: nothing of the store leaves the host.
    None,
    /// The store's object in the cloud at `origin`.
    Cloud {
        /// The cloud's origin, as `host.toml` names it.
        origin: Origin,
    },
}

/// The source of a store's sync tokens: the seam between the store's sync
/// and the cloud's Worker. The sync asks it before each connection, on
/// tokio's blocking pool, giving the store's id, the token it holds and
/// the store's halt, which is set once the store shuts.
pub trait Tokens: Send + Sync {
    /// A sync token of the store `store_id`, given `held`, the token the
    /// sync holds, or why none can be had, in words that hold no part of a
    /// token, a statement or a key.
    fn token(
        &self,
        store_id: &str,
        held: Option<SyncToken>,
        halt: &Halt,
    ) -> Result<SyncToken, String>;
}

/// The tokens of an attached host: `weir-attach`'s sync token call, at the
/// system clock's time, for the host that the `host.toml` at its path
/// attaches, signed by the key that its key store keeps.
pub struct AttachedTokens {
    host_toml: PathBuf,
    keys: Arc<dyn KeyStore + Send + Sync>,
    words: Words,
}

impl AttachedTokens {
    /// The tokens of the host that the `host.toml` at `host_toml` attaches,
    /// with its key in `keys`, asked by the calls' `words`.
    pub fn new(
        host_toml: &Path,
        keys: Arc<dyn KeyStore + Send + Sync>,
        words: Words,
    ) -> AttachedTokens {
        AttachedTokens {
            host_toml: host_toml.to_path_buf(),
            keys,
            words,
        }
    }
}

impl fmt::Debug for AttachedTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AttachedTokens")
            .field("host_toml", &self.host_toml)
            .field("words", &self.words)
            .finish_non_exhaustive()
    }
}

impl Tokens for AttachedTokens {
    /// Gives `held` back where it is for the store and not due, and asks
    /// the Worker otherwise, one try to the family's limit, which `halt`
    /// ends.
    fn token(
        &self,
        store_id: &str,
        held: Option<SyncToken>,
        halt: &Halt,
    ) -> Result<SyncToken, String> {
        sync_token(
            &self.words,
            &self.host_toml,
            self.keys.as_ref(),
            store_id,
            held,
            OffsetDateTime::now_utc(),
            halt,
        )
        .map_err(|error| error.to_string())
    }
}

/// What an opening of an attached host gives: the path of `host.toml`,
/// which names the drives that sync, and the source of the store's sync
/// tokens.
#[derive(Clone)]
pub struct Attached {
    /// The path of `host.toml`.
    pub host_toml: PathBuf,
    /// The source of the store's sync tokens.
    pub tokens: Arc<dyn Tokens>,
}

impl fmt::Debug for Attached {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attached")
            .field("host_toml", &self.host_toml)
            .finish_non_exhaustive()
    }
}

/// The backend of a store of the drive `drive`: the cloud's object at
/// `host.toml`'s origin where the file names the drive, and none for the
/// drive `local`, with no `host.toml` given or at its path, or where the
/// file names other drives alone. A `host.toml` that does not read
/// refuses the opening, naming the file and each refusal.
pub(crate) fn backend_of(
    drive: &DriveId,
    attached: Option<&Attached>,
) -> Result<Backend, OpenError> {
    let Some(attached) = attached.filter(|_| !drive.is_local()) else {
        return Ok(Backend::None);
    };
    match read_attachment(&attached.host_toml).map_err(OpenError::Attachment)? {
        Some(attachment)
            if attachment
                .drives
                .iter()
                .any(|named| named.id == drive.as_str()) =>
        {
            Ok(Backend::Cloud {
                origin: attachment.cloud_origin,
            })
        }
        _ => Ok(Backend::None),
    }
}
