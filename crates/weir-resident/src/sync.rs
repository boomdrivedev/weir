//! A store's backend: the store's object in the cloud while `host.toml`
//! names its drive, and none otherwise; the sync's address; the sync token
//! that each connection carries; and the TLS of the sync's socket
//! (store-sync; design 5 to 7, 9).
//!
//! A store syncs only with its object, while its host is attached
//! (store-sync, "A store's backend follows host.toml"). The design's
//! Context names the claim that binds it, which the crate's code does
//! not, since the claim's name holds a tool's.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use livestore_sync::{InitialSyncOptions, OnBackendIdMismatch, OnSyncError, SyncOptions};
use livestore_sync_cf::make_ws_sync;
use livestore_sync_cf::transport::{upgrade_headers, ClientOptions, UpgradeHeaders};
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
/// `host.toml`'s origin where the file names the drive, and none with no
/// `host.toml` given or at its path, or where the file names other drives
/// alone. A `host.toml` that does not read refuses the opening, naming the
/// file and each refusal. The drive `local` never syncs, so its opening
/// reads no `host.toml` and gives no backend, whatever the file holds
/// (store-sync, "A host.toml that does not read refuses the opening").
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

/// The address of a store's sync at the cloud's `origin`: the Worker's
/// sync route, `/sync`, over `wss` for an `https` origin and `ws` for an
/// `http` one. LiveStore's client adds the store's id and the transport to
/// its query.
pub fn url_of(origin: &Origin) -> String {
    let origin = origin.as_str();
    if let Some(host) = origin.strip_prefix("https://") {
        format!("wss://{host}/sync")
    } else if let Some(host) = origin.strip_prefix("http://") {
        format!("ws://{host}/sync")
    } else {
        format!("{origin}/sync")
    }
}

/// The leader's sync options for a store of the backend `backend`.
///
/// With no backend, no failure of the leader is the network's, so the
/// leader stops and names its cause, and each commit then fails naming
/// it. With the cloud's object, LiveStore's Cloudflare backend syncs at
/// [`url_of`], with no payload and each upgrade's headers from
/// [`headers`]; it pulls live, the opening waits on no network, a failed
/// sync leaves the store open and is tried again on LiveStore's backoff,
/// and an object whose log is not the one the store synced with stops the
/// leader rather than drop the host's events (design 6).
pub(crate) fn leader_sync(
    backend: &Backend,
    store_id: &str,
    tokens: Option<Arc<dyn Tokens>>,
    halt: &Halt,
) -> SyncOptions {
    match (backend, tokens) {
        (Backend::Cloud { origin }, Some(tokens)) => SyncOptions {
            backend: Some(make_ws_sync(
                &url_of(origin),
                ClientOptions {
                    upgrade_headers: Some(headers(store_id, tokens, halt)),
                    ..ClientOptions::default()
                },
            )),
            live_pull: Some(true),
            initial_sync: InitialSyncOptions::Skip,
            on_sync_error: OnSyncError::Ignore,
            on_backend_id_mismatch: OnBackendIdMismatch::Shutdown,
            ..SyncOptions::default()
        },
        _ => SyncOptions {
            on_sync_error: OnSyncError::Shutdown,
            ..SyncOptions::default()
        },
    }
}

/// The provider of each upgrade's headers for the store `store_id`: before
/// each connection, the first and each one after, it asks `tokens` on
/// tokio's blocking pool, giving the token it holds, keeps the token
/// given, and answers `authorization: Bearer <token>`. The token lies in
/// its memory and in the upgrade alone. A refused ask, or a store that
/// `halt` says is shut, fails that connection, in words that hold no
/// token.
fn headers(store_id: &str, tokens: Arc<dyn Tokens>, halt: &Halt) -> UpgradeHeaders {
    let held: Arc<Mutex<Option<SyncToken>>> = Arc::default();
    let store_id = store_id.to_string();
    let halt = halt.clone();
    upgrade_headers(move || {
        let (tokens, held, store_id, halt) =
            (tokens.clone(), held.clone(), store_id.clone(), halt.clone());
        async move {
            if halt.halted() {
                return Err(
                    format!("the store {store_id} is shut, so its sync asks for no token").into(),
                );
            }
            let holding = held.lock().unwrap_or_else(PoisonError::into_inner).clone();
            let asked = store_id.clone();
            let given = tokio::task::spawn_blocking(move || tokens.token(&asked, holding, &halt))
                .await
                .map_err(|error| {
                    format!("the ask for a sync token of {store_id} did not end: {error}")
                })?
                .map_err(|why| format!("no sync token of {store_id}: {why}"))?;
            let authorization = format!("Bearer {}", given.token());
            *held.lock().unwrap_or_else(PoisonError::into_inner) = Some(given);
            Ok(vec![("authorization".to_string(), authorization)])
        }
    })
}

/// Installs `ring`'s provider as the process's default `rustls` provider
/// where none is installed, so LiveStore's socket reaches a `wss://`
/// origin though a tool's build also holds another provider. A provider
/// that the tool installed first stays (design 9).
pub(crate) fn install_tls() {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        // A provider installed meanwhile by another thread is as good.
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
}
