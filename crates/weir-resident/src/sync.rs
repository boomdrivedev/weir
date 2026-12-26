//! How a store syncs with the cloud: which backend it has, the address it
//! syncs at, the sync token that each connection carries, how long the
//! sync keeps the cloud's refusal of its token, which it keeps in the
//! store's sync health, how a failed pull or push is tried again, the
//! watch on LiveStore's backend, and the TLS setup for the sync's socket.
//!
//! A store syncs only with its own object in the cloud, through one of two
//! ways that its tool gives when it opens the store: `host.toml`, while
//! the file names the store's drive and lists the store among the drive's
//! stores, or, for the account's ledger copy, while the file names its
//! account, with sync tokens that the host's key asks for; or a sync of
//! the tool's own, the cloud's origin, the principal as which it syncs and
//! a source of sync tokens, with no `host.toml` and no key. Otherwise it
//! has no backend and nothing leaves the host. Every drive takes its
//! backend by that rule, whatever its id
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
//! the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
//! a-drive-is-the-same-with-or-without-the-cloud,
//! a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
//!
//! weir asks the tool's source for a token only where the token that the
//! sync holds is due, as `weir-attach` asks the cloud for an attached host
//! (a-sync-token-is-renewed-five-minutes-before-its-end). A failure of
//! either source is kept by one rule: the cloud's refusal of the ask stops
//! the asks for an hour, and each other failure fails its own connection
//! alone, and an ask of the tool's for the drive's registry follows the same
//! rule (a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour).
//!
//! The watch wraps the backend of a store's sync, passes each call to it,
//! and keeps the last failure of a connection, of an item of a pull, of a
//! push and of a ping in the store's sync health, in the error's own words
//! at the time of the store's clock. A server's answer to a push that it
//! is ahead is no failure, since the sync pulls and pushes again after it.
//! Where the cloud's object refuses a push, the watch keeps the refusal in
//! the health too, naming the refused event and the cloud's words, until a
//! push of one event or more goes through. The refused events wait on the
//! store, and LiveStore's leader sends them again on its backoff until the
//! object takes them
//! (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend,
//! a-refused-push-waits-on-its-copy-and-is-shown).
//!
//! The watch keeps the object's last answer to a push in the health too:
//! that it took the push, that it is ahead of it, or that it refused it.
//! Where the object answers that it is ahead, LiveStore's leader holds the
//! push's events until its live pull brings the events after the store's
//! head, and it pulls nothing of its own. A live pull that the object
//! never sends them, as one that the object lost or listed after their
//! push, would hold them for ever. So the watch ends each pull at the
//! object's answer that it is ahead, as one that did not reach the object,
//! and the leader pulls the events after its head after its backoff,
//! rebases its waiting events on them and pushes them again.
//!
//! The leader counts a pushed event as waiting until its pull brings it
//! back, and such a live pull never brings back a push that the object
//! took either. So where no pull brings back the last event of a push that
//! the object took within [`TAKEN_COMES_BACK_WITHIN`], the watch ends each
//! pull as well, and the leader pulls from its head, which holds the event
//! (a-push-that-meets-a-server-ahead-pulls-again-from-the-stores-head).
//!
//! The watch keeps the object's head in the health too, as the object
//! answers each pull when it begins: the number of the last event of the
//! pull's first answer that says how many events remain after it, or the
//! pull's cursor where that answer holds none, and that count. The object
//! numbers its log's events one after another, so that is the number of
//! its last event. The copy has caught up once LiveStore's leader, and the
//! session whose tables the tool reads, hold the object's events up to
//! that head, as LiveStore's own pull brings them
//! (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
//!
//! The watch holds the store's sync from the leader's boot: while the hold
//! is not gone, each connection, pull, push and ping of the leader's waits,
//! and the watch opens no socket, so no event enters the store from the
//! object and none leaves; the store's shut ends each wait. The opening
//! lets the hold go at once where its tool gives no ledger head, where the
//! store's history holds the ledger's head, and where a copy holds none of
//! its object's events. A copy behind the ledger's head proves its
//! restored history first: its proof, on the store's tracker, takes the
//! backend that the watch wraps through the watch's slot, so its calls
//! carry the store's own sync token on the leader's own socket, pulls the
//! object's events after the restored head past the hold, with no live
//! pull, and passes none to the leader. Where the restored events, then
//! the object's, give the ledger head's root at its size, the hold goes,
//! and the leader pulls, rebases its waiting events and pushes them; where
//! they do not, the hold stays while the store is open. A try of the proof
//! that does not reach the object is the sync's last error, and the proof
//! tries again on LiveStore's backoff
//! (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
//! an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff).

use std::fmt;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::task::{Context, Poll};
use std::time::Duration;

use futures::{FutureExt, Stream, StreamExt};
use livestore_core::GlobalEvent;
use livestore_sync::{
    constructor, BackendMetadata, BackendOverride, Backoff, ConnectError, InitialSyncOptions,
    IsOfflineError, OnBackendIdMismatch, OnSyncError, PageInfo, PingError, PullCursor, PullError,
    PullOptions, PullResItem, PullStream, PushError, Random, StdRandom, Supports, SyncBackend,
    SyncBackendConstructor, SyncOptions, UnknownError,
};
use livestore_sync_cf::transport::{upgrade_headers, ClientOptions, UpgradeHeaders};
use time::OffsetDateTime;
use tokio::sync::watch;
use url::Url;
use weir_attach::{
    read_attachment, sync_token, CallError, CallLabels, Failure, KeyStore, Origin, SyncToken,
};
use weir_bounded::{Halt, TRY_FOR};

use crate::health::Memory;
use crate::hosts::{telling, OpeningFacts, Telling};
use crate::store::{DriveId, OpenError, StoreName};
use crate::tasks::Panicked;

/// How long a store's sync keeps the cloud's refusal of its sync token, and
/// asks for no token, before it asks again.
pub const REFUSAL_KEPT_FOR: Duration = Duration::from_secs(60 * 60);

/// How long the store's pull has to bring back the last event of a push
/// that the object took, before the watch ends each pull so that the
/// leader pulls again from its head. The object sends a push's page to
/// each live pull before it answers the push, so a pull that the object
/// lists brings the event back at once.
pub const TAKEN_COMES_BACK_WITHIN: Duration = Duration::from_secs(5);

/// The words with which the watch ends a pull, so that the leader pulls
/// again from its head.
const PULLS_AGAIN: &str = "the object holds events that the store's pull has not brought, so the sync pulls again from the store's head";

/// A store's backend. It is decided when the store opens and does not
/// change while the store stays open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// No backend: nothing in the store leaves the host.
    None,
    /// The store's object in the cloud at `origin`, synced as `host`.
    Cloud {
        /// The cloud's origin, as `host.toml` records it.
        origin: Origin,
        /// The host that `host.toml` attaches, `hst-` and 32 lowercase hex
        /// digits: the id that the cloud mints for the host, and the
        /// principal as which the store's sync token acts
        /// (an-agent-acts-as-a-principal-of-its-own).
        host: String,
    },
    /// The store's object in the cloud at `origin`, synced with the sync
    /// tokens that its tool gives, as `principal`, with no `host.toml`
    /// (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity,
    /// a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    Given {
        /// The cloud's origin, as the tool gives it.
        origin: Origin,
        /// The principal as which the cloud takes the tool's tokens, as
        /// the tool names it (an-agent-acts-as-a-principal-of-its-own).
        principal: String,
    },
}

/// Where a store's sync gets its tokens: the seam between the sync and the
/// cloud. A store syncs through `host.toml`, whose source is
/// [`AttachedTokens`], or through the sync that its tool gives, whose
/// source is the tool's own. Before each connection, the sync awaits its
/// ask on the store's runtime, as a future and not as a blocking task,
/// with the store's id, the token the sync already holds, and the store's
/// halt, which is set once the store shuts, so the shut ends an ask in
/// flight (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
/// a-halt-can-be-awaited-on-tokios-notify). The ask is a boxed future, so
/// a source of tokens stays a trait object.
///
/// weir asks a tool's own source only where the token that the sync holds
/// is due, or is for another store, and refuses a token that the source
/// gives for another store
/// (a-sync-token-is-renewed-five-minutes-before-its-end).
pub trait Tokens: Send + Sync {
    /// A sync token for the store `store_id`, given `held`, the token the
    /// sync already holds, ended at once by `halt`. On failure, the error
    /// is a `weir-attach` error, whose message contains no part of a
    /// token, a statement or a key; a tool's own source gives the cloud's
    /// typed refusal of its ask as [`Failure::Refused`]. Both sources'
    /// failures are kept by one rule: if the error is the cloud's refusal
    /// of the ask, the sync asks for no token for [`REFUSAL_KEPT_FOR`]; any
    /// other error leaves LiveStore's backoff to ask again
    /// (a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour).
    fn token<'a>(
        &'a self,
        store_id: &'a str,
        held: Option<SyncToken>,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<SyncToken, CallError>> + Send + 'a>>;
}

/// Sync tokens for an attached host, from `weir-attach`'s sync token call,
/// awaited on the store's runtime. It uses the system clock's time and the
/// host attached by the `host.toml` at its path, and signs with the key
/// that its key store keeps. A resident makes that store with its own
/// [`Children`](crate::children::Children), so the key's read is a child of
/// the resident and blocks no thread of its runtime
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds). The call tries again under weir's one policy
/// (weirs-retry-policy-is-the-familys-backon), and the store's shut ends
/// it, in a try or in a wait.
pub struct AttachedTokens {
    host_toml: PathBuf,
    keys: Arc<dyn KeyStore + Send + Sync>,
    labels: CallLabels,
}

impl AttachedTokens {
    /// Tokens for the host attached by the `host.toml` at `host_toml`,
    /// whose key is in `keys`, requested with the call labels `labels`.
    pub fn new(
        host_toml: &Path,
        keys: Arc<dyn KeyStore + Send + Sync>,
        labels: CallLabels,
    ) -> AttachedTokens {
        AttachedTokens {
            host_toml: host_toml.to_path_buf(),
            keys,
            labels,
        }
    }
}

impl fmt::Debug for AttachedTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AttachedTokens")
            .field("host_toml", &self.host_toml)
            .field("labels", &self.labels)
            .finish_non_exhaustive()
    }
}

impl Tokens for AttachedTokens {
    /// Returns `held` if it is for this store and not yet due for renewal.
    /// Otherwise asks the cloud under weir's policy, each try within the
    /// remote-call limit, and `halt` ends the ask at once, the read of the
    /// host's key among it. A `Busy` failure
    /// is one weir tried again already, and LiveStore's backoff asks again
    /// at the next connection.
    fn token<'a>(
        &'a self,
        store_id: &'a str,
        held: Option<SyncToken>,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<SyncToken, CallError>> + Send + 'a>> {
        Box::pin(sync_token(
            &self.labels,
            &self.host_toml,
            self.keys.as_ref(),
            store_id,
            held,
            OffsetDateTime::now_utc(),
            halt,
        ))
    }
}

/// The source of a store's sync tokens that a sync of the tool's own
/// gives, as the store's sync asks it: the tool's source, asked only where
/// the token that the sync holds is due. Where the held token is for the
/// store and not due by [`SyncToken::due`] at the system clock's time, it
/// gives that token back and asks the tool's source nothing. Otherwise it
/// asks the tool's source, giving the held token and the store's halt. So
/// weir keeps the rule of when a token is renewed, as `weir-attach` keeps
/// it for an attached host, and no tool writes it again
/// (a-sync-token-is-renewed-five-minutes-before-its-end).
///
/// A token that the tool's source gives for another store fails the ask
/// with [`CallError::Given`], in words that name both stores and no part of
/// the token, as `weir-attach` refuses the Worker's token of another store.
/// So the sync holds no such token, keeps no refusal, and asks again at the
/// next connection.
pub(crate) struct GivenTokens {
    tokens: Arc<dyn Tokens>,
}

impl GivenTokens {
    /// The tool's source `tokens`, asked only where the held token is due.
    pub(crate) fn new(tokens: Arc<dyn Tokens>) -> GivenTokens {
        GivenTokens { tokens }
    }
}

impl Tokens for GivenTokens {
    fn token<'a>(
        &'a self,
        store_id: &'a str,
        held: Option<SyncToken>,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<SyncToken, CallError>> + Send + 'a>> {
        match held {
            Some(held) if held.store() == store_id && !held.due(OffsetDateTime::now_utc()) => {
                Box::pin(std::future::ready(Ok(held)))
            }
            held => {
                let asked = self.tokens.token(store_id, held, halt);
                Box::pin(async move {
                    let given = asked.await?;
                    if given.store() != store_id {
                        return Err(CallError::Given(format!(
                            "the tool's source gave a sync token of the store {}, and the ask was for {store_id}",
                            given.store()
                        )));
                    }
                    Ok(given)
                })
            }
        }
    }
}

/// What a tool on an attached host passes when it opens a store: the path
/// of `host.toml`, which names the drives that sync, and where the store's
/// sync tokens come from.
#[derive(Clone)]
pub struct Attached {
    /// The path of `host.toml`.
    pub host_toml: PathBuf,
    /// Where the store's sync tokens come from.
    pub tokens: Arc<dyn Tokens>,
}

impl fmt::Debug for Attached {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attached")
            .field("host_toml", &self.host_toml)
            .finish_non_exhaustive()
    }
}

/// What a tool passes when it opens a store with a sync of its own, in
/// place of `host.toml`: the cloud's origin, the principal as which the
/// cloud takes the tool's tokens, and where the store's sync tokens come
/// from. weir reads no `host.toml` and no key for it
/// (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity,
/// a-store-syncs-with-its-object-while-host-toml-names-its-drive).
#[derive(Clone)]
pub struct Given {
    /// The cloud's origin.
    pub origin: Origin,
    /// The principal as which the cloud takes the tool's tokens, against
    /// which the commit checks each event that names its maker
    /// (an-agent-acts-as-a-principal-of-its-own).
    pub principal: String,
    /// Where the store's sync tokens come from.
    pub tokens: Arc<dyn Tokens>,
}

impl fmt::Debug for Given {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Given")
            .field("origin", &self.origin)
            .field("principal", &self.principal)
            .finish_non_exhaustive()
    }
}

/// The backend for the store `name` of the drive `drive`, opened with
/// `attached`, the path of `host.toml`, or with `given`, a sync of the
/// tool's own. An opening that gives both is refused, naming both, as a
/// store syncs through one of them. Every drive takes its backend by the
/// same rule, whatever its id
/// (a-drive-is-the-same-with-or-without-the-cloud).
///
/// With `given`, the backend is the cloud's object at its origin, synced
/// as its principal, and no `host.toml` is read
/// (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
///
/// With `attached`, it is the cloud's object at `host.toml`'s origin,
/// synced as the host that the file attaches, where the file makes the
/// store sync, as [`Attachment::syncs`](weir_attach::Attachment::syncs)
/// answers: a store of a drive where the file names the drive and lists
/// the store among its stores, and the ledger's copy, opened with the
/// account's id in place of `drive`, where the file names that account
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
/// the-ledgers-copy-opens-as-the-store-ledger-of-its-account). There is no
/// backend when no file is at the path, when the file names only other
/// drives, when the drive lists no stores or not the store, or when the
/// ledger's copy is of another account. A `host.toml` that cannot be read
/// makes the open fail, naming the file and each problem. With neither,
/// there is no backend.
pub(crate) fn backend_of(
    name: &StoreName,
    drive: &DriveId,
    attached: Option<&Attached>,
    given: Option<&Given>,
) -> Result<Backend, OpenError> {
    let attached = match (attached, given) {
        (Some(attached), Some(given)) => {
            return Err(OpenError::AttachedAndGiven {
                host_toml: attached.host_toml.clone(),
                origin: given.origin.clone(),
            })
        }
        (None, Some(given)) => {
            return Ok(Backend::Given {
                origin: given.origin.clone(),
                principal: given.principal.clone(),
            })
        }
        (None, None) => return Ok(Backend::None),
        (Some(attached), None) => attached,
    };
    match read_attachment(&attached.host_toml).map_err(OpenError::Attachment)? {
        Some(attachment) if attachment.syncs(name.as_str(), drive.as_str()) => Ok(Backend::Cloud {
            origin: attachment.cloud_origin,
            host: attachment.host_id,
        }),
        _ => Ok(Backend::None),
    }
}

/// The address at which a store syncs with the cloud at `origin`: the path
/// `/sync`, formed the way `weir-attach` forms every socket's address,
/// over `wss` for an `https` origin and `ws` for an `http` one
/// (weir-attach-forms-the-address-of-each-socket-at-the-clouds-origin).
/// An address that does not parse is refused, naming the origin.
/// LiveStore's client adds the store's id and the transport to the query
/// string.
pub fn url_of(origin: &Origin) -> Result<Url, OpenError> {
    Url::parse(&origin.socket_address("/sync")).map_err(|error| OpenError::Origin {
        origin: origin.as_str().to_string(),
        why: error.to_string(),
    })
}

/// The leader's sync options for a store with the backend `backend`, with
/// the memory of its sync's health and the store's own source of tokens,
/// which each take of its ledger head asks too, where the backend is the
/// cloud's object, or a refusal naming the cloud's origin when its address
/// does not parse. `tokens` is the source of the store's sync tokens that its
/// opening gives: `host.toml`'s, or the tool's own, which the sync asks
/// through [`GivenTokens`], so only where the token it holds is due
/// (a-sync-token-is-renewed-five-minutes-before-its-end). Both backends
/// sync alike, at the same address, under the same retries, watch and
/// memory of the health.
///
/// Where the leader stops on a fault of its own, such as a materializer
/// that fails or a disk that is full, it records the cause, whatever the
/// backend, and each commit that waits on it and each later commit fails
/// with that cause
/// (a-stores-leader-records-its-cause-and-pulls-again-after-a-failed-pull).
///
/// With the cloud's object as backend, the backend that `make` makes from
/// the sync's address and its client options syncs at [`url_of`], with no
/// payload, taking each upgrade's headers from [`headers`], which keeps
/// its failures and its refusal in the memory made here, at the store's
/// opening; a store's opening gives `livestore-sync-cf`'s `make_ws_sync`.
/// [`tried_again`] changes that backend, and the watch of [`watched`]
/// wraps the backend it gives, so the watch keeps in the same memory each
/// failure as the leader meets it. It pulls live. Opening the store does
/// not wait for the network. A failed pull or push leaves the store open,
/// and LiveStore tries it again on its own backoff. If the cloud's object
/// holds a different log from the one the store synced with, the leader
/// stops rather than drop the host's events
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive). The
/// watch ends each pull at the object's answer to a push that it is ahead,
/// and where no pull brings back a push that the object took, so the
/// leader pulls again from its head, rebases and pushes again, and
/// it opens the socket again once it closes, until the store's `halt`
/// (a-push-that-meets-a-server-ahead-pulls-again-from-the-stores-head).
///
/// Where the opening gives `facts`, each upgrade to an object that
/// `host.toml` names carries what the host says of itself, and
/// [`telling`] gives the cloud each change of it
/// ([`hosts`](crate::hosts)). A sync of the tool's own takes none.
///
/// Opening each connection (TCP connect, TLS and upgrade) times out at
/// `TRY_FOR` and then fails like any socket that cannot open, so a server
/// that accepts the connection but never answers cannot stall the sync
/// (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
pub(crate) fn leader_sync(
    backend: &Backend,
    store_id: &str,
    tokens: Option<Arc<dyn Tokens>>,
    facts: Option<OpeningFacts>,
    halt: &Halt,
    make: impl FnOnce(&str, ClientOptions) -> SyncBackendConstructor,
) -> Result<(SyncOptions, Option<Synced>), OpenError> {
    let (origin, tokens) = match (backend, tokens) {
        (Backend::Cloud { origin, .. }, Some(tokens)) => (origin, tokens),
        (Backend::Given { origin, .. }, Some(tokens)) => (
            origin,
            Arc::new(GivenTokens::new(tokens)) as Arc<dyn Tokens>,
        ),
        _ => {
            let sync = SyncOptions {
                on_sync_error: OnSyncError::Shutdown,
                ..SyncOptions::default()
            };
            return Ok((sync, None));
        }
    };
    let memory = Memory::new(halt);
    let source = Arc::new(TokenSource::new(tokens));
    let hold = SyncHold(Arc::new(watch::channel(Hold::Held).0));
    let told = facts
        .filter(|_| matches!(backend, Backend::Cloud { .. }))
        .map(|facts| {
            Telling::new(
                store_id,
                origin,
                facts,
                source.clone(),
                memory.clone(),
                halt,
                hold.0.subscribe(),
            )
        });
    let (filled, made) = watch::channel(None);
    let backend = make(
        url_of(origin)?.as_str(),
        ClientOptions {
            upgrade_headers: Some(headers_from(
                store_id,
                source.clone(),
                told.clone(),
                halt,
                memory.clone(),
            )),
            connect_timeout: Some(TRY_FOR),
            ..ClientOptions::default()
        },
    );
    let sync = SyncOptions {
        backend: Some(watched(
            memory.clone(),
            halt,
            Holds {
                hold: hold.0.subscribe(),
                made: Arc::new(filled),
            },
            tried_again(match &told {
                Some(told) => telling(told.clone(), backend),
                None => backend,
            }),
        )),
        live_pull: Some(true),
        initial_sync: InitialSyncOptions::Skip,
        on_sync_error: OnSyncError::Shutdown,
        on_backend_id_mismatch: OnBackendIdMismatch::Shutdown,
        ..SyncOptions::default()
    };
    Ok((
        sync,
        Some(Synced {
            memory,
            source,
            holding: Holding { hold, made },
            telling: told,
        }),
    ))
}

/// What a store with the cloud as its backend keeps of its sync from its
/// opening: the memory of its health, its own source of sync tokens, and
/// the hold on its sync with the backend that LiveStore made.
pub(crate) struct Synced {
    pub(crate) memory: Arc<Memory>,
    pub(crate) source: Arc<TokenSource>,
    pub(crate) holding: Holding,
    /// What the sync tells the cloud of the host, where its tool gave facts.
    pub(crate) telling: Option<Arc<Telling>>,
}

/// The hold on a store's sync
/// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it). While
/// it is not gone, the watch's `connect`, `pull`, `push` and `ping` each
/// wait, and [`kept_open`] opens no socket, so no connection of the
/// leader's opens, no pull of the leader's takes an event and no push
/// leaves. Each wait ends at the store's halt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hold {
    /// The sync waits, from the leader's boot, until the opening or the
    /// proof lets it go.
    Held,
    /// The sync goes on as any sync does.
    Gone,
    /// The proof refused the restore: the sync stays held while the store
    /// is open.
    Refused,
}

/// The hold on a store's sync, which the opening and the proof move, and
/// the backend that LiveStore made, wrapped by the watch, which the watch
/// gives here when it makes it, so that the proof calls it past the hold
/// on the leader's own socket and token.
pub(crate) struct Holding {
    pub(crate) hold: SyncHold,
    pub(crate) made: watch::Receiver<Option<Weak<dyn SyncBackend>>>,
}

/// The hold on a store's sync, as the opening and the proof move it.
#[derive(Clone)]
pub(crate) struct SyncHold(Arc<watch::Sender<Hold>>);

impl SyncHold {
    /// Ends the hold, so the sync goes on as any sync does, where the proof
    /// has not refused the restore.
    pub(crate) fn let_go(&self) {
        self.0.send_if_modified(|hold| {
            let held = *hold == Hold::Held;
            if held {
                *hold = Hold::Gone;
            }
            held
        });
    }

    /// Keeps the sync held while the store is open, as its proof refused the
    /// restore.
    pub(crate) fn refuse(&self) {
        self.0.send_replace(Hold::Refused);
    }
}

/// What the watch reads of the hold: the hold, and where it gives the
/// backend that it wraps.
#[derive(Clone)]
pub(crate) struct Holds {
    hold: watch::Receiver<Hold>,
    made: Arc<watch::Sender<Option<Weak<dyn SyncBackend>>>>,
}

/// Waits until `hold` is gone, and answers true, or until `halt` is set or
/// the hold's sender is gone, and answers false.
async fn gone(mut hold: watch::Receiver<Hold>, halt: &Halt) -> bool {
    tokio::select! {
        () = halt.wait() => false,
        gone = hold.wait_for(|hold| *hold == Hold::Gone) => gone.is_ok(),
    }
}

/// The failure of a call of the watch that the store's shut ended while
/// its sync was held.
fn shut_while_held() -> IsOfflineError {
    IsOfflineError {
        cause: "the store shut while its sync was held".to_string(),
    }
}

/// The backend that `make` makes, changed so that the leader can stop with
/// its cause on a fault of its own and still try each failure of the sync
/// again.
///
/// LiveStore's leader records the cause of a stop only under
/// `OnSyncError::Shutdown`, and that option also stops it on a pull that
/// fails with an unknown error and on a pull or a push that panics. So
/// this backend gives such a pull as one that did not reach the object,
/// which the leader pulls again after its backoff, as it pushes again
/// after a failed push; and it gives a push that panics as a push that
/// failed, which the leader pushes again. An error that names a different
/// log is kept, and stops the leader
/// (a-stores-leader-records-its-cause-and-pulls-again-after-a-failed-pull).
fn tried_again(make: SyncBackendConstructor) -> SyncBackendConstructor {
    constructor(move |args| {
        let made = make(args);
        async move {
            let backend = BackendOverride::new(made.await?)
                .pull(|backend, cursor, options| pulled_again(backend.pull(cursor, options)))
                .push(|backend, batch| {
                    let pushed = AssertUnwindSafe(backend.push(batch)).catch_unwind();
                    async move {
                        pushed.await.unwrap_or_else(|panic| {
                            Err(PushError::Unknown(UnknownError::with_note(
                                panicked(panic),
                                "the sync's push panicked",
                            )))
                        })
                    }
                    .boxed()
                });
            Ok(Arc::new(backend) as Arc<dyn SyncBackend>)
        }
    })
}

/// `pulls`, with each unknown error and a panic given as a failure to
/// reach the object, which the leader tries again on its backoff.
fn pulled_again(pulls: PullStream) -> PullStream {
    let offline = |cause: String| PullError::IsOffline(IsOfflineError { cause });
    AssertUnwindSafe(pulls)
        .catch_unwind()
        .map(move |pulled| match pulled {
            Ok(Err(PullError::Unknown(error))) => Err(offline(error.to_string())),
            Ok(pulled) => pulled,
            Err(panic) => Err(offline(format!(
                "the sync's pull panicked: {}",
                panicked(panic)
            ))),
        })
        .boxed()
}

/// The words of a panic in the sync's pull or push.
fn panicked(panic: Box<dyn std::any::Any + Send>) -> String {
    Panicked::of(panic)
        .words()
        .unwrap_or("no words")
        .to_string()
}

/// Whether `error` is the cloud's refusal of the ask: the Worker answered
/// a status under 500 with one of its typed refusals, such as a key it
/// refuses or a drive the host does not serve. A failure that did not
/// reach the Worker, one stopped at its limit, a busy answer, an answer of
/// 500 or more, an answer that weir does not read, and a failure on the
/// host before the call are not.
fn refused_by_the_cloud(error: &CallError) -> bool {
    matches!(error.failure(), Some(Failure::Refused { status, .. }) if *status < 500)
}

/// Locks the token that a store's sync holds, even if a thread panicked
/// while holding the lock.
fn held(held: &Mutex<Option<SyncToken>>) -> MutexGuard<'_, Option<SyncToken>> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A store's own source of sync tokens and the token its sync holds, which
/// each upgrade of its socket, each take of its ledger head and each ask
/// for its drive's registry ask alike, by one rule: the held token while it
/// is for the store and not due, and otherwise the source's next
/// (a-sync-token-is-renewed-five-minutes-before-its-end).
pub(crate) struct TokenSource {
    tokens: Arc<dyn Tokens>,
    holding: Mutex<Option<SyncToken>>,
}

impl TokenSource {
    /// The source `tokens`, holding no token yet.
    pub(crate) fn new(tokens: Arc<dyn Tokens>) -> TokenSource {
        TokenSource {
            tokens,
            holding: Mutex::new(None),
        }
    }

    /// A sync token of the store `store_id`, given the token held, ended
    /// at once by `halt`; the token given is held from then on.
    pub(crate) async fn token(&self, store_id: &str, halt: &Halt) -> Result<SyncToken, CallError> {
        let kept = held(&self.holding).clone();
        let given = self.tokens.token(store_id, kept, halt).await?;
        *held(&self.holding) = Some(given.clone());
        Ok(given)
    }
}

/// A sync token of the store `store_id`, by the one rule of each ask that a
/// connection of its sync or its tool makes. While `memory` keeps the
/// cloud's refusal of an earlier ask, it gives the refusal's words and asks
/// nothing. Otherwise it asks `source`, which gives the token held or holds
/// the one given, ended at once by `halt`. A failure is the last error in
/// `memory`, in words that name the store and hold no part of a token, and
/// the cloud's refusal ([`refused_by_the_cloud`]) is kept there too, so that
/// no ask goes until [`REFUSAL_KEPT_FOR`] after it, whichever ask met it
/// (a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour,
/// a-sync-token-is-renewed-five-minutes-before-its-end).
pub(crate) async fn token_of(
    store_id: &str,
    source: &TokenSource,
    memory: &Memory,
    halt: &Halt,
) -> Result<SyncToken, String> {
    if let Some(refusal) = memory.refusal() {
        return Err(refusal);
    }
    source.token(store_id, halt).await.map_err(|error| {
        let why = error.to_string();
        if refused_by_the_cloud(&error) {
            memory.refuse(format!(
                "the sync of {store_id} asks for no token for an hour after the cloud's refusal: {why}"
            ));
        }
        let words = format!("no sync token of {store_id}: {why}");
        memory.failed(words.clone());
        words
    })
}

/// [`headers_from`] a source of `tokens` of its own, which holds no token
/// yet, as a test of the provider makes one.
#[cfg(test)]
pub(crate) fn headers(
    store_id: &str,
    tokens: Arc<dyn Tokens>,
    halt: &Halt,
    memory: Arc<Memory>,
) -> UpgradeHeaders {
    let source = Arc::new(TokenSource::new(tokens));
    headers_from(store_id, source, None, halt, memory)
}

/// Supplies the upgrade headers for each connection of the store
/// `store_id`. Before every connection, the first and each reconnection,
/// it awaits its ask of `source`, the store's own source of tokens, by the
/// rule of [`token_of`], in the
/// header provider's future, on the
/// store's runtime and with no blocking task, passing the token it holds
/// and the store's `halt`; it keeps the token it gets back, and returns the
/// header `authorization: Bearer <token>`, and after it the header of what
/// `telling` says of the host as it stands then, where the store has one. The token exists only in this
/// memory and in the upgrade request. The store's shut sets `halt`, which
/// ends an ask in flight at once
/// (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy).
///
/// A failed request, or a store that `halt` marks as shut, fails that
/// connection with a message that contains no token. Each failed request
/// is the last error in `memory`, the store's sync health, in words that
/// name the store. Where the cloud refused the request
/// ([`refused_by_the_cloud`]), for example because it refuses the host's
/// key or the drive, the provider keeps the refusal in `memory` too, and
/// fails each connection with it, asking for no token, until
/// [`REFUSAL_KEPT_FOR`] after the refusal; the next connection after that
/// asks again (a-host-has-no-runner). Any other failure stops no ask: it
/// is the last error alone, and LiveStore's backoff asks again at the next
/// connection
/// (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff,
/// a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour).
///
/// Each take of the store's ledger head asks `source` too, so it shares
/// the token held (a-sync-token-is-renewed-five-minutes-before-its-end).
pub(crate) fn headers_from(
    store_id: &str,
    source: Arc<TokenSource>,
    telling: Option<Arc<Telling>>,
    halt: &Halt,
    memory: Arc<Memory>,
) -> UpgradeHeaders {
    let store_id = store_id.to_string();
    let halt = halt.clone();
    upgrade_headers(move || {
        let (source, telling, memory, store_id, halt) = (
            source.clone(),
            telling.clone(),
            memory.clone(),
            store_id.clone(),
            halt.clone(),
        );
        async move {
            if halt.halted() {
                return Err(
                    format!("the store {store_id} is shut, so its sync asks for no token").into(),
                );
            }
            let given = token_of(&store_id, &source, &memory, &halt).await?;
            let authorization = format!("Bearer {}", given.token());
            let mut headers = vec![("authorization".to_string(), authorization)];
            headers.extend(telling.map(|telling| telling.carry()));
            Ok(headers)
        }
    })
}

/// The constructor of LiveStore's backend that `make` constructs, each
/// backend it makes wrapped in the watch, which keeps its failures and the
/// object's answers in `memory`, holds each of its calls while `holds`
/// holds the sync, gives the backend that it wraps to `holds`, and keeps
/// its socket open until `halt` is set ([`kept_open`]).
pub(crate) fn watched(
    memory: Arc<Memory>,
    halt: &Halt,
    holds: Holds,
    make: SyncBackendConstructor,
) -> SyncBackendConstructor {
    let halt = halt.clone();
    Arc::new(move |args| {
        let (made, memory, halt, holds) = (make(args), memory.clone(), halt.clone(), holds.clone());
        Box::pin(async move {
            let inner = made.await?;
            holds.made.send_replace(Some(Arc::downgrade(&inner)));
            let connected = inner.is_connected();
            let watched = Arc::new(Watched {
                inner,
                memory,
                again: Arc::new(watch::channel(0).0),
                pulled: Arc::new(watch::channel(0).0),
                hold: holds.hold.clone(),
                halt: halt.clone(),
            });
            tokio::spawn(kept_open(
                Arc::downgrade(&watched),
                connected,
                holds.hold,
                halt,
            ));
            Ok(watched as Arc<dyn SyncBackend>)
        })
    })
}

/// Keeps a store's socket open while the store is open: once the socket is
/// closed, the watch opens it again after LiveStore's backoff with jitter,
/// a second at first and at most 30 seconds, until it is open. It stops
/// once `halt` is set at the store's shut, or the backend is gone.
///
/// LiveStore's Rust client opens its socket again only when its leader
/// pulls or pushes, and its leader waits for the socket to be open before
/// it pushes, and before it takes a page of its pull that came. A socket
/// that closes as a page comes leaves the leader waiting for a connection
/// that nothing opens, with its events unpushed for ever. LiveStore's
/// TypeScript client opens its socket again on its own, and so does the
/// watch. Each connection carries a fresh sync token, and each failed one
/// is the last error, as for any other connection
/// (a-push-that-meets-a-server-ahead-pulls-again-from-the-stores-head,
/// an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff). It
/// opens no socket while `hold` holds the sync
/// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
async fn kept_open(
    backend: Weak<Watched>,
    mut connected: watch::Receiver<bool>,
    hold: watch::Receiver<Hold>,
    halt: Halt,
) {
    if !gone(hold, &halt).await {
        return;
    }
    let backoff = Backoff::default();
    let mut attempt: u32 = 0;
    loop {
        tokio::select! {
            () = halt.wait() => return,
            closed = connected.wait_for(|open| !*open) => if closed.is_err() {
                return;
            },
        }
        attempt = attempt.saturating_add(1);
        let pause = backoff
            .delay(attempt)
            .mul_f64(StdRandom.next_between(0.8, 1.2));
        tokio::select! {
            () = halt.wait() => return,
            () = tokio::time::sleep(pause) => {}
        }
        if !*connected.borrow() {
            let Some(backend) = backend.upgrade() else {
                return;
            };
            tokio::select! {
                () = halt.wait() => return,
                _ = backend.connect() => {}
            }
        }
        if *connected.borrow() {
            attempt = 0;
        }
    }
}

/// LiveStore's backend of a store's sync, watched: each call passes to the
/// backend it wraps, and each failure of a connection, of an item of a
/// pull, of a push but a server's answer that it is ahead, and of a ping
/// is the last error in `memory`. A push takes the names of its events
/// before it passes on. Where its failure is the cloud's refusal
/// ([`refusal_of`]), `memory` keeps the refusal beside the last error, and
/// a push of one event or more that goes through drops it. A push of no
/// event says nothing of a refused one, and no other call drops it
/// (a-refused-push-waits-on-its-copy-and-is-shown).
///
/// `memory` keeps the object's head as each pull's first answer that says
/// how many events remain gives it, and the object's answer to each push
/// of one event or more that reaches it: that it took the push, that it is
/// ahead of it, or the refusal. Each answer that it is ahead moves `again`,
/// and so does each push that the object took whose last event no pull
/// passed on within [`TAKEN_COMES_BACK_WITHIN`]. Each pull that began
/// before `again` moved ends at once, as one that did not reach the
/// object, so the leader pulls again from its head after its backoff
/// (a-push-that-meets-a-server-ahead-pulls-again-from-the-stores-head).
///
/// While `hold` holds the store's sync, each call waits before it passes
/// on, and the store's `halt` ends the wait as a call that did not reach
/// the object (a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
struct Watched {
    inner: Arc<dyn SyncBackend>,
    memory: Arc<Memory>,
    /// How many times the watch asked the leader to pull again from its
    /// head.
    again: Arc<watch::Sender<u64>>,
    /// The highest number of an event that a pull passed on.
    pulled: Arc<watch::Sender<i64>>,
    /// The hold on the store's sync.
    hold: watch::Receiver<Hold>,
    /// The store's halt, which ends each wait on the hold.
    halt: Halt,
}

/// A call of a backend, as LiveStore's trait of a backend gives it.
type Call<T, E> = Pin<Box<dyn Future<Output = Result<T, E>> + Send>>;

impl SyncBackend for Watched {
    fn connect(&self) -> Call<(), ConnectError> {
        let (inner, memory) = (self.inner.clone(), self.memory.clone());
        let (hold, halt) = (self.hold.clone(), self.halt.clone());
        Box::pin(async move {
            if !gone(hold, &halt).await {
                return Err(shut_while_held().into());
            }
            inner
                .connect()
                .await
                .inspect_err(|error| memory.failed(error.to_string()))
        })
    }

    fn pull(&self, cursor: Option<PullCursor>, options: PullOptions) -> PullStream {
        let mut told = self.again.subscribe();
        let again = async move {
            // The sender lives as long as the watch, which outlives each
            // pull it gives; a sender gone ends no pull.
            if told.changed().await.is_err() {
                std::future::pending::<()>().await;
            }
        };
        let from = cursor
            .as_ref()
            .map_or(0, |cursor| cursor.event_sequence_number);
        let (inner, hold, halt) = (self.inner.clone(), self.hold.clone(), self.halt.clone());
        let held = futures::stream::once(async move {
            if gone(hold, &halt).await {
                inner.pull(cursor, options)
            } else {
                futures::stream::iter([Err(PullError::IsOffline(shut_while_held()))]).boxed()
            }
        })
        .flatten()
        .boxed();
        Box::pin(Pulled {
            inner: held,
            memory: self.memory.clone(),
            pulled: self.pulled.clone(),
            again: Some(Box::pin(again)),
            head: Some(from),
        })
    }

    fn push(&self, batch: Vec<GlobalEvent>) -> Call<(), PushError> {
        let pushed: Vec<String> = batch.iter().map(|event| event.name.clone()).collect();
        let last = batch.iter().map(|event| event.seq_num).max();
        let (inner, memory, again, pulled) = (
            self.inner.clone(),
            self.memory.clone(),
            self.again.clone(),
            self.pulled.clone(),
        );
        let (hold, halt) = (self.hold.clone(), self.halt.clone());
        Box::pin(async move {
            if !gone(hold, &halt).await {
                return Err(shut_while_held().into());
            }
            let answer = inner.push(batch).await;
            match &answer {
                Ok(()) if !pushed.is_empty() => {
                    memory.pushed();
                    memory.answered(took(pushed.len()));
                    if let Some(last) = last {
                        tokio::spawn(comes_back(last, pulled, again));
                    }
                }
                Ok(()) => {}
                Err(PushError::ServerAhead(error)) => {
                    memory.answered(format!(
                        "the object is ahead of the push ({error}), so the sync pulls again from the store's head"
                    ));
                    again.send_modify(|asked| *asked += 1);
                }
                Err(error) => {
                    // The refusal is kept before the failure, so a health
                    // that shows a push's failure shows its refusal too.
                    if let Some(refused) = refusal_of(error, &pushed) {
                        memory.answered(format!("the object refused the push: {}", refused.reason));
                        memory.refused(refused.event, refused.reason);
                    }
                    memory.failed(error.to_string());
                }
            }
            answer
        })
    }

    fn ping(&self) -> Call<(), PingError> {
        let (inner, memory) = (self.inner.clone(), self.memory.clone());
        let (hold, halt) = (self.hold.clone(), self.halt.clone());
        Box::pin(async move {
            if !gone(hold, &halt).await {
                return Err(shut_while_held().into());
            }
            inner
                .ping()
                .await
                .inspect_err(|error| memory.failed(error.to_string()))
        })
    }

    fn is_connected(&self) -> watch::Receiver<bool> {
        self.inner.is_connected()
    }

    fn metadata(&self) -> BackendMetadata {
        self.inner.metadata()
    }

    fn supports(&self) -> Supports {
        self.inner.supports()
    }
}

/// Waits for a pull to pass on the event numbered `last`, the last of a
/// push that the object took, as `pulled` counts them, and moves `again`
/// where none has within [`TAKEN_COMES_BACK_WITHIN`], so that each pull
/// ends and the leader pulls again from its head.
async fn comes_back(last: i64, pulled: Arc<watch::Sender<i64>>, again: Arc<watch::Sender<u64>>) {
    let mut seen = pulled.subscribe();
    let back = tokio::time::timeout(TAKEN_COMES_BACK_WITHIN, seen.wait_for(|seen| *seen >= last));
    if back.await.is_err() {
        again.send_modify(|asked| *asked += 1);
    }
}

/// The object's answer that it took a push of `count` events, in weir's
/// words.
fn took(count: usize) -> String {
    let events = if count == 1 { "event" } else { "events" };
    format!("the object took the push of {count} {events}")
}

/// A pull of a watched backend: each item passes as it comes, each failed
/// one is the last error in `memory`, and the highest number of an event
/// that it passes on moves `pulled`. Its first answer that says how many
/// events remain gives `memory` the object's head ([`object_head`]). Once
/// `again` is ready, at the watch's first ask to pull again after the pull
/// began, the pull ends with a failure to reach the object, which is no
/// error of the sync's, so the leader pulls again from its head.
struct Pulled {
    inner: PullStream,
    memory: Arc<Memory>,
    pulled: Arc<watch::Sender<i64>>,
    /// Ready at the watch's first ask to pull again after the pull began;
    /// none once the pull has ended at it.
    again: Option<Pin<Box<dyn Future<Output = ()> + Send>>>,
    /// The number of the last event before the pull's next answer: the
    /// cursor's at first, then the last of each answer's events. None once
    /// an answer has given the object's head.
    head: Option<i64>,
}

/// The object's head, as an answer to a pull gives it: the number of the
/// answer's last event, or `before`, the number of the last event before
/// the answer where it holds none, and the count of the events that the
/// answer says remain after it. None where the answer does not say how
/// many remain.
pub(crate) fn object_head(before: i64, answer: &PullResItem) -> Option<i64> {
    let last = answer
        .batch
        .iter()
        .map(|item| item.event_encoded.seq_num)
        .max()
        .unwrap_or(before)
        .max(before);
    match answer.page_info {
        PageInfo::NoMore => Some(last),
        PageInfo::MoreKnown { remaining } => {
            Some(last.saturating_add(i64::try_from(remaining).unwrap_or(i64::MAX)))
        }
        PageInfo::MoreUnknown => None,
    }
}

impl Stream for Pulled {
    type Item = Result<PullResItem, PullError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let Some(again) = self.again.as_mut() else {
            return Poll::Ready(None);
        };
        if again.as_mut().poll(cx).is_ready() {
            self.again = None;
            return Poll::Ready(Some(Err(PullError::IsOffline(IsOfflineError {
                cause: PULLS_AGAIN.to_string(),
            }))));
        }
        let polled = self.inner.as_mut().poll_next(cx);
        match &polled {
            Poll::Ready(Some(Err(error))) => self.memory.failed(error.to_string()),
            Poll::Ready(Some(Ok(item))) => {
                let highest = item
                    .batch
                    .iter()
                    .map(|item| item.event_encoded.seq_num)
                    .max();
                if let Some(before) = self.head {
                    self.head = match object_head(before, item) {
                        Some(head) => {
                            self.memory.object_answered(head);
                            None
                        }
                        None => Some(highest.map_or(before, |highest| highest.max(before))),
                    };
                }
                if let Some(highest) = highest {
                    self.pulled.send_if_modified(|seen| {
                        let higher = highest > *seen;
                        if higher {
                            *seen = highest;
                        }
                        higher
                    });
                }
            }
            _ => {}
        }
        polled
    }
}

/// The cloud's refusal of a push, as the watch reads it from the push's
/// failure: the name of the event that the cloud refused, and the cloud's
/// words, which name it and say why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Refused {
    /// The refused event's name, as the push names it.
    pub(crate) event: String,
    /// The cloud's words.
    pub(crate) reason: String,
}

/// How LiveStore's client opens each text of a server's answer in the
/// failure's words.
const TEXT_OPENS: &str = "String(\"";

/// The cloud's refusal in `error`, the failure of a push whose events are
/// named `pushed`, or none where the failure is no refusal.
///
/// The cloud's object refuses a push at the first event that fails its
/// checks, with words that begin with that event's name and say why.
/// LiveStore's sync server sends those words in its unknown error, and
/// LiveStore's Rust client gives that error to its caller as its debug form
/// of the server's answer, in which each text stands as `String("…")` in
/// Rust's escapes. LiveStore's clients stay as they are, at weir's pin
/// (a-refused-push-waits-on-its-copy-and-is-shown), so weir reads the
/// cloud's words from that form. A pin that renders the answer another way
/// hides a refusal, and never shows a wrong one
/// (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend).
///
/// Only an unknown error with no note is read: a failure that reached no
/// object is LiveStore's offline error, and a push that weir's retries
/// failed on a panic carries a note. The first text that begins with the
/// name of a pushed event and a space is the cloud's words. Where no text
/// does, as when the object cannot check the push now, there is no refusal.
pub(crate) fn refusal_of(error: &PushError, pushed: &[String]) -> Option<Refused> {
    let PushError::Unknown(UnknownError { cause, note: None }) = error else {
        return None;
    };
    texts(cause).find_map(|text| {
        let event = pushed.iter().find(|name| {
            text.strip_prefix(name.as_str())
                .is_some_and(|after| after.starts_with(' '))
        })?;
        Some(Refused {
            event: event.clone(),
            reason: text,
        })
    })
}

/// Each text that `words` holds as `String("…")`, in order, read back from
/// Rust's escapes. The reading stops at a text with no closing quote or
/// with an escape that Rust does not write.
fn texts(words: &str) -> impl Iterator<Item = String> + '_ {
    let mut rest = words;
    std::iter::from_fn(move || {
        let start = rest.find(TEXT_OPENS)? + TEXT_OPENS.len();
        let (text, after) = unescaped(&rest[start..])?;
        rest = after;
        Some(text)
    })
}

/// The text at the start of `quoted` up to its closing quote, read back
/// from the escapes of Rust's debug form of a text, and what follows the
/// quote.
fn unescaped(quoted: &str) -> Option<(String, &str)> {
    let mut text = String::new();
    let mut chars = quoted.char_indices();
    while let Some((at, letter)) = chars.next() {
        match letter {
            '"' => return Some((text, &quoted[at + 1..])),
            '\\' => text.push(match chars.next()?.1 {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '0' => '\0',
                'u' => {
                    let hex = chars.as_str().strip_prefix('{')?.split_once('}')?.0;
                    let code = u32::from_str_radix(hex, 16).ok()?;
                    chars.by_ref().take(hex.len() + 2).for_each(drop);
                    char::from_u32(code)?
                }
                escaped @ ('\\' | '"' | '\'') => escaped,
                _ => return None,
            }),
            letter => text.push(letter),
        }
    }
    None
}

/// Installs `ring` as the process's default `rustls` crypto provider if
/// none is installed yet, so LiveStore's socket can reach a `wss://`
/// origin even when a tool's build includes another provider. A provider
/// that the tool installed first is kept
/// (weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite).
pub(crate) fn install_tls() {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        // If another thread installed a provider in the meantime, that one
        // serves just as well.
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
}
