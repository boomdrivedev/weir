//! A tool's store for one drive on its host: the store's id, its folder in
//! the tool's data folder or state folder, its single leader, its client
//! id, commits, and shutdown
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident). The
//! account's ledger copy opens the same way, as the store [`LEDGER`] with
//! the account's id in place of a drive's. A store of a drive syncs while
//! `host.toml` names its drive and lists the store, and the ledger's copy
//! while `host.toml` names its account
//! (the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
//! a-store-syncs-with-its-object-while-host-toml-names-its-drive).
//!
//! A tool gives weir both its folders, and a store lives in
//! `stores/<store id>/` of one of them, where LiveStore's leader keeps the
//! event log and the state. A new store is made in the data folder where
//! it has no backend, as a history that only its host holds, and in the
//! state folder where the cloud's object is its backend, as a copy that
//! the cloud gives back
//! (a-history-that-only-its-host-holds-lives-in-the-data-folder). A store
//! opens where it lies, in the data folder and else in the state folder,
//! whatever its backend, so a drive that joins the cloud keeps its store
//! where it lies, with nothing moved
//! (a-drive-joins-the-cloud-by-turning-on-its-sync). weir moves, copies
//! and removes no store's folder. Opening the store takes the folder's
//! `leader.lock` and holds it until the store shuts, so only one process
//! leads the store (each-tool-keeps-its-own-store-for-each-drive).
//! LiveStore runs the store as tasks on the tool's tokio runtime, and one
//! task on the tool's tracker owns the shutdown
//! (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
//! Shutdown returns only once the folder's locks are free, so the store
//! can be opened again straight away. An opening that meets LiveStore's
//! lock still held, as a forked child's copy can keep it, waits for it as
//! shutdown does, within the same bound
//! (a-stores-open-looks-at-livestores-lock-as-its-end-does).
//!
//! A commit checks each of its events before LiveStore takes any of them,
//! so that a fault is refused on the host and never waits on the copy as a
//! refused push: its size and its name, then each text and each key for a
//! secret, whose line and form the refusal names, and for a path of the computer or a
//! folder that the tool knows, but in a field that the tool names for a path
//! or for words that somebody wrote for others, then its arguments and its
//! maker against the store as the cloud speaks it, and last the tool's own
//! check ([`check`](crate::check), [`Opening::fields`])
//! (a-refused-push-waits-on-its-copy-and-is-shown,
//! no-tool-repeats-a-secret-or-a-private-name).
//! [`OpenStore::commit`] is the one writer of a tool's event that is of no
//! thing of its queues. An event of a thing is written by its queue
//! ([`queues`](crate::queues)), with the same check.
//!
//! The tool's commits and those of its callers, which the resident serves
//! ([`serve`](crate::serve)), take turns, each until the leader holds its
//! events on disk and the session, whose tables the tool reads, has
//! followed. The store's shut takes the turn too, so a commit that is being
//! written ends first. A caller's commit is numbered for the leader's head
//! and pushed to the leader itself, which takes it only at that head, so a
//! commit that names the last event its caller read writes nothing where
//! another event came in between
//! (each-resident-serves-its-stores-to-a-caller-on-the-host).
//!
//! A tool reads the events of its store's log by name, in the log's order,
//! with each one's number, name and arguments
//! ([`OpenStore::events`]). The log is the same whatever tables the
//! tool's schema keeps, so a reader of a store's events reads them alike
//! in every tool's copy.
//!
//! A tool gives its build at each opening, and weir adds to the store's
//! schema the table [`BUILD_TABLE`], with no row and the build's name as
//! its one column's default. LiveStore names a store's tables file by a
//! fingerprint of its tables, that default among them, so it keeps one
//! tables file for each build, and a new build's opening builds the tables
//! again from the store's own log, before any read, and deletes the other
//! build's file
//! (every-copy-of-a-stores-tables-names-the-build-that-filled-them,
//! a-copy-names-its-build-by-the-default-of-an-empty-build-table). weir
//! gives LiveStore no snapshot of tables and deletes no event, so a store's
//! tables on its host come from its own log alone
//! (compaction-moves-old-events-to-the-archive).
//!
//! An account's ledger copy whose backend is the cloud's object takes its
//! ledger's signed head when its tool asks
//! ([`OpenStore::take_ledger_head`]): it checks the head that the snapshot
//! ask answers under the cloud's key, against the copy's origin, the
//! snapshot's event and its own synced events, and takes it only where it
//! extends the last head taken
//! (a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
//! a-hosts-snapshot-ask-cuts-its-account-ledger). The last head taken lies
//! in the copy's folder, its note as the cloud signed it, written whole as
//! the client id is, so it survives the store's shut and a new opening,
//! and the store's one leader is its one writer. A head refused is named
//! in the take's answer and in the store's health
//! (a-refused-push-waits-on-its-copy-and-is-shown). A tool reads the last
//! head taken ([`OpenStore::ledger_head`]) and the copy's synced events
//! under it, held again to its root ([`OpenStore::under_ledger_head`]),
//! the one boundary of every read of the ledger
//! (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool,
//! a-key-event-counts-only-with-its-domains-proof). The take and the two
//! reads are weir-resident's, the one weir crate that keeps state
//! (the-residents-skeleton-is-the-one-weir-crate-that-keeps-state).
//!
//! An open store gives its head ([`OpenStore::head`]): the size and the
//! root of the tree over its history, its events that its object took for
//! a synced store and every event of its log for a store with no backend,
//! which its tool writes into the ledger after each write
//! (each-store-writes-its-signed-head-into-the-ledger). A tool gives at
//! each opening the newest head that the host's copy of its ledger holds
//! for the store, and the event of its store that records a loss
//! ([`Opening::ledger_head`], [`Opening::lost`]). Where it gives a head,
//! the opening judges the store's history against it before it returns,
//! with the judge of [`restored`](crate::restored): a history whose events
//! give another root at the head's size is shut and refused, and a store
//! with no backend that is behind the head commits one loss entry, the
//! tool's event with weir's fields, through its own commit, and answers it
//! from [`OpenStore::loss`]
//! (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
//! weir-alone-spells-a-restored-historys-loss-entry).

use std::fmt;
use std::fs::{File, OpenOptions, TryLockError};
#[cfg(test)]
use std::future::Future;
use std::io;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures::stream::BoxStream;
use futures::StreamExt;
use livestore::adapter::InMemoryAdapter;
#[cfg(test)]
use livestore::session::PullFn;
use livestore::store::make_shutdown_deferred;
use livestore::{create_store, ClientSession, PullItem, Store, StoreOptions};
use livestore_core::{Event, Payload, SeqNum, SyncState};
use livestore_schema::{Column, EventInput, SchemaBuilder, Table};
use livestore_sqlite::db::same_position;
use livestore_sqlite::helper::with_savepoint;
use livestore_sqlite::{materialize_event, state, EventQuery, LeaderDb};
use livestore_sync::{
    Leader, LeaderPushError, Params, RejectedPushError, ShutdownCause, Storage,
    SyncBackendConstructor,
};
use livestore_sync_cf::make_ws_sync;
use livestore_sync_cf::transport::ClientOptions;
use serde_json::Value;
use tokio::sync::watch;
use tokio::time::{timeout, timeout_at, Instant};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{DriveRegistry, HostFacts, Origin};
use weir_bounded::Halt;
use weir_instance::{Checkers as _, Refused};
use weir_tree::TreeHash;

use crate::check::{Against, CheckedEvents, Fields, HeldCheckers, Misfit, Spoken, Unfit};
use crate::closed::{ByItself, Closed};
use crate::health::{CaughtUp, CloudSync, Heads, Memory, NotCaughtUp, SyncFailure, SyncHealth};
use crate::hosts::{self, ConnectedHosts, Connection, HostsError, OpeningFacts, Telling};
use crate::ledger_head::{HeadAt, HeadError, HeadTake};
use crate::registry::{self, RegistryError};
use crate::restored::{self, Loss, RestoreRefusal};
use crate::sync::{
    backend_of, install_tls, leader_sync, Attached, Backend, Given, Holding, SyncHold, TokenSource,
};

/// The name of the store whose copy is the account's ledger, `ledger`. It
/// opens through [`Opening::ledger`] with the account's id in place of a
/// drive's, so its id is `ledger_<account>`
/// (the-ledgers-copy-opens-as-the-store-ledger-of-its-account).
pub use weir_attach::LEDGER;

/// The class of an account's ledger's object, as the cloud names it, as in
/// the origin of each of its signed heads, `<domain>/Ledger/<store id>`
/// (a-hosts-snapshot-ask-cuts-its-account-ledger).
pub const LEDGER_CLASS: &str = "Ledger";

/// The folder, in the tool's data folder and in its state folder, that
/// holds its stores, one subfolder per store, named by the store's id
/// (a-history-that-only-its-host-holds-lives-in-the-data-folder).
pub const STORES: &str = "stores";

/// The lock file that a store's leader holds in the store's folder while
/// the store is open.
pub const LEADER_LOCK: &str = "leader.lock";

/// The lock that LiveStore's leader holds on the event log while it leads
/// the store: the event log's file name with `.lock` added.
pub const EVENT_LOG_LOCK: &str = "eventlog.db.lock";

/// The file in a store's folder that keeps its client id.
pub const CLIENT_ID: &str = "client-id";

/// The table that weir adds to every store's schema, with no row and one
/// column, `name`, whose default is the tool's build's name
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
pub const BUILD_TABLE: &str = "build";

/// The session id used by every opening. A session is one process's use of
/// the store's single client, and each opening starts a new session.
pub const SESSION: &str = "resident";

/// How long a commit waits for its turn, and then for the store's leader
/// to write its events to disk. A caller's commit takes both within it.
pub const HELD_WITHIN: Duration = Duration::from_secs(30);

/// How long shutdown waits for a commit that is being written to end.
pub const COMMIT_ENDS_WITHIN: Duration = Duration::from_secs(5);

/// How long shutdown waits for LiveStore to release the store's databases
/// and its lock on the event log, and how long an opening waits for that
/// lock where it finds it held. After that, shutdown releases the store's
/// own lock anyway and reports it, and the opening refuses. A clone of the
/// store that the tool still holds keeps them open, and a child process
/// forked meanwhile holds a copy of the lock until it starts its program.
/// On macOS, under heavy file syncs, the lock can stay held for up to about
/// a second after that child starts its program, and after it has ended.
pub const RELEASED_WITHIN: Duration = Duration::from_secs(5);

/// How often shutdown, or an opening, checks again on what it waits for:
/// on tokio's clock for the store's databases, and on the system clock for
/// LiveStore's lock, which another process can hold.
const LOOKS_EVERY: Duration = Duration::from_millis(10);

/// A store's name, in the one form that weir-drive-id owns and an adapter's
/// declaration of its trigger takes too (a-rule-two-tools-apply-has-one-owner).
pub use weir_drive_id::StoreName;

impl From<weir_drive_id::NotAStoreName> for OpenError {
    fn from(refusal: weir_drive_id::NotAStoreName) -> OpenError {
        OpenError::Name(refusal.name)
    }
}

/// A drive's id, in the one form that weir-drive-id owns and the host's
/// `host.toml` files take too (a-rule-two-tools-apply-has-one-owner).
pub use weir_drive_id::DriveId;

impl From<weir_drive_id::NotADriveId> for OpenError {
    fn from(refusal: weir_drive_id::NotADriveId) -> OpenError {
        OpenError::Drive(refusal.drive)
    }
}

/// The id of the store `name` for the drive `drive`: `<name>_<drive>`
/// (a-store-of-a-drive-is-named-by-its-store-and-its-drive).
pub fn store_id(name: &StoreName, drive: &DriveId) -> String {
    format!("{}_{}", name.as_str(), drive.as_str())
}

/// A tool's build: its revision and what built it, the two parts of the
/// line that the tool prints after its name for `--version`, which its
/// build script gives. Its name names the code that fills a store's tables
/// on a host
/// (a-stores-build-is-a-digest-of-the-code-that-fills-its-tables,
/// a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    revision: String,
    built_by: String,
}

impl Build {
    /// The build of the revision `revision`, built by `built_by`, as the
    /// tool's build script gives them
    /// (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
    /// An opening checks it before it makes a folder.
    pub fn new(revision: &str, built_by: &str) -> Build {
        Build {
            revision: revision.to_string(),
            built_by: built_by.to_string(),
        }
    }

    /// The build's name, `revision <revision>, built by <built by>`, the
    /// same words that the tool prints after its own name
    /// (a-stores-build-is-a-digest-of-the-code-that-fills-its-tables).
    pub fn name(&self) -> String {
        format!("revision {}, built by {}", self.revision, self.built_by)
    }

    /// Takes the build where neither its revision nor its built by is
    /// empty, which names no code, or holds a `'`, which LiveStore writes
    /// unescaped into the table's definition, or a control character,
    /// which breaks the one line of its name. Else it refuses with
    /// [`OpenError::Build`], naming the build.
    pub(crate) fn fits(&self) -> Result<(), OpenError> {
        let unfit = |part: &str, text: &str| {
            if text.is_empty() {
                Some(format!("its {part} is empty"))
            } else if text.contains('\'') {
                Some(format!("its {part} holds a `'`"))
            } else if text.chars().any(char::is_control) {
                Some(format!("its {part} holds a control character"))
            } else {
                None
            }
        };
        match unfit("revision", &self.revision).or_else(|| unfit("built by", &self.built_by)) {
            None => Ok(()),
            Some(why) => Err(OpenError::Build {
                name: self.name(),
                why,
            }),
        }
    }
}

/// Why a store did not open. Each variant names what was refused: the
/// name, the drive, the file or the folder.
#[derive(Debug)]
pub enum OpenError {
    /// The store's name is not one the cloud accepts.
    Name(String),
    /// The drive is not a valid drive id.
    Drive(String),
    /// The tool's build is not one that names a store's tables: its
    /// revision or its built by is empty, or holds a `'` or a control
    /// character
    /// (a-stores-build-is-a-digest-of-the-code-that-fills-its-tables,
    /// a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
    /// Nothing was made and no lock was taken.
    Build {
        /// The build's name, `revision <revision>, built by <built by>`.
        name: String,
        /// Why the build does not fit.
        why: String,
    },
    /// The tool's schema holds a table named [`BUILD_TABLE`] of its own,
    /// which weir adds to every store
    /// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
    /// Nothing was made and no lock was taken.
    BuildTable,
    /// The tool names a field that may hold a path of the computer and gives
    /// a way to sync, whether or not the store syncs now. Nothing was made
    /// and no lock was taken.
    PathsSync {
        /// The store's id.
        store: String,
    },
    /// A `host.toml` exists at the path the tool gave but cannot be read.
    /// The error names the file and each problem.
    Attachment(weir_attach::AttachmentError),
    /// No sync address can be formed from the cloud's origin.
    Origin {
        /// The origin, as `host.toml` records it.
        origin: String,
        /// Why the address could not be formed.
        why: String,
    },
    /// The tool gave both the path of a `host.toml` and a sync of its own,
    /// and a store syncs through one of them
    /// (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity,
    /// a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    /// Nothing was made and no lock was taken.
    AttachedAndGiven {
        /// The path of `host.toml` that the tool gave.
        host_toml: PathBuf,
        /// The cloud's origin of the sync that the tool gave.
        origin: Origin,
    },
    /// Another leader holds the store in this folder.
    Held(PathBuf),
    /// LiveStore's lock on the event log was still held when the opening's
    /// time ran out, as a child process that this process forked holds a
    /// copy of it, or held one a moment ago. The opening released the
    /// store's own lock.
    LiveStoreHeld {
        /// The store's folder.
        folder: PathBuf,
        /// How long the opening waited.
        within: Duration,
    },
    /// The folder, its lock or its client id could not be created or read,
    /// or weir could not tell whether the folder is there.
    Folder {
        /// The store's folder, or the folder that weir looked for.
        folder: PathBuf,
        /// What went wrong.
        why: String,
    },
    /// LiveStore could not open the store in its folder.
    LiveStore {
        /// The store's folder.
        folder: PathBuf,
        /// LiveStore's error message.
        why: String,
    },
    /// The store's history holds the ledger head's size, and its events
    /// give another root there, so the ledger's head does not cover it. The
    /// opening shut the store before it synced or took a commit, and its
    /// lock went
    /// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
    Unextended {
        /// The store's id.
        store: String,
        /// The ledger's head that the tool gave.
        ledger: HeadAt,
        /// The root that the store's events give at the head's size.
        root: TreeHash,
    },
    /// The store has no backend and holds fewer events than the ledger
    /// head's size, so it lost the events after its restored head, and its
    /// tool names no event that records a loss. The opening committed
    /// nothing and shut the store, and its lock went
    /// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
    /// weir-alone-spells-a-restored-historys-loss-entry).
    Unrecorded {
        /// The store's id.
        store: String,
        /// The store's head at its opening.
        restored: HeadAt,
        /// The ledger's head that the tool gave.
        ledger: HeadAt,
    },
    /// The entry that records a restored history's loss was refused: the
    /// tool's maker of its input or the store's check refused it, or the
    /// commit failed. The opening committed nothing and shut the store,
    /// and its lock went.
    Entry {
        /// The store's id.
        store: String,
        /// The name of the tool's event of a loss.
        event: String,
        /// The words of the refusal: the check's, or the commit's.
        why: String,
    },
    /// The store's log did not read when the opening judged it against the
    /// ledger's head. The opening shut the store, and its lock went.
    Log {
        /// The store's id.
        store: String,
        /// SQLite's words, as LiveStore gives them.
        why: String,
    },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenError::Name(name) => {
                weir_drive_id::NotAStoreName { name: name.clone() }.fmt(f)
            }
            OpenError::Drive(drive) => weir_drive_id::NotADriveId {
                drive: drive.clone(),
            }
            .fmt(f),
            OpenError::Build { name, why } => {
                // A control character of the name is written escaped, so
                // the refusal stays one line.
                let name: String = name
                    .chars()
                    .map(|c| {
                        if c.is_control() {
                            c.escape_default().to_string()
                        } else {
                            c.to_string()
                        }
                    })
                    .collect();
                write!(
                    f,
                    "the build `{name}` is not one that names a store's tables, as {why}: a revision and a built by, each not empty, with no `'` and no control character"
                )
            }
            OpenError::BuildTable => write!(
                f,
                "the store's schema holds a table `{BUILD_TABLE}` of its own, and weir adds the table `{BUILD_TABLE}` to every store, with the name of its tool's build"
            ),
            OpenError::PathsSync { store } => write!(
                f,
                "the store {store} did not open, as its tool names a field that may hold a path of the computer and gives a way to sync, and a store that can sync sends what it holds"
            ),
            OpenError::Attachment(error) => {
                write!(f, "the store did not open, as host.toml does not read:\n{error}")
            }
            OpenError::Origin { origin, why } => write!(
                f,
                "the cloud's origin `{origin}` gives no address of a store's sync: {why}"
            ),
            OpenError::AttachedAndGiven { host_toml, origin } => write!(
                f,
                "the store did not open, as its tool gave both the host.toml at {} and a sync of its own with the cloud at {origin}, and a store syncs through one of them",
                host_toml.display()
            ),
            OpenError::Held(folder) => write!(
                f,
                "another leader holds the store at {}",
                folder.display()
            ),
            OpenError::LiveStoreHeld { folder, within } => write!(
                f,
                "LiveStore's lock {EVENT_LOG_LOCK} in the store at {} was still held after {} seconds, so the store did not open",
                folder.display(),
                within.as_secs()
            ),
            OpenError::Folder { folder, why } => {
                write!(f, "the store at {}: {why}", folder.display())
            }
            OpenError::LiveStore { folder, why } => write!(
                f,
                "LiveStore could not open the store at {}: {why}",
                folder.display()
            ),
            OpenError::Unextended {
                store,
                ledger,
                root,
            } => write!(
                f,
                "the store {store} did not open, as the ledger's head at size {} with the root {} does not cover its history, whose events give the root {root} at size {}",
                ledger.size, ledger.root, ledger.size
            ),
            OpenError::Unrecorded {
                store,
                restored,
                ledger,
            } => write!(
                f,
                "the store {store} did not open, as its history, restored at size {} with the root {}, is behind the ledger's head at size {} with the root {}, and its tool names no event that records the events it lost; nothing was committed",
                restored.size, restored.root, ledger.size, ledger.root
            ),
            OpenError::Entry { store, event, why } => write!(
                f,
                "the store {store} did not open, as the entry `{event}` that records the events its restored history lost was refused: {why}; nothing was committed"
            ),
            OpenError::Log { store, why } => write!(
                f,
                "the store {store} did not open, as its log did not read when it was judged against the ledger's head: {why}"
            ),
        }
    }
}

impl std::error::Error for OpenError {}

/// Why a commit failed. Each variant names the store.
#[derive(Debug)]
pub enum CommitError {
    /// An event of the commit does not fit the store as the cloud speaks
    /// it, so LiveStore took none of the commit's events. Its text and its
    /// debug form hold no argument's value.
    Unfit {
        /// The store's id.
        store: String,
        /// The event's place in the commit, counted from 1.
        at: usize,
        /// The event's name.
        event: String,
        /// Why the event does not fit.
        why: Unfit,
    },
    /// LiveStore refused the commit: the store is shut, or an event's
    /// materializer failed.
    Refused {
        /// The store's id.
        store: String,
        /// LiveStore's error message.
        why: String,
    },
    /// The store's leader stopped.
    Stopped {
        /// The store's id.
        store: String,
        /// Why the leader stopped.
        cause: String,
    },
    /// The commit's turn did not come in time: another commit to the store
    /// was still being written. LiveStore took none of its events.
    Busy {
        /// The store's id.
        store: String,
        /// The time it was given.
        within: Duration,
    },
    /// The leader did not write the commit's events to disk in time.
    Unheld {
        /// The store's id.
        store: String,
        /// The time it was given.
        within: Duration,
    },
    /// The store's proof refused its restore, so its sync stays held while
    /// it is open and it takes no commit; LiveStore took none of the
    /// commit's events
    /// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
    /// Boxed, so that a commit's answer stays small.
    Restore {
        /// The store's id.
        store: String,
        /// The refusal of the store's restore.
        refusal: Box<RestoreRefusal>,
    },
}

impl fmt::Display for CommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommitError::Unfit {
                store,
                at,
                event,
                why,
            } => write!(
                f,
                "the store `{store}` refused the commit, as its event `{at}`, `{event}`, {why}; LiveStore took none of its events"
            ),
            CommitError::Refused { store, why } => {
                write!(f, "the store {store} refused the commit: {why}")
            }
            CommitError::Stopped { store, cause } => write!(
                f,
                "the leader of the store {store} stopped, so it holds no commit: {cause}"
            ),
            CommitError::Busy { store, within } => write!(
                f,
                "the store {store} was still writing another commit after {} seconds, so LiveStore took none of this commit's events",
                within.as_secs()
            ),
            CommitError::Unheld { store, within } => write!(
                f,
                "the leader of the store {store} did not hold the commit within {} seconds",
                within.as_secs()
            ),
            CommitError::Restore { store, refusal } => write!(
                f,
                "the store {store} refused the commit, as {refusal}; LiveStore took none of its events"
            ),
        }
    }
}

impl std::error::Error for CommitError {}

/// Why [`OpenStore::commit_at`] wrote none of a commit's events, but for
/// [`CommitAtError::Unheld`], whose events may still be written. It holds
/// no argument's value and no words of LiveStore's or of a materializer's,
/// which can hold one (no-record-of-weirs-holds-a-secret).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum CommitAtError {
    /// The store is shut, or its shut has begun.
    Shut,
    /// The store's restored history was refused.
    Restore,
    /// An event does not fit the store as the cloud speaks it.
    Unfit(Misfit),
    /// The store's tables cannot take an event.
    Untaken {
        /// The event's place in the commit, counted from 1.
        at: usize,
        /// The event's name.
        event: String,
    },
    /// The store's last event is not the one that the commit names.
    Moved {
        /// The number of the store's last event.
        last: i64,
    },
    /// The time ran out before the leader was given an event.
    Busy,
    /// The leader has the events and did not say in time that it holds
    /// them.
    Unheld,
    /// The store's leader has stopped.
    Stopped,
}

/// Why a store's shutdown returned while a lock in its folder was still
/// held. The error names the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndError {
    /// LiveStore's lock on the event log was still held when shutdown's
    /// time ran out. Either the tool still holds a clone of the store, or a
    /// child process forked by this process holds a copy of the lock and
    /// has not yet started its program, or started it a moment ago.
    /// Shutdown released the store's own lock anyway.
    Held {
        /// The store's folder.
        folder: PathBuf,
        /// How long shutdown waited.
        within: Duration,
    },
}

impl fmt::Display for EndError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EndError::Held { folder, within } => write!(
                f,
                "LiveStore's lock {EVENT_LOG_LOCK} in the store at {} was still held after {} seconds, so the store's end let {LEADER_LOCK} go all the same",
                folder.display(),
                within.as_secs()
            ),
        }
    }
}

impl std::error::Error for EndError {}

/// An event of a store's log that its tool read by name: its number in the
/// log, its name and its arguments, as the log holds them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logged {
    /// The event's number in the store's log, LiveStore's global sequence
    /// number: an event later in the log has a higher one.
    pub number: i64,
    /// The event's name, `v<N>.<Name>`.
    pub name: String,
    /// The event's arguments, as the log holds them, which no check has
    /// read again. A tool reads them by the store's checkers
    /// ([`OpenStore::checkers`]).
    pub args: Value,
}

/// An event of a store's log that its version does not take, as
/// [`OpenStore::not_taken`] names it. It holds no argument of the event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotTaken {
    /// The event's number in the store's log, LiveStore's global sequence
    /// number.
    pub number: i64,
    /// The event's name, `v<N>.<Name>`.
    pub name: String,
    /// Why its version does not take it: each place that fails, with the
    /// keyword that it fails.
    pub why: Refused,
}

/// Why a store did not give the events of its log. Each variant names the
/// store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// The store is shut, so its log is not open to read.
    Shut {
        /// The store's id.
        store: String,
    },
    /// SQLite could not read the store's log.
    Log {
        /// The store's id.
        store: String,
        /// SQLite's words, as LiveStore gives them.
        why: String,
    },
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::Shut { store } => {
                write!(f, "the store `{store}` is shut, so its log gives no event")
            }
            ReadError::Log { store, why } => {
                write!(f, "the log of the store `{store}` does not read: {why}")
            }
        }
    }
}

impl std::error::Error for ReadError {}

/// How many events of a store's log one read of a page asks for: the size
/// of LiveStore's own pages of its log.
pub(crate) const PAGE: usize = 100;

/// The two folders of a tool, of which a store lies in one
/// (a-history-that-only-its-host-holds-lives-in-the-data-folder). Named
/// fields keep a call from swapping them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    /// The tool's data folder, which keeps what only its host holds: a new
    /// store with no backend is made in its `stores/`.
    pub data: PathBuf,
    /// The tool's state folder, which keeps what the cloud gives back: a
    /// new store with the cloud's object as its backend is made in its
    /// `stores/`.
    pub state: PathBuf,
}

/// What a tool passes to open its store for a drive: among it, both its
/// folders, of which the store lies in one
/// (a-history-that-only-its-host-holds-lives-in-the-data-folder), and,
/// beside the store's schema, the store as the cloud speaks it, against
/// which each commit's events are checked before LiveStore takes any of
/// them (a-refused-push-waits-on-its-copy-and-is-shown).
pub struct Opening {
    /// The tool's data folder and state folder, each of which can contain
    /// `stores/`.
    pub folders: Folders,
    /// The store's name.
    pub name: String,
    /// The drive's id, or, for the ledger's copy, the account's id
    /// (the-ledgers-copy-opens-as-the-store-ledger-of-its-account). A
    /// store of every drive takes its backend by one rule, from
    /// `host.toml` or from the tool's own sync, whatever the drive's id: a
    /// store of a drive syncs while `host.toml` names its drive and lists
    /// the store, and the ledger's copy while `host.toml` names its account
    /// (a-drive-is-the-same-with-or-without-the-cloud,
    /// a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub drive: String,
    /// The store's schema in LiveStore's form, not yet built: its events,
    /// its tables and each event's materializer, registered by
    /// [`materialize!`](crate::materialize!), so that an event that its type
    /// does not read shuts no store. weir adds the table
    /// [`BUILD_TABLE`] to it at the opening, and builds it
    /// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
    pub schema: SchemaBuilder,
    /// The store as the cloud speaks it: the names of the events that the
    /// cloud speaks, the store's builder of the checker of each event, and
    /// the field of each event that names its maker
    /// (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
    pub spoken: Spoken,
    /// What the tool says of its events' fields: those that may hold a path
    /// of the computer, those that hold an identifier, those that hold a name
    /// out of a repository, those that hold words that somebody wrote for
    /// others, the folders that it knows, and its own check. An opening that
    /// names a field in `paths` and gives `attached` or `given` too is
    /// refused, since a store that can sync sends what it holds. Words that
    /// somebody wrote for others may name a path there too.
    pub fields: Fields,
    /// The path of `host.toml` and where the store's sync tokens come
    /// from, or `None` for a tool that never syncs through `host.toml`.
    pub attached: Option<Attached>,
    /// A sync of the tool's own, in place of `host.toml`: the cloud's
    /// origin, the principal as which the store syncs, and where its sync
    /// tokens come from, or `None` for a tool that gives none. An opening
    /// that gives both this and `attached` is refused
    /// (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
    pub given: Option<Given>,
    /// What the host says of itself on the store's connection, where the
    /// store syncs through `host.toml`, or none for a tool that says nothing,
    /// whose connects are as they were. A store with no backend, or with a
    /// sync of the tool's own, leaves them out.
    pub facts: Option<OpeningFacts>,
    /// The tool's build, whose name the table [`BUILD_TABLE`] gives as its
    /// column's default, so that the store's tables file names the build
    /// that fills it
    /// (every-copy-of-a-stores-tables-names-the-build-that-filled-them).
    pub build: Build,
    /// The newest head that the host's copy of its ledger holds for the
    /// store, its size and its root, or none where it holds none: for a
    /// store with no backend, the newest head that this host wrote for the
    /// store's name and drive; for a store whose backend is the cloud's
    /// object, the newest head that its object wrote. The tool reads it
    /// through weir's reader of the ledger copy
    /// (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool,
    /// each-store-writes-its-signed-head-into-the-ledger). Where it is
    /// given, the opening judges the store's history against it before the
    /// store syncs or takes a commit; with none, it judges nothing
    /// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
    pub ledger_head: Option<HeadAt>,
    /// The event of the tool's store that records a restored history's
    /// loss, its name and the tool's maker of its input, or none where the
    /// tool names none
    /// (weir-alone-spells-a-restored-historys-loss-entry).
    pub lost: Option<Lost>,
    /// A step that a test runs with the store's leader after LiveStore
    /// copies the leader's tables into the store's session and before it
    /// reads the leader's head, so that the test forces the order in which
    /// the leader takes an event between the two.
    #[cfg(test)]
    pub(crate) between: Option<Between>,
    /// While it holds true, a test has the store's session take nothing
    /// from its leader, so that the session stays behind.
    #[cfg(test)]
    pub(crate) behind: Option<watch::Receiver<bool>>,
}

/// The event of a tool's store that records the events that a restored
/// history lost, as its tool names it at an opening: its name, by which
/// weir finds each earlier entry, and the tool's maker of its input, by
/// which weir commits the entry whose arguments it spells
/// (weir-alone-spells-a-restored-historys-loss-entry).
#[derive(Debug, Clone)]
pub struct Lost {
    /// The event's name `v<N>.<Name>`, as the tool's generated definition
    /// gives it
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    pub name: String,
    /// The tool's maker of an event's input from its name and its
    /// arguments, as the store's generated Rust reads an event and gives
    /// its input: `Event::read(name, args)` and then its `input`. LiveStore
    /// builds an event's input only from a typed event, so weir takes the
    /// tool's type of the entry to commit the arguments that it spells.
    /// weir has held the arguments, as it spells them, to the store's check
    /// before it calls the maker, so a field that the tool's event lacks
    /// refuses the entry, though the maker's read would leave it out. The
    /// maker's refusal refuses the entry too.
    pub input: fn(&str, Value) -> Result<EventInput, Refused>,
}

/// A step that a test runs with the store's leader, as
/// [`Opening::between`] runs it.
#[cfg(test)]
pub(crate) type Between = Arc<dyn Fn(&Leader) + Send + Sync>;

impl Opening {
    /// An opening of the store `name` for the drive `drive`, with the
    /// tool's data folder and state folder `folders`, the schema `schema`,
    /// the store as the cloud speaks it `spoken`, the tool's build `build`,
    /// nothing said of its fields, no `host.toml`, no sync of the tool's own,
    /// no ledger head and no event of a loss. weir adds the table [`BUILD_TABLE`] to the schema,
    /// whose one column's default is the build's name
    /// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
    pub fn new(
        folders: &Folders,
        name: &str,
        drive: &str,
        schema: SchemaBuilder,
        spoken: Spoken,
        build: Build,
    ) -> Opening {
        Opening {
            folders: folders.clone(),
            name: name.to_string(),
            drive: drive.to_string(),
            schema,
            spoken,
            fields: Fields::default(),
            attached: None,
            given: None,
            facts: None,
            build,
            ledger_head: None,
            lost: None,
            #[cfg(test)]
            between: None,
            #[cfg(test)]
            behind: None,
        }
    }

    /// An opening of the ledger's copy of the account `account`: the store
    /// [`LEDGER`] with the account's id in place of a drive's, so its id is
    /// `ledger_<account>`, with the tool's data folder and state folder
    /// `folders`, the schema `schema`, the store as the cloud speaks it
    /// `spoken`, the tool's build `build`, no `host.toml`, no sync of the
    /// tool's own, no ledger head and no event of a loss: the copy takes
    /// its ledger's heads as its take does, and no judge of a restored
    /// history reads it. weir adds the table [`BUILD_TABLE`] to the schema,
    /// whose one column's default is the build's name
    /// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
    /// Through a `host.toml`, it syncs where the file names the account,
    /// whatever its drives list
    /// (the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
    /// a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn ledger(
        folders: &Folders,
        account: &str,
        schema: SchemaBuilder,
        spoken: Spoken,
        build: Build,
    ) -> Opening {
        Opening::new(folders, LEDGER, account, schema, spoken, build)
    }
}

/// An open store: its id, its folder, its client id, its backend, the
/// store as the cloud speaks it with its principal, what its sync's health
/// is read from, LiveStore's store and leader until shutdown, and a handle
/// on the task that owns the shutdown.
pub struct OpenStore {
    id: String,
    folder: PathBuf,
    client_id: String,
    backend: Backend,
    spoken: Spoken,
    /// The checker of each event kind that it met while it is open.
    checkers: HeldCheckers,
    fields: Fields,
    /// The name of the event that records a restored history's loss, where
    /// the tool names one.
    lost: Option<String>,
    /// The principal as which it syncs with its backend in the cloud: the
    /// host that `host.toml` attaches, or the principal that its tool
    /// gives. None with no backend.
    principal: Option<String>,
    health: Option<HealthSources>,
    /// What its sync tells the cloud of the host, where it takes facts.
    telling: Option<Arc<Telling>>,
    /// The connection of its sync that stands.
    connection: watch::Receiver<Option<Connection>>,
    parts: Parts,
    /// It changes after each change of the session's sync state.
    moves: watch::Receiver<()>,
    shut: CancellationToken,
    /// Its end by LiveStore alone, where that came first.
    by_itself: Arc<ByItself>,
    ended: watch::Receiver<Ended>,
    /// The store's halt, set at its shut, which ends each of its calls.
    halt: Halt,
    /// The loss that the store's opening recorded, or none.
    loss: Option<Loss>,
    /// The turn of the commits to the store and of its shut.
    pub(crate) turn: Turn,
    /// The tool's tracker, which tracks each try of a caller's commit.
    tasks: TaskTracker,
    /// A call that a test runs in a caller's commit after the try of its
    /// events and before their push to the leader.
    #[cfg(test)]
    pub(crate) after_try: Option<AfterTry>,
    /// How a test has each commit of the tool's fail, while it has one.
    #[cfg(test)]
    pub(crate) fault: Mutex<Option<Fault>>,
    /// The time in which a test has a caller's commit answered.
    #[cfg(test)]
    pub(crate) answered_within: Duration,
}

/// How a test has a commit of the tool's fail.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    /// It writes nothing, as where another commit is still being written.
    Busy,
    /// It writes its events and does not hear in time that they are held.
    Unheld,
    /// It gives its events to the session and is told that they are not held,
    /// with no wait for the leader.
    Unwritten,
    /// It writes its events, and hears that they are held this much later.
    Late(Duration),
}

/// The one turn of a store: a commit holds it until the leader holds its
/// events and the session has followed, so that no commit is numbered on a
/// head that another is about to move.
pub(crate) type Turn = Arc<tokio::sync::Mutex<()>>;

/// A call that a test runs with the store's leader, as
/// [`OpenStore::after_try`] runs it.
#[cfg(test)]
pub(crate) type AfterTry =
    Arc<dyn Fn(Leader) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

/// What a store with the cloud as its backend reads its sync's health
/// from, each kept from its opening, so that each outlasts the leader:
/// the memory of its sync, LiveStore's report of its connection, and its
/// leader's sync state, which holds the events that the leader holds past
/// the cloud's confirmed head and the head of the object's events that the
/// leader holds
/// (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend,
/// a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
struct HealthSources {
    memory: Arc<Memory>,
    connected: watch::Receiver<bool>,
    states: watch::Receiver<SyncState>,
    /// The store's own source of sync tokens and the token its sync holds.
    source: Arc<TokenSource>,
    /// The hold on its sync, and the backend that LiveStore made.
    holding: Holding,
}

/// What the proof of a restored copy reads of the open store, each part its
/// own, so that the proof runs on the store's tracker past the opening: the
/// hold on its sync, the backend that LiveStore made, the memory of its
/// sync and its halt.
pub(crate) struct ProofSide {
    pub(crate) store: String,
    pub(crate) hold: SyncHold,
    pub(crate) made: watch::Receiver<Option<std::sync::Weak<dyn livestore_sync::SyncBackend>>>,
    pub(crate) memory: Arc<Memory>,
    pub(crate) halt: Halt,
}

/// What a take of a ledger copy's head reads of the open store: the
/// cloud's origin, the memory of the store's sync, its leader's sync state,
/// its own source of sync tokens, its halt and its shut.
pub(crate) struct LedgerSide<'a> {
    pub(crate) origin: &'a Origin,
    pub(crate) memory: &'a Memory,
    pub(crate) states: watch::Receiver<SyncState>,
    pub(crate) source: &'a TokenSource,
    pub(crate) halt: &'a Halt,
    pub(crate) shut: &'a CancellationToken,
}

impl HealthSources {
    /// The number of the last of the object's events that the copy holds.
    /// While the store is open, it is the one that its session holds in the
    /// tables that the tool reads, which follows the leader's, and never
    /// past it; after its shut, it is the leader's last.
    fn copy_head(&self, held: &Parts) -> i64 {
        let leader = self.states.borrow().upstream_head.global;
        let session = parts(held)
            .as_ref()
            .map(|(store, _)| store.sync_processor().sync_state().upstream_head.global);
        session.map_or(leader, |session| session.min(leader))
    }

    /// The health now, `connected` where the store's shut has not begun.
    fn cloud(&self, connected: bool, held: &Parts) -> CloudSync {
        let waiting = self.states.borrow().pending.len();
        let copy = self.copy_head(held);
        self.memory
            .cloud(connected && *self.connected.borrow(), waiting, copy)
    }
}

/// The result of shutdown once it has finished: the locks released, or
/// why one was still held. `None` until then.
type Ended = Option<Result<(), EndError>>;

/// LiveStore's store and leader. Shutdown takes them out, so LiveStore
/// releases the store's databases even while the tool still holds the
/// [`OpenStore`].
pub(crate) type Parts = Arc<Mutex<Option<(Store, Leader)>>>;

/// Locks the parts, even if a thread panicked while holding the lock.
pub(crate) fn parts(parts: &Parts) -> MutexGuard<'_, Option<(Store, Leader)>> {
    parts.lock().unwrap_or_else(PoisonError::into_inner)
}

impl fmt::Debug for OpenStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenStore")
            .field("id", &self.id)
            .field("folder", &self.folder)
            .field("client_id", &self.client_id)
            .field("backend", &self.backend)
            .finish_non_exhaustive()
    }
}

/// Opens a store on the current tokio runtime. It checks the name, the
/// drive and the build, adds the table [`BUILD_TABLE`] to the schema and
/// refuses a schema that held one of its own, before any folder is made
/// or lock taken, works out the store's backend, finds the store's folder,
/// creates it, takes the folder's lock without waiting, waits until
/// LiveStore's lock is free, reads the client id or creates and saves
/// one, and boots LiveStore's leader on the folder and the session, which
/// starts at the head that its own tables hold. The task that owns shutdown runs on `tasks` and shuts the store when `stop`
/// is cancelled or the tool shuts it, whichever comes first.
///
/// The store's folder is `stores/<store id>/` of the data folder where it
/// is there, else of the state folder where it is there, whatever the
/// store's backend (a-drive-joins-the-cloud-by-turning-on-its-sync).
/// Where neither is, it is the data folder's for a store with no backend,
/// and the state folder's for one with the cloud's object as its backend
/// (a-history-that-only-its-host-holds-lives-in-the-data-folder). Where
/// weir cannot tell whether a folder is there, the opening is refused
/// with [`OpenError::Folder`], naming that folder, before any folder is
/// made or lock taken.
///
/// LiveStore's leader takes its lock without waiting, and a child process
/// forked while the store was last open can still hold a copy of it. So,
/// while the folder's lock keeps a second leader out, the opening looks at
/// LiveStore's lock as shutdown does, each look on the blocking pool as a
/// task of `tasks`, for at most [`RELEASED_WITHIN`] on tokio's clock. At
/// that bound, it unlocks the folder's lock, which releases it for every
/// copy, and refuses with [`OpenError::LiveStoreHeld`]
/// (a-stores-open-looks-at-livestores-lock-as-its-end-does).
pub async fn open(
    opening: Opening,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<OpenStore, OpenError> {
    open_with(opening, tasks, stop, make_ws_sync).await
}

/// Opens a store as [`open`] does, with the backend of its sync, where it
/// has the cloud as its backend, made by `make` from the sync's address
/// and its client options.
pub(crate) async fn open_with(
    opening: Opening,
    tasks: &TaskTracker,
    stop: CancellationToken,
    make: impl FnOnce(&str, ClientOptions) -> SyncBackendConstructor,
) -> Result<OpenStore, OpenError> {
    crate::hang::watch_current();
    let name = StoreName::new(&opening.name)?;
    let drive = DriveId::new(&opening.drive)?;
    opening.build.fits()?;
    let schema = opening.schema.table(build_table(&opening.build)).build();
    let builds = schema
        .tables()
        .iter()
        .filter(|table| table.name == BUILD_TABLE)
        .count();
    if builds > 1 {
        return Err(OpenError::BuildTable);
    }
    let id = store_id(&name, &drive);
    let can_sync = opening.attached.is_some() || opening.given.is_some();
    if can_sync && !opening.fields.paths.is_empty() {
        return Err(OpenError::PathsSync { store: id });
    }
    let backend = backend_of(
        &name,
        &drive,
        opening.attached.as_ref(),
        opening.given.as_ref(),
    )?;
    let principal = match &backend {
        Backend::Cloud { host, .. } => Some(host.clone()),
        Backend::Given { principal, .. } => Some(principal.clone()),
        Backend::None => None,
    };
    let halt = Halt::default();
    let tokens = opening
        .attached
        .map(|attached| attached.tokens)
        .or(opening.given.map(|given| given.tokens));
    let (sync, synced) = leader_sync(&backend, &id, tokens, opening.facts, &halt, make)?;
    let folder = folder_of(&opening.folders, &id, &backend)?;
    let at = |why: String| OpenError::Folder {
        folder: folder.clone(),
        why,
    };
    std::fs::create_dir_all(&folder)
        .map_err(|error| at(format!("its folder could not be made: {error}")))?;
    let lock = take_lock(&folder)?;
    let livestores = free(tasks, folder.join(EVENT_LOG_LOCK));
    if tokio::time::timeout(RELEASED_WITHIN, livestores)
        .await
        .is_err()
    {
        // If the unlock fails, the lock is released when its last
        // descriptor closes.
        let _ = lock.unlock();
        return Err(OpenError::LiveStoreHeld {
            folder,
            within: RELEASED_WITHIN,
        });
    }
    let client_id = client_id(&folder)?;

    install_tls();
    let leader_folder = folder.clone();
    let booted: Arc<Mutex<Option<Leader>>> = Arc::default();
    let keep = booted.clone();
    let unread: Arc<Mutex<Option<String>>> = Arc::default();
    let adapter = InMemoryAdapter {
        client_id: client_id.clone(),
        session_id: SESSION.into(),
        leader_builder: Some(Arc::new(move |builder| {
            builder
                .storage(Storage::Folder(leader_folder.clone()))
                .sync(sync.clone())
                // One push is one transaction, however many events it
                // holds, so a caller's events are written together.
                .params(Params {
                    local_push_batch_size: usize::MAX,
                    ..Params::default()
                })
        })),
        on_leader: Some(Arc::new(move |leader| {
            *keep.lock().expect("the leader's slot") = Some(leader.clone());
        })),
        #[cfg(test)]
        leader_thread_proxy: opening.between.map(|between| {
            let hold = synced.as_ref().map(|synced| synced.holding.hold.clone());
            head_read_after(between, booted.clone(), hold)
        }),
        client_session: Some(Arc::new(at_its_tables(
            unread.clone(),
            #[cfg(test)]
            opening.behind,
        ))),
        ..InMemoryAdapter::default()
    }
    .build();
    let livestore = |why: String| OpenError::LiveStore {
        folder: folder.clone(),
        why,
    };
    let ended_livestore = make_shutdown_deferred();
    let options = StoreOptions {
        shutdown_deferred: Some(ended_livestore.clone()),
        ..StoreOptions::new(schema, adapter, &id)
    };
    let store = create_store(options)
        .await
        .map_err(|error| livestore(error.to_string()))?;
    let leader = booted.lock().expect("the leader's slot").take();
    let Some(leader) = leader else {
        store.shutdown(None).await;
        return Err(livestore("its leader did not boot".to_string()));
    };
    let unread = unread.lock().expect("the head's slot").take();
    if let Some(why) = unread {
        store.shutdown(None).await;
        return Err(livestore(format!(
            "the head of its session's tables could not be read: {why}"
        )));
    }

    let telling = synced.as_ref().and_then(|synced| synced.telling.clone());
    let (stands, connection) = watch::channel(None);
    if synced.is_some() {
        tasks.spawn(hosts::follow(leader.is_connected(), stands, halt.clone()));
    }
    let health = synced.map(|synced| HealthSources {
        memory: synced.memory,
        connected: leader.is_connected(),
        states: leader.sync_state(),
        source: synced.source,
        holding: synced.holding,
    });
    let changes = store.sync_processor().sync_state_changes();
    let parts: Parts = Arc::new(Mutex::new(Some((store, leader))));
    let shut = CancellationToken::new();
    let turn = Turn::default();
    let (ended_tx, ended) = watch::channel(None);
    let (moves_tx, moves) = watch::channel(());
    tasks.spawn(tell_moves(changes, moves_tx, ended.clone()));
    let by_itself = Arc::new(ByItself::default());
    tasks.spawn(
        by_itself
            .clone()
            .follow(id.clone(), ended_livestore, shut.clone(), tasks.clone()),
    );
    tasks.spawn(end(
        parts.clone(),
        turn.clone(),
        tasks.clone(),
        folder.clone(),
        lock,
        halt.clone(),
        stop,
        shut.clone(),
        ended_tx,
    ));
    let store = OpenStore {
        id,
        folder,
        client_id,
        backend,
        checkers: HeldCheckers::new(opening.spoken.checker),
        spoken: opening.spoken,
        fields: opening.fields,
        lost: opening.lost.as_ref().map(|lost| lost.name.clone()),
        principal,
        health,
        telling,
        connection,
        parts,
        moves,
        shut,
        by_itself,
        ended,
        halt,
        loss: None,
        turn,
        tasks: tasks.clone(),
        #[cfg(test)]
        after_try: None,
        #[cfg(test)]
        fault: Mutex::default(),
        #[cfg(test)]
        answered_within: HELD_WITHIN,
    };
    match opening.ledger_head {
        None => {
            store.let_go();
            Ok(store)
        }
        Some(ledger) => restored::judge(store, ledger, opening.lost.as_ref(), tasks).await,
    }
}

/// The session that LiveStore's adapter makes, at the head that its own
/// tables hold. The adapter copies the leader's tables into the session and
/// reads the leader's head apart from them, so the leader can take events
/// between the two. The session's head would then be past its tables, its
/// pull would start after those events, and its tables would never hold
/// them, while its health named them as the copy's
/// (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up). So
/// the session starts at the head that its tables record, and its pull
/// leaves out each event at the pull's cursor or before it, which its
/// tables already hold, as LiveStore's leader leaves them out of what it
/// took before the pull began. Where the head of its tables cannot be
/// read, `unread` keeps why, and the opening is refused.
fn at_its_tables(
    unread: Arc<Mutex<Option<String>>>,
    #[cfg(test)] behind: Option<watch::Receiver<bool>>,
) -> impl Fn(ClientSession) -> ClientSession + Send + Sync {
    move |mut session| {
        match session.sqlite_db.with_conn(state::head) {
            Ok(head) => session.leader_thread.leader_head = head,
            Err(error) => *unread.lock().expect("the head's slot") = Some(error.to_string()),
        }
        let pull = session.leader_thread.pull.clone();
        #[cfg(test)]
        let pull = held_while(behind.clone(), pull);
        session.leader_thread.pull = Arc::new(move |cursor| {
            pull(cursor)
                .map(move |item| item.map(|item| after(cursor, item)))
                .boxed()
        });
        session
    }
}

/// `pull`, each of whose items waits while `behind` holds true.
#[cfg(test)]
fn held_while(behind: Option<watch::Receiver<bool>>, pull: PullFn) -> PullFn {
    let Some(behind) = behind else {
        return pull;
    };
    Arc::new(move |cursor| {
        let behind = behind.clone();
        pull(cursor)
            .then(move |item| {
                let mut behind = behind.clone();
                async move {
                    let _ = behind.wait_for(|behind| !behind).await;
                    item
                }
            })
            .boxed()
    })
}

/// `item`, where it advances the session, without the events at `cursor`
/// or before it, nor their hashes.
fn after(cursor: SeqNum, mut item: PullItem) -> PullItem {
    if let Payload::UpstreamAdvance { new_events } = &mut item.payload {
        new_events.retain(|event| event.seq_num.is_greater_than(&cursor));
        item.materializer_hashes
            .retain(|hash| hash.event_num.is_greater_than(&cursor));
    }
    item
}

/// The change of the proxy that LiveStore's adapter makes over the leader
/// in `booted`: it lets the hold on the store's sync go, where it has one,
/// runs `between` with the leader, and then reads the leader's head again,
/// as the adapter reads it where the leader takes events after the
/// adapter's copy of the leader's tables and before its read of the head.
/// The opening holds the sync until the session is made
/// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it), so no
/// opening but a test's lets the leader take an event between the two; the
/// test lets the hold go here to force that order.
#[cfg(test)]
fn head_read_after(
    between: Between,
    booted: Arc<Mutex<Option<Leader>>>,
    hold: Option<SyncHold>,
) -> livestore::adapter::ProxyOverride {
    Arc::new(move |mut proxy| {
        let leader = booted
            .lock()
            .expect("the leader's slot")
            .clone()
            .expect("the leader booted");
        if let Some(hold) = &hold {
            hold.let_go();
        }
        between(&leader);
        proxy.leader_head = leader.sync_state().borrow().local_head;
        proxy
    })
}

impl OpenStore {
    /// The store's id, `<name>_<drive>`.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The store's folder: `stores/<store id>/` of the tool's data folder
    /// or of its state folder, where the store lay at its opening, or where
    /// its opening made it
    /// (a-history-that-only-its-host-holds-lives-in-the-data-folder).
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The store's client id, saved in its folder.
    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    /// The store's backend, which does not change while it is open.
    pub fn backend(&self) -> &Backend {
        &self.backend
    }

    /// The loss that the store's opening recorded: the restored head and
    /// the ledger's head that its entry names, or none where the opening
    /// recorded no entry. The tool writes the store's head into the ledger
    /// after it, as after each write
    /// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
    /// each-store-writes-its-signed-head-into-the-ledger).
    pub fn loss(&self) -> Option<Loss> {
        self.loss
    }

    /// Keeps `loss` as the loss that the store's opening recorded.
    pub(crate) fn lost(&mut self, loss: Loss) {
        self.loss = Some(loss);
    }

    /// Ends the hold on the store's sync, where it has a backend, so the
    /// sync goes on as any sync does.
    pub(crate) fn let_go(&self) {
        if let Some(sources) = &self.health {
            sources.holding.hold.let_go();
        }
    }

    /// What the proof of a restored copy reads of the store, or none where
    /// the store has no backend: the hold on its sync with the backend that
    /// LiveStore made, the memory of its sync, and its halt.
    pub(crate) fn proof_side(&self) -> Option<ProofSide> {
        let sources = self.health.as_ref()?;
        Some(ProofSide {
            store: self.id.clone(),
            hold: sources.holding.hold.clone(),
            made: sources.holding.made.clone(),
            memory: sources.memory.clone(),
            halt: self.halt.clone(),
        })
    }

    /// The store's sync health now, read with no call to the network:
    /// [`SyncHealth::NoBackend`] for a store with no backend, and otherwise
    /// whether it is connected, which it is not once its shut has begun,
    /// how many of its events wait to go, whether its copy has caught up
    /// with its object, with both heads, its sync's last error and its
    /// token refusal. After the shut, each part but the connection stays as
    /// it was at the shut
    /// (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend,
    /// a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
    pub fn health(&self) -> SyncHealth {
        match &self.health {
            None => SyncHealth::NoBackend,
            Some(sources) => SyncHealth::Cloud(self.cloud(sources)),
        }
    }

    /// The health of the store's sync now. Where LiveStore shut the store by
    /// itself, that is its last error.
    fn cloud(&self, sources: &HealthSources) -> CloudSync {
        let mut sync = sources.cloud(!self.shut.is_cancelled(), &self.parts);
        if let Some(closed) = self.by_itself.closed() {
            sync.last_error = Some(SyncFailure {
                words: closed.to_string(),
                at: closed.at,
            });
        }
        sync
    }

    /// Why the store is closed, where LiveStore shut it by itself, as where
    /// its leader's materializer fails, and none otherwise. weir has shut the
    /// store then, and it stays closed until the resident starts again, which
    /// reads what its log holds. The resident goes on for its other stores.
    /// The health of a store that syncs says the same as its last error, and
    /// one with no backend says it here alone.
    pub fn closed(&self) -> Option<&Closed> {
        self.by_itself.closed()
    }

    /// Returns once LiveStore has shut the store by itself, and never where
    /// it does not.
    pub(crate) async fn closes(&self) {
        self.by_itself.token.cancelled().await;
    }

    /// The words of an answer that the store does not give, as it is shut.
    pub(crate) fn shut_words(&self) -> String {
        match self.closed() {
            Some(closed) => closed.to_string(),
            None => "the store is shut".to_string(),
        }
    }

    /// The refusal of a caller's commit to the store once it is shut.
    pub(crate) fn gone(&self) -> CommitAtError {
        match self.closed() {
            Some(_) => CommitAtError::Stopped,
            None => CommitAtError::Shut,
        }
    }

    /// Waits up to `within`, the bound that the tool names, for the store's
    /// copy to catch up with its object: to hold the object's head as the
    /// object answered the sync's last pull. A store with no backend is its
    /// own source, so it answers [`CaughtUp::NoBackend`] at once. Otherwise
    /// it answers [`CaughtUp::At`] with both heads once the copy holds the
    /// object's head, and [`NotCaughtUp`] with the store's health, both
    /// heads among it, where `within` passes first or the store shuts
    /// first. It only waits: the opening of a store waits for no pull, and
    /// a tool whose read needs the store's source waits here, so that it
    /// never reads a copy that holds nothing yet as an object that holds
    /// nothing (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
    pub async fn caught_up(&self, within: Duration) -> Result<CaughtUp, NotCaughtUp> {
        let Some(sources) = &self.health else {
            return Ok(CaughtUp::NoBackend);
        };
        let mut object = sources.memory.object_head();
        let mut states = sources.states.clone();
        let mut moves = self.moves();
        let reached = async {
            loop {
                let object_head = *object.borrow_and_update();
                states.borrow_and_update();
                moves.borrow_and_update();
                let copy = sources.copy_head(&self.parts);
                let heads = Heads {
                    object: object_head,
                    copy,
                };
                if heads.caught_up() {
                    return;
                }
                // The memory and the leader's state outlive the wait; where
                // the leader is gone, the copy moves no more, and the shut
                // that took it ends the wait.
                tokio::select! {
                    () = self.shut.cancelled() => return,
                    _ = object.changed() => {}
                    moved = states.changed() => if moved.is_err() {
                        self.shut.cancelled().await;
                        return;
                    },
                    () = moved(&mut moves) => {}
                }
            }
        };
        // Whether the wait reached its end or its bound, the health now
        // says which.
        let _ = tokio::time::timeout(within, reached).await;
        let sync = self.cloud(sources);
        if sync.caught_up {
            return Ok(CaughtUp::At(sync.heads));
        }
        Err(NotCaughtUp {
            store: self.id.clone(),
            within,
            sync: Box::new(sync),
        })
    }

    /// The drive's registry, as the cloud names it to this store, or none
    /// where it names none, which is no failure
    /// (a-timber-sync-tokens-answer-names-the-drives-registry). It is the
    /// registry of the sync token that the store's sync holds, with no ask,
    /// while that token is not due, and otherwise of the store's next token,
    /// which the sync holds from then on
    /// (a-sync-token-is-renewed-five-minutes-before-its-end). A tool's own
    /// source names a registry by the token that it gives
    /// ([`SyncToken::with_registry`](weir_attach::SyncToken::with_registry)).
    ///
    /// The ask waits at most `within`, the bound that the tool names, or
    /// weir-bounded's `TRY_FOR` where that is shorter, and ends at the
    /// store's shut (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    /// It fails as [`RegistryError`] names: a store with no backend and a
    /// shut store ask nothing, and neither does one whose sync keeps the
    /// cloud's refusal of its token
    /// (a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour).
    /// The store stays open after a failure.
    pub async fn registry(&self, within: Duration) -> Result<Option<DriveRegistry>, RegistryError> {
        let Some(sources) = &self.health else {
            return Err(RegistryError::NoBackend {
                store: self.id.clone(),
            });
        };
        if self.shut.is_cancelled() {
            return Err(RegistryError::Shut {
                store: self.id.clone(),
            });
        }
        registry::ask(
            &self.id,
            &sources.source,
            &sources.memory,
            &self.halt,
            within,
        )
        .await
    }

    /// Changes what the host says of itself on the store's connection. It
    /// returns at once: the next connect carries the facts, and while one
    /// stands a call gives them to the cloud, always the newest and one call
    /// at a time. The same facts change nothing. The cloud's refusal is in
    /// the store's health ([`CloudSync::facts_refusal`]).
    ///
    /// Answers whether the store takes facts: one that syncs through
    /// `host.toml` and was opened with some ([`Opening::facts`]). Any other
    /// leaves them out and answers false.
    pub fn change_facts(&self, facts: HostFacts) -> bool {
        match &self.telling {
            Some(telling) => {
                telling.change(facts);
                true
            }
            None => false,
        }
    }

    /// The hosts connected to the store now, asked of the cloud, with the
    /// moment at which weir asked. Each ask wakes the store's object, so weir
    /// makes none by itself, and the tool asks only when it needs the answer.
    ///
    /// The ask waits at most `within`, and ends at the store's shut
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds), with the
    /// cause where LiveStore shut it by itself ([`HostsError::Closed`]). A
    /// failure leaves the store open.
    pub async fn connected_hosts(&self, within: Duration) -> Result<ConnectedHosts, HostsError> {
        let (sources, origin) = match (&self.health, &self.backend) {
            (Some(sources), Backend::Cloud { origin, .. } | Backend::Given { origin, .. }) => {
                (sources, origin)
            }
            _ => {
                return Err(HostsError::NoBackend {
                    store: self.id.clone(),
                })
            }
        };
        let shut = || match self.closed() {
            Some(closed) => HostsError::Closed(closed.clone()),
            None => HostsError::Shut {
                store: self.id.clone(),
            },
        };
        if self.shut.is_cancelled() {
            return Err(shut());
        }
        let asked = hosts::ask(
            &self.id,
            origin,
            &sources.source,
            &sources.memory,
            &self.halt,
            within,
        );
        asked.await.map_err(|error| match error {
            HostsError::Shut { .. } => shut(),
            error => error,
        })
    }

    /// The connection of the store's sync that stands now, or none, on a
    /// watch that changes with it, with no call to the cloud. Another number
    /// is another connection, though no moment without one was seen. A store
    /// with no backend has none.
    pub fn connection(&self) -> watch::Receiver<Option<Connection>> {
        self.connection.clone()
    }

    /// LiveStore's store, until shutdown, which commits what it is given
    /// unchecked. A tool reads through [`OpenStore::tables`]. A clone that is
    /// kept after shutdown keeps the store's databases open.
    pub(crate) fn store(&self) -> Option<Store> {
        parts(&self.parts).as_ref().map(|(store, _)| store.clone())
    }

    /// The store's parts, which a wait reads on its once-a-minute check
    /// until shutdown takes them.
    pub(crate) fn parts(&self) -> Parts {
        self.parts.clone()
    }

    /// The token that is cancelled when shutdown begins, whether through
    /// [`OpenStore::shut`], a drop, or the stop token.
    pub(crate) fn ending(&self) -> CancellationToken {
        self.shut.clone()
    }

    /// LiveStore's leader for the store, until shutdown, which takes a push
    /// unchecked. A tool reads through [`OpenStore::log`].
    pub(crate) fn leader(&self) -> Option<Leader> {
        parts(&self.parts)
            .as_ref()
            .map(|(_, leader)| leader.clone())
    }

    /// The leader's sync state as it changes, which holds no part of the
    /// store open, or none once the store's shut has begun.
    pub(crate) fn states(&self) -> Option<watch::Receiver<SyncState>> {
        self.led().map(|(_, leader)| leader.sync_state())
    }

    /// A receiver that changes after each change of the session's sync state,
    /// for [`moved`]. A wait marks it as seen before it reads the state, so
    /// that it misses no change. It holds no part of the store open.
    pub(crate) fn moves(&self) -> watch::Receiver<()> {
        self.moves.clone()
    }

    /// Why the leader stopped, once it has, which holds no part of the
    /// store open, or none once the store's shut has begun.
    pub(crate) fn causes(&self) -> Option<watch::Receiver<Option<ShutdownCause>>> {
        self.led().map(|(_, leader)| leader.shutdown_cause())
    }

    /// The words of a wait for the leader that lasted [`HELD_WITHIN`].
    pub(crate) fn unheld(&self) -> CommitError {
        CommitError::Unheld {
            store: self.id.clone(),
            within: self.answered_within(),
        }
    }

    /// The refusal of a commit to the store once its leader has stopped, or
    /// none while it leads and once the store's shut has begun.
    pub(crate) fn stopped(&self) -> Option<CommitError> {
        let causes = self.causes()?;
        let cause = causes.borrow().as_ref()?.to_string();
        Some(CommitError::Stopped {
            store: self.id.clone(),
            cause,
        })
    }

    /// Runs `read` on the leader's databases under their lock, told whether
    /// the store has a backend, or gives none once the store's shut has
    /// begun. The leader writes nothing meanwhile.
    pub(crate) fn reads_log<T>(&self, read: impl FnOnce(&LeaderDb, bool) -> T) -> Option<T> {
        let (_, leader) = self.led()?;
        let db = leader.db().lock().unwrap_or_else(PoisonError::into_inner);
        Some(read(&db, self.health.is_some()))
    }

    /// Holds the arguments `args` of the event `name` to the store's check
    /// alone, by the checker that the store holds of its kind.
    pub(crate) fn takes(&self, name: &str, args: &Value) -> Result<(), Refused> {
        self.checkers.checker(name)?.check(args)
    }

    /// The store and its leader, or none once the store's shut has begun.
    fn led(&self) -> Option<(Store, Leader)> {
        if self.shut.is_cancelled() {
            return None;
        }
        parts(&self.parts).clone()
    }

    /// The refusal of the store's restored history, where its proof refused
    /// it.
    fn restore_refusal(&self) -> Option<RestoreRefusal> {
        self.health
            .as_ref()
            .and_then(|sources| sources.memory.restore_refusal())
    }

    /// Checks the event `name` with `args` against the store as the cloud
    /// speaks it and what its tool says of its fields.
    pub(crate) fn fits(&self, name: &str, args: &Value) -> Result<(), Unfit> {
        Against {
            spoken: &self.spoken,
            checkers: &self.checkers,
            fields: &self.fields,
            lost: self.lost.as_deref(),
            client_id: &self.client_id,
            principal: self.principal.as_deref(),
        }
        .fits(name, args)
    }

    /// Whether the cloud speaks the event `name` for the store.
    pub(crate) fn speaks(&self, name: &str) -> bool {
        self.spoken.names.contains(&name)
    }

    /// The refusal of a commit whose event `misfit` does not pass the check.
    pub(crate) fn unfit(&self, misfit: Misfit) -> CommitError {
        CommitError::Unfit {
            store: self.id.clone(),
            at: misfit.at,
            event: misfit.event,
            why: misfit.why,
        }
    }

    /// Refuses a commit where the store is shut or its restore was refused.
    fn open_to_commits(&self) -> Result<(), CommitError> {
        if self.led().is_none() {
            return Err(self.shut_to_commits());
        }
        match self.restore_refusal() {
            Some(refusal) => Err(CommitError::Restore {
                store: self.id.clone(),
                refusal: Box::new(refusal),
            }),
            None => Ok(()),
        }
    }

    /// The refusal of a commit to the store once it is shut.
    fn shut_to_commits(&self) -> CommitError {
        match self.closed() {
            Some(closed) => CommitError::Stopped {
                store: self.id.clone(),
                cause: closed.cause.clone(),
            },
            None => CommitError::Refused {
                store: self.id.clone(),
                why: self.shut_words(),
            },
        }
    }

    /// Commits `events` as one batch, all or none, and returns once the
    /// store's leader has written them to the event log in the store's
    /// folder. It waits only on the leader, never on the network. It fails,
    /// naming the store and the reason, after [`HELD_WITHIN`], or when
    /// LiveStore refuses the commit or the leader stops.
    ///
    /// This is the one writer of an event that is of no thing of the tool's
    /// queues. Before LiveStore takes any event, and after a shut store's
    /// refusal, it checks each event in order against the store as the cloud
    /// speaks it and what the tool says of its fields, with the store's
    /// client id and principal ([`check`](crate::check::check)). At the first event that fails, it
    /// refuses the whole commit with [`CommitError::Unfit`], naming the
    /// event's place, its name and why, and LiveStore takes none of them
    /// (a-refused-push-waits-on-its-copy-and-is-shown).
    ///
    /// A store whose proof refused its restore refuses each commit, after a
    /// shut store's refusal, with [`CommitError::Restore`], naming the
    /// refusal, and LiveStore takes none of its events
    /// (a-restored-history-syncs-only-once-the-ledgers-head-extends-it).
    ///
    /// The commits to a store take turns with one another and with those of
    /// the tool's callers. A commit whose turn does not come within
    /// [`HELD_WITHIN`] fails with [`CommitError::Busy`], and LiveStore takes
    /// none of its events. One whose turn comes once the store's shut has
    /// begun is refused as on a shut store.
    pub async fn commit(&self, events: Vec<EventInput>) -> Result<(), CommitError> {
        self.open_to_commits()?;
        CheckedEvents::of(self, events)
            .map_err(|misfit| self.unfit(misfit))?
            .write(&|| {})
            .await
    }
}

impl CheckedEvents<'_, EventInput> {
    /// Writes the events to their store as one batch, as
    /// [`OpenStore::commit`] says of it. Calls `begins` once it has its turn,
    /// as the time that it is given begins again there.
    pub(crate) async fn write(self, begins: &(dyn Fn() + Sync)) -> Result<(), CommitError> {
        self.write_and(begins, || {}).await
    }

    /// [`CheckedEvents::write`], which calls `taken` once the session has
    /// taken the events and before the leader holds them. No other commit of
    /// the tool's comes between, so the calls come in the commits' order.
    pub(crate) async fn write_and(
        self,
        begins: &(dyn Fn() + Sync),
        taken: impl FnOnce(),
    ) -> Result<(), CommitError> {
        let of = self.store();
        let store_id = || of.id.clone();
        #[cfg(test)]
        let fault = *of.fault.lock().unwrap_or_else(PoisonError::into_inner);
        #[cfg(test)]
        if fault == Some(Fault::Busy) {
            return Err(CommitError::Busy {
                store: store_id(),
                within: HELD_WITHIN,
            });
        }
        of.open_to_commits()?;
        let Ok(_turn) = timeout(HELD_WITHIN, of.turn.lock()).await else {
            return Err(CommitError::Busy {
                store: store_id(),
                within: HELD_WITHIN,
            });
        };
        begins();
        let Some((store, leader)) = of.led() else {
            return Err(of.shut_to_commits());
        };
        let stopped = |cause: String| CommitError::Stopped {
            store: store_id(),
            cause,
        };
        let mut causes = leader.shutdown_cause();
        if let Some(cause) = causes.borrow_and_update().as_ref() {
            return Err(stopped(cause.to_string()));
        }
        let mut states = leader.sync_state();
        let mut moves = of.moves();
        store
            .commit(self.into_events())
            .map_err(|error| CommitError::Refused {
                store: store_id(),
                why: error.to_string(),
            })?;
        taken();
        #[cfg(test)]
        if fault == Some(Fault::Unwritten) {
            return Err(CommitError::Unheld {
                store: store_id(),
                within: HELD_WITHIN,
            });
        }
        // The session keeps an event as waiting until the leader gives it
        // back, at the number that the leader wrote it at, so a session with
        // none waiting has followed a leader that holds them all, though
        // the cloud's events came in between and moved their numbers.
        let held = timeout(HELD_WITHIN, async {
            loop {
                states.borrow_and_update();
                moves.borrow_and_update();
                if store.sync_processor().sync_state().pending.is_empty() {
                    return Ok(());
                }
                if let Some(cause) = causes.borrow_and_update().as_ref() {
                    return Err(cause.to_string());
                }
                let gone = tokio::select! {
                    changed = states.changed() => changed.is_err(),
                    changed = causes.changed() => changed.is_err(),
                    () = moved(&mut moves) => false,
                    () = of.closes() => {
                        return Err(of.closed().map_or_else(String::new, |closed| closed.cause.clone()));
                    }
                };
                if gone {
                    return Err("its leader is gone".to_string());
                }
            }
        })
        .await;
        #[cfg(test)]
        if let Some(Fault::Late(time)) = fault {
            tokio::time::sleep(time).await;
        }
        #[cfg(test)]
        if fault == Some(Fault::Unheld) {
            return Err(CommitError::Unheld {
                store: store_id(),
                within: HELD_WITHIN,
            });
        }
        match held {
            Ok(Ok(())) => Ok(()),
            Ok(Err(cause)) => Err(stopped(cause)),
            Err(_) => Err(CommitError::Unheld {
                store: store_id(),
                within: HELD_WITHIN,
            }),
        }
    }
}

impl OpenStore {
    /// Commits a caller's `events`, each its name and its arguments, as
    /// one, and gives their numbers in their order once the leader holds
    /// them on disk and the session, whose tables the tool reads, has
    /// followed. Where `last` is given, it writes them only where that is
    /// the number of the store's last event as they are written, and
    /// otherwise after whatever came
    /// (each-resident-serves-its-stores-to-a-caller-on-the-host).
    ///
    /// It checks each event as [`OpenStore::commit`] does and tries them on
    /// the leader's tables, since a materializer that fails in the leader
    /// stops it for every caller. It then numbers them for the leader's
    /// head and pushes them to the leader, which takes them only at that
    /// head, in one transaction. So the leader itself holds the commit to
    /// `last`, against the cloud's events too. A commit on the session, as
    /// the tool's own, proves nothing about the head at which the leader
    /// writes it, since LiveStore numbers the session's events again.
    ///
    /// It is answered within [`HELD_WITHIN`], its wait for its turn
    /// counted. Until the push the time that runs out is
    /// [`CommitAtError::Busy`], and none of the events is ever written,
    /// since a try that ends late pushes nothing.
    pub(crate) async fn commit_at(
        &self,
        events: Vec<(String, Value)>,
        last: Option<i64>,
    ) -> Result<Vec<i64>, CommitAtError> {
        let deadline = Instant::now() + self.answered_within();
        if self.led().is_none() {
            return Err(self.gone());
        }
        if self.restore_refusal().is_some() {
            return Err(CommitAtError::Restore);
        }
        let events = CheckedEvents::of(self, events).map_err(CommitAtError::Unfit)?;
        let _turn = timeout_at(deadline, self.turn.lock())
            .await
            .map_err(|_| CommitAtError::Busy)?;
        let (store, leader) = self.led().ok_or_else(|| self.gone())?;
        let mut states = leader.sync_state();
        let mut causes = leader.shutdown_cause();
        let pushed = loop {
            if causes.borrow().is_some() {
                return Err(CommitAtError::Stopped);
            }
            let head = states.borrow().local_head;
            if last.is_some_and(|last| last != head.global) {
                return Err(CommitAtError::Moved { last: head.global });
            }
            let batch = self.numbered(&events, head);
            let untaken = |at: usize| CommitAtError::Untaken {
                at,
                event: events.events()[at - 1].0.clone(),
            };
            let tried = {
                let (leader, batch) = (leader.clone(), batch.clone());
                self.tasks
                    .spawn_blocking(move || tried(&leader, head, &batch))
            };
            match timeout_at(deadline, tried).await {
                Ok(Ok(Tried::Taken)) => {}
                Ok(Ok(Tried::Untaken(at))) => return Err(untaken(at)),
                Ok(Ok(Tried::Moved)) => {
                    moves_from(head, &mut states, &mut causes, deadline).await?;
                    continue;
                }
                Ok(Err(_)) | Err(_) => return Err(CommitAtError::Busy),
            }
            #[cfg(test)]
            if let Some(call) = &self.after_try {
                call(leader.clone()).await;
            }
            if Instant::now() >= deadline {
                return Err(CommitAtError::Busy);
            }
            let numbers: Vec<SeqNum> = batch.iter().map(|event| event.seq_num).collect();
            match timeout_at(deadline, leader.push(batch)).await {
                Ok(Ok(())) => break numbers,
                Err(_) => return Err(CommitAtError::Unheld),
                Ok(Err(LeaderPushError::Interrupted)) => {
                    return Err(if self.shut.is_cancelled() {
                        self.gone()
                    } else {
                        CommitAtError::Stopped
                    });
                }
                Ok(Err(LeaderPushError::Rejected(
                    RejectedPushError::NonContiguousBatch {
                        violation_index, ..
                    }
                    | RejectedPushError::NonMonotonicBatch {
                        violation_index, ..
                    },
                ))) => return Err(untaken(violation_index + 1)),
                // The leader took another event since its head was read, or
                // has one waiting that it was given before.
                Ok(Err(LeaderPushError::Rejected(
                    RejectedPushError::LeaderAhead { .. }
                    | RejectedPushError::StaleRebaseGeneration { .. },
                ))) => moves_from(head, &mut states, &mut causes, deadline).await?,
            }
        };
        // The events are written, so their numbers are the answer though
        // the session does not follow in time.
        if let Some(end) = pushed.last() {
            let mut moves = self.moves();
            let _ = timeout_at(deadline, async {
                loop {
                    moves.borrow_and_update();
                    if !end.is_greater_than(&store.sync_processor().sync_state().local_head) {
                        return;
                    }
                    tokio::select! {
                        () = self.shut.cancelled() => return,
                        () = moved(&mut moves) => {}
                    }
                }
            })
            .await;
        }
        Ok(pushed.into_iter().map(|number| number.global).collect())
    }

    /// The time in which a caller's commit is answered, and the bound of a wait
    /// of the queues for the leader, where that has one: [`HELD_WITHIN`].
    pub(crate) fn answered_within(&self) -> Duration {
        #[cfg(test)]
        return self.answered_within;
        #[cfg(not(test))]
        HELD_WITHIN
    }

    /// `events` as this store's client writes them, numbered one after
    /// another after `head`, in its generation.
    fn numbered(&self, events: &CheckedEvents<'_, (String, Value)>, head: SeqNum) -> Vec<Event> {
        let mut before = head;
        events
            .events()
            .iter()
            .map(|(name, args)| {
                let (seq_num, parent_seq_num) = before.next_pair(false, None);
                before = seq_num;
                Event {
                    name: name.clone(),
                    args: args.clone(),
                    seq_num,
                    parent_seq_num,
                    client_id: self.client_id.clone(),
                    session_id: SESSION.to_string(),
                }
            })
            .collect()
    }

    /// The checkers that the store holds, one for each event kind that a
    /// commit or a read met since the store opened. The store's commits use
    /// them, and a tool gives them to its generated `Event::read_by`,
    /// `write_by`, `check_by` and `input_by`, so that each kind's checker is
    /// built once while the store is open. A clone shares what is held.
    pub fn checkers(&self) -> &HeldCheckers {
        &self.checkers
    }

    /// Each event of the store's log whose name is one of `names`, in the
    /// log's order, with its number, its name and its arguments, however
    /// long the log is. It reads the log that LiveStore's leader keeps in
    /// the store's folder, the same whatever tables the tool's schema
    /// keeps, a page of [`PAGE`] events at a time from the last event read
    /// until a page comes back short, and leaves out the events that
    /// LiveStore keeps on the client alone, which never reach the cloud.
    /// No name asks for no event.
    ///
    /// A tool reads each event with its generated `Event::read_by` and
    /// [`OpenStore::checkers`], which build one checker for each event kind,
    /// where `Event::read` builds one for each event.
    ///
    /// A store that is shut refuses with [`ReadError::Shut`], and a log that
    /// SQLite cannot read with [`ReadError::Log`], each naming the store.
    pub fn events(&self, names: &[&str]) -> Result<Vec<Logged>, ReadError> {
        let Some(leader) = self.leader() else {
            return Err(ReadError::Shut {
                store: self.id.clone(),
            });
        };
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let filter: Vec<String> = names.iter().map(ToString::to_string).collect();
        let mut read = Vec::new();
        let mut since = SeqNum::ROOT;
        loop {
            let query = EventQuery {
                since: Some(since),
                filter: Some(filter.clone()),
                batch_size: Some(PAGE),
                include_client_only: false,
                ..EventQuery::default()
            };
            let page = leader
                .db()
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .query_events(&query)
                .map_err(|error| ReadError::Log {
                    store: self.id.clone(),
                    why: error.to_string(),
                })?;
            let short = page.len() < PAGE;
            if let Some(last) = page.last() {
                since = last.seq_num;
            }
            read.extend(page.into_iter().map(|event| Logged {
                number: event.seq_num.global,
                name: event.name,
                args: event.args,
            }));
            if short {
                return Ok(read);
            }
        }
    }

    /// Each event of the store's log that the cloud speaks for the store and
    /// whose version does not take its arguments, in the log's order, with
    /// why, so that a tool can show it (no-event-stops-a-stores-tables). A
    /// property that the version lacks is no fault
    /// (a-reader-ignores-properties-its-pinned-set-lacks). An event with a
    /// field missing or of another type wrote no row, where its tool
    /// registered it by [`materialize!`](crate::materialize!). One that only
    /// fails a limit, such as a pattern, is named too, though its type reads
    /// it and its materializer got it.
    ///
    /// It reads the log as [`OpenStore::events`] does, by the store's own
    /// checkers, and is refused as that is.
    pub fn not_taken(&self) -> Result<Vec<NotTaken>, ReadError> {
        let judged = self.events(self.spoken.names)?.into_iter();
        Ok(judged
            .filter_map(|event| {
                let checker = self.checkers.checker(&event.name);
                let why = checker.and_then(|by| by.read(event.args)).err()?;
                Some(NotTaken {
                    number: event.number,
                    name: event.name,
                    why,
                })
            })
            .collect())
    }

    /// Takes the head of the account's ledger copy that this store is: the
    /// store [`LEDGER`] whose backend is the cloud's object, through
    /// `host.toml` or a sync of its tool's own. Any other store is refused
    /// with [`HeadError::NotALedgerCopy`] and no request
    /// (a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took).
    ///
    /// The take reads the last head taken, kept in [`LEDGER_HEAD`] of the
    /// store's folder; reads the cloud's head key at the address that
    /// `words` gives and asks the ledger's snapshot, each at the store's
    /// cloud origin, on a sync token from the store's own source by the
    /// rule of each upgrade; and checks
    /// the snapshot's head before the copy: its signed note under the key
    /// served and the origin `<domain>/Ledger/<store id>`, and its size
    /// against the snapshot's event. It then waits up to `within`, the
    /// bound that the tool names, or what is left of the take's limit where
    /// that is shorter, for the copy to hold the object's events
    /// up to the larger of the two heads' sizes, and judges the head
    /// against the copy's synced events
    /// (a-hosts-snapshot-ask-cuts-its-account-ledger,
    /// each-stores-log-is-proved-by-a-hash-tree). It answers the head taken
    /// with the head before it, the last head kept with the head answered,
    /// or no snapshot, and fails as [`HeadError`] names: a head refused is
    /// kept in the store's health too, until a take takes a head
    /// (a-refused-push-waits-on-its-copy-and-is-shown). No call or setting
    /// takes a head unchecked.
    ///
    /// The calls and the wait run as one group, so a take waits at most
    /// weir-bounded's `TRY_FOR` in all, and ends at the store's shut
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    ///
    /// [`LEDGER_HEAD`]: crate::ledger_head::LEDGER_HEAD
    pub async fn take_ledger_head(
        &self,
        words: &weir_attach::HeadWords,
        within: Duration,
    ) -> Result<HeadTake, HeadError> {
        crate::ledger_head::take(self, words, within).await
    }

    /// The last head that this ledger copy took, read from
    /// [`LEDGER_HEAD`] of the store's folder as a take reads it, a signed
    /// note of the origin `<domain>/Ledger/<store id>` that `words` gives:
    /// its size, its root and its note as the cloud signed it, or none
    /// where the copy has taken no head. Its signature is not checked
    /// again, since the take checked it
    /// (a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took).
    /// A kept head that does not read fails with [`HeadError::Kept`],
    /// naming its file, and is never read as no head. A store that is no
    /// copy of the ledger whose backend is the cloud's object is refused
    /// with [`HeadError::NotALedgerCopy`], and a shut one with
    /// [`HeadError::Shut`].
    ///
    /// [`LEDGER_HEAD`]: crate::ledger_head::LEDGER_HEAD
    pub fn ledger_head(
        &self,
        words: &weir_attach::HeadWords,
    ) -> Result<Option<crate::ledger_head::LedgerHead>, HeadError> {
        crate::ledger_head::last_taken(self, words)
    }

    /// The last head that this ledger copy took, as
    /// [`OpenStore::ledger_head`] reads it, and the copy's synced events up
    /// to the head's size, in the log's order, each with its number, its
    /// parent's, its name, its arguments, and the client and session that
    /// wrote it, or none where the copy has taken no head. It leaves out
    /// each event that LiveStore keeps on the client alone and each of the
    /// host's own that waits to go. It holds the events to the head again,
    /// since the copy's folder is read anew: their count must be the
    /// head's size, and their root at that size, through the tree's crate,
    /// the head's root. Otherwise it refuses with
    /// [`HeadError::Unproduced`], naming the head and the root that the
    /// events give
    /// (a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
    /// a-key-event-counts-only-with-its-domains-proof).
    pub fn under_ledger_head(
        &self,
        words: &weir_attach::HeadWords,
    ) -> Result<Option<crate::ledger_head::UnderHead>, HeadError> {
        crate::ledger_head::under_last(self, words)
    }

    /// What a take of a ledger copy's head reads of the store, or none
    /// where the store is no copy of the ledger whose backend is the
    /// cloud's object.
    pub(crate) fn ledger_side(&self) -> Option<LedgerSide<'_>> {
        if !self
            .id
            .strip_prefix(LEDGER)
            .is_some_and(|rest| rest.starts_with('_'))
        {
            return None;
        }
        let origin = match &self.backend {
            Backend::Cloud { origin, .. } | Backend::Given { origin, .. } => origin,
            Backend::None => return None,
        };
        let sources = self.health.as_ref()?;
        Some(LedgerSide {
            origin,
            memory: &sources.memory,
            states: sources.states.clone(),
            source: &sources.source,
            halt: &self.halt,
            shut: &self.shut,
        })
    }

    /// The store's head: the number of the events of its history and the
    /// root of the tree over them, through the tree's crate. A store whose
    /// backend is the cloud's object, or a sync of its tool's own, has as
    /// its history its events that its object took, up to the leader's
    /// upstream head, in the log's order; a store with no backend has every
    /// event of its log. Neither holds an event that LiveStore keeps on the
    /// client alone. The tool writes this head into the ledger after each
    /// write of a store kept on its host, and the judge of a restored
    /// history computes the store's head the same way, so the two never
    /// differ by how each was made
    /// (each-store-writes-its-signed-head-into-the-ledger,
    /// a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
    /// a-capability-is-built-once-in-the-context-responsible-for-it).
    ///
    /// A store that is shut refuses with [`ReadError::Shut`], and a log that
    /// SQLite cannot read with [`ReadError::Log`], each naming the store.
    pub fn head(&self) -> Result<HeadAt, ReadError> {
        Ok(restored::head(&self.history()?))
    }

    /// The store's history, as [`OpenStore::head`] reads it, in the log's
    /// order, its events as the tree's crate reads an event. A store with no
    /// backend gives every event of its log, and no signature of a cloud's
    /// proves one: its reader proves each by what the event itself holds.
    ///
    /// A store that is shut refuses with [`ReadError::Shut`], and a log that
    /// SQLite cannot read with [`ReadError::Log`], each naming the store.
    pub fn history(&self) -> Result<Vec<weir_tree::Event>, ReadError> {
        let until = match &self.health {
            Some(sources) => {
                u64::try_from(sources.states.borrow().upstream_head.global).unwrap_or_default()
            }
            None => u64::MAX,
        };
        self.synced_events(until)
    }

    /// Each event of the store's log up to the event `until` of its object,
    /// in the log's order, as the tree's crate reads an event: its number,
    /// its parent's, its name, its arguments, and the client and session
    /// that wrote it. It leaves out the events that LiveStore keeps on the
    /// client alone, and each event of the host's own past `until` that
    /// waits to go.
    pub(crate) fn synced_events(&self, until: u64) -> Result<Vec<weir_tree::Event>, ReadError> {
        let Some(leader) = self.leader() else {
            return Err(ReadError::Shut {
                store: self.id.clone(),
            });
        };
        let until = SeqNum::new(i64::try_from(until).unwrap_or(i64::MAX), 0, 0);
        let number = |at: i64| u64::try_from(at).unwrap_or_default();
        let mut read = Vec::new();
        let mut since = SeqNum::ROOT;
        loop {
            let query = EventQuery {
                since: Some(since),
                until: Some(until),
                batch_size: Some(PAGE),
                include_client_only: false,
                ..EventQuery::default()
            };
            let page = leader
                .db()
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .query_events(&query)
                .map_err(|error| ReadError::Log {
                    store: self.id.clone(),
                    why: error.to_string(),
                })?;
            let short = page.len() < PAGE;
            if let Some(last) = page.last() {
                since = last.seq_num;
            }
            read.extend(page.into_iter().map(|event| weir_tree::Event {
                number: number(event.seq_num.global),
                parent: number(event.parent_seq_num.global),
                name: event.name,
                args: event.args,
                client: event.client_id,
                session: event.session_id,
            }));
            if short {
                return Ok(read);
            }
        }
    }

    /// Shuts the store, once: the session drains, the leader stops, and
    /// then the locks are released. Returns when shutdown has finished,
    /// whether this call, an earlier call or the stop token started it, so
    /// the store can be opened again straight away. Fails, naming the
    /// folder, if LiveStore's lock on the event log was still held after
    /// [`RELEASED_WITHIN`].
    pub async fn shut(&self) -> Result<(), EndError> {
        self.shut.cancel();
        let mut ended = self.ended.clone();
        let done = ended
            .wait_for(Option::is_some)
            .await
            .map(|done| done.clone());
        // The shutdown task sends its result before it returns, so the
        // channel closes without a result only if the runtime dropped the
        // task, in which case there is no shutdown to report.
        done.ok().flatten().unwrap_or(Ok(()))
    }
}

impl Drop for OpenStore {
    /// Dropping a store shuts it, so its lock is released.
    fn drop(&mut self) {
        self.shut.cancel();
    }
}

/// What a try of a commit's events on the leader's tables found.
enum Tried {
    /// The tables take each event.
    Taken,
    /// The tables cannot take the event at this place, counted from 1.
    Untaken(usize),
    /// The tables' head is not the one that the events are numbered after.
    Moved,
}

/// The end of a try's savepoint, which rolls it back.
enum TryEnds {
    /// Each event was applied.
    Applied,
    /// An event was not.
    Failed,
}

impl From<livestore_sqlite::Error> for TryEnds {
    fn from(_: livestore_sqlite::Error) -> TryEnds {
        TryEnds::Failed
    }
}

/// Applies `events`, numbered after `head`, to the leader's tables in a
/// savepoint and rolls it back, with no write to the log, under the
/// leader's database lock. A push that the leader then takes starts from
/// the same head, so from the same tables, and applies as it did here.
///
/// LiveStore gives a pending event that the cloud confirmed another
/// generation in the leader's state than in its tables, so the two heads
/// are compared by their place alone. A materializer that panics is caught
/// here, since a panic under the lock would stop the leader.
fn tried(leader: &Leader, head: SeqNum, events: &[Event]) -> Tried {
    let db = leader.db().lock().unwrap_or_else(PoisonError::into_inner);
    let tables = db.state_conn();
    if !state::head(tables).is_ok_and(|at| same_position(at, head)) {
        return Tried::Moved;
    }
    let mut at = 1;
    let ends = catch_unwind(AssertUnwindSafe(|| {
        with_savepoint(tables, || {
            for (place, event) in events.iter().enumerate() {
                at = place + 1;
                materialize_event(tables, db.eventlog_conn(), db.schema(), event, true, None)?;
            }
            Err::<(), TryEnds>(TryEnds::Applied)
        })
    }));
    match ends {
        Ok(Err(TryEnds::Applied)) => Tried::Taken,
        _ => Tried::Untaken(at),
    }
}

/// Waits until the leader's head is no longer at the place of `head`, or
/// until the leader stops, and refuses at `deadline` with
/// [`CommitAtError::Busy`].
async fn moves_from(
    head: SeqNum,
    states: &mut watch::Receiver<SyncState>,
    causes: &mut watch::Receiver<Option<ShutdownCause>>,
    deadline: Instant,
) -> Result<(), CommitAtError> {
    timeout_at(deadline, async {
        tokio::select! {
            _ = states.wait_for(|state| !same_position(state.local_head, head)) => {}
            _ = causes.wait_for(Option::is_some) => {}
        }
    })
    .await
    .map_err(|_| CommitAtError::Busy)
}

/// Marks `moves` as changed after each of `changes`, the session's sync
/// states, until the store's shutdown has `ended`. LiveStore gives them in
/// one queue, each to one reader, so this task is its only reader and each
/// wait on the session has a receiver of its own. It lasts through the
/// shutdown, since a commit that is being written then still waits for the
/// session.
async fn tell_moves(
    mut changes: BoxStream<'static, SyncState>,
    moves: watch::Sender<()>,
    mut ended: watch::Receiver<Ended>,
) {
    loop {
        tokio::select! {
            _ = ended.wait_for(Option::is_some) => return,
            change = changes.next() => match change {
                Some(_) => moves.send_replace(()),
                None => return,
            },
        }
    }
}

/// Returns once the session's sync state has changed since `moves` was last
/// marked as seen. Where the store's shutdown has ended, the session moves
/// no more and this never returns: the store's shut, or its leader's end,
/// ends the caller's wait.
pub(crate) async fn moved(moves: &mut watch::Receiver<()>) {
    if moves.changed().await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// The task that owns the shutdown of the store led in `folder`. It waits
/// for `stop` or the tool's shut, whichever comes first, and marks
/// shutdown as begun. Then it halts the store's calls, takes the store's
/// turn, so that a commit that is being written ends and is answered, for
/// at most [`COMMIT_ENDS_WITHIN`], takes the store and
/// its leader out of the [`OpenStore`], drains the session, stops the
/// leader, and waits for LiveStore to release the databases and its lock
/// on the event log. Only then does it release `lock`.
///
/// A forked child process holds a copy of every file descriptor until it
/// starts its program, and a lock taken with `flock` stays held while any
/// copy of its descriptor is open. So shutdown waits until LiveStore's lock
/// is free, while `lock` keeps a second leader out, and then unlocks
/// `lock`, which releases it for every copy, before closing it
/// (a-stores-end-looks-at-livestores-lock-on-the-blocking-pool). Each
/// check of LiveStore's lock runs on the blocking pool as a task of
/// `tasks`. The wait gives up after [`RELEASED_WITHIN`] on tokio's clock.
async fn end(
    held: Parts,
    turn: Turn,
    tasks: TaskTracker,
    folder: PathBuf,
    lock: File,
    halt: Halt,
    stop: CancellationToken,
    shut: CancellationToken,
    ended: watch::Sender<Ended>,
) {
    tokio::select! {
        () = stop.cancelled() => {}
        () = shut.cancelled() => {}
    }
    shut.cancel();
    halt.halt();
    let ending = timeout(COMMIT_ENDS_WITHIN, turn.lock()).await;
    let taken = parts(&held).take();
    drop(ending);
    let mut done = Ok(());
    if let Some((store, leader)) = taken {
        store.shutdown(None).await;
        leader.shutdown().await;
        let databases = Arc::downgrade(leader.db());
        drop((store, leader));
        let released = tokio::time::timeout(RELEASED_WITHIN, async {
            while databases.strong_count() > 0 {
                tokio::time::sleep(LOOKS_EVERY).await;
            }
            free(&tasks, folder.join(EVENT_LOG_LOCK)).await;
        })
        .await;
        if released.is_err() {
            done = Err(EndError::Held {
                folder,
                within: RELEASED_WITHIN,
            });
        }
    }
    // If the unlock fails, the lock is released when its last descriptor
    // closes, as it was before shutdown started unlocking it explicitly.
    let _ = lock.unlock();
    drop(lock);
    ended.send_replace(Some(done));
}

/// The table `build` that weir adds to every store's schema: no row, and
/// one text column, `name`, whose default is the name of `build` as a
/// value, so that the name enters the fingerprint by which LiveStore names
/// the store's tables file. No event writes a row of it
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table,
/// read-tables-change-only-with-their-events).
fn build_table(build: &Build) -> Table {
    Table::new(BUILD_TABLE).column(Column::text("name").default(build.name()))
}

/// The folder of the store `id`: `stores/<id>` of the data folder where it
/// is there, else of the state folder where it is there, so a store opens
/// where it lies (a-drive-joins-the-cloud-by-turning-on-its-sync). Where
/// neither is, the data folder's for a store with no backend, a history
/// that only its host holds, and the state folder's for one with the
/// cloud's object as its backend, a copy that the cloud gives back
/// (a-history-that-only-its-host-holds-lives-in-the-data-folder).
///
/// A file or a link there counts as there. A look that fails refuses,
/// naming the folder looked for, since a look read as not there would
/// make a second store in the other folder.
fn folder_of(folders: &Folders, id: &str, backend: &Backend) -> Result<PathBuf, OpenError> {
    let data = folders.data.join(STORES).join(id);
    let state = folders.state.join(STORES).join(id);
    for folder in [&data, &state] {
        match folder.try_exists() {
            Ok(true) => return Ok(folder.clone()),
            Ok(false) => {}
            Err(error) => {
                return Err(OpenError::Folder {
                    folder: folder.clone(),
                    why: format!("weir could not tell whether the store is there: {error}"),
                })
            }
        }
    }
    Ok(match backend {
        Backend::None => data,
        Backend::Cloud { .. } | Backend::Given { .. } => state,
    })
}

/// Returns once nobody holds the lock at `path`, which another process may
/// hold. It checks repeatedly, each check running on the blocking pool as
/// a task of `tasks`.
///
/// While a check runs on the blocking pool, a paused tokio clock does not
/// advance, just as a test's clock stands still while a real child process
/// runs. So a test's clock does not jump past the time limit of shutdown or
/// of an opening while a child holds a copy of the lock for a moment of
/// real time. Each check returns within [`LOOKS_EVERY`], so none runs long
/// past the limit.
async fn free(tasks: &TaskTracker, path: PathBuf) {
    loop {
        let path = path.clone();
        match tasks.spawn_blocking(move || look(&path)).await {
            Ok(false) => {}
            Ok(true) | Err(_) => return,
        }
    }
}

/// Checks the lock at `path` once. If nobody holds it, it takes the lock
/// without waiting and unlocks it again, which releases it for every copy
/// of the descriptor so that a child forked in the meantime holds nothing,
/// and returns true. If someone holds it, it sleeps for [`LOOKS_EVERY`]
/// and returns false. It also returns true if the lock file cannot be
/// opened or locked.
fn look(path: &Path) -> bool {
    let Ok(file) = File::open(path) else {
        return true;
    };
    match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            true
        }
        Err(TryLockError::WouldBlock) => {
            drop(file);
            std::thread::sleep(LOOKS_EVERY);
            false
        }
        Err(TryLockError::Error(_)) => true,
    }
}

/// Takes the store folder's lock without waiting.
fn take_lock(folder: &Path) -> Result<File, OpenError> {
    let path = folder.join(LEADER_LOCK);
    let at = |why: String| OpenError::Folder {
        folder: folder.to_path_buf(),
        why,
    };
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|error| {
            at(format!(
                "its lock {} could not be opened: {error}",
                path.display()
            ))
        })?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(OpenError::Held(folder.to_path_buf())),
        Err(TryLockError::Error(error)) => Err(at(format!(
            "its lock {} could not be taken: {error}",
            path.display()
        ))),
    }
}

/// The client id saved in the folder. If there is none, a new one, 16
/// random bytes in lowercase hex, is saved by writing a file beside it and
/// renaming that file into place.
fn client_id(folder: &Path) -> Result<String, OpenError> {
    let path = folder.join(CLIENT_ID);
    let at = |why: String| OpenError::Folder {
        folder: folder.to_path_buf(),
        why,
    };
    match std::fs::read_to_string(&path) {
        Ok(kept) if !kept.trim().is_empty() => return Ok(kept.trim().to_string()),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(at(format!("its client id could not be read: {error}"))),
    }
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes)
        .map_err(|error| at(format!("no client id could be made: {error}")))?;
    let made: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    let beside = folder.join(format!("{CLIENT_ID}.new"));
    std::fs::write(&beside, format!("{made}\n"))
        .and_then(|()| std::fs::rename(&beside, &path))
        .map_err(|error| at(format!("its client id could not be kept: {error}")))?;
    Ok(made)
}
