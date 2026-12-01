//! A tool's store for a drive on its host: its id, its folder in the
//! tool's state, its one leader, its client id, a commit, and its end
//! (tool-stores; design 2 to 4).
//!
//! A store lies in `<state>/stores/<store id>/`, where LiveStore's leader
//! keeps its event log and its state. The opening holds the folder's
//! `leader.lock` until the store shuts, so one process leads it
//! (each-tool-keeps-its-own-store-for-each-drive). LiveStore's store runs
//! as tasks on the tool's tokio runtime, and one task on the tool's
//! tracker owns its end
//! (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).

use std::fmt;
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use livestore::adapter::InMemoryAdapter;
use livestore::{create_store, Store, StoreOptions};
use livestore_schema::{EventInput, Schema};
use livestore_sync::{Leader, OnSyncError, Storage, SyncOptions};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_bounded::Halt;

use crate::sync::{backend_of, Attached, Backend};

/// The folder of the tool's state that holds each of its stores, one
/// folder for each by its id.
pub const STORES: &str = "stores";

/// The lock that a store's one leader holds in its folder while it is
/// open.
pub const LEADER_LOCK: &str = "leader.lock";

/// The file of a store's folder that keeps its client id.
pub const CLIENT_ID: &str = "client-id";

/// The session of each opening. A session is one process's session of the
/// store's one client, and every opening is a new one.
pub const SESSION: &str = "resident";

/// The drive of a host that is not attached, whose stores never sync.
pub const LOCAL: &str = "local";

/// How long a commit waits for the store's leader to hold its events on
/// disk.
pub const HELD_WITHIN: Duration = Duration::from_secs(30);

/// How long the store's end waits for LiveStore to let the store's
/// databases go, which a clone of the store that the tool still holds
/// keeps open, before it lets the store's lock go all the same.
pub const RELEASED_WITHIN: Duration = Duration::from_secs(5);

/// The most letters of a store's name, as the cloud takes it.
const NAME_MOST: usize = 32;

/// A store's name, as the cloud takes it: 1 to 32 lowercase letters and
/// digits, starting with a letter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreName(String);

impl StoreName {
    /// The name `name`, or its refusal, naming it.
    pub fn new(name: &str) -> Result<StoreName, OpenError> {
        let mut letters = name.chars();
        let starts = letters.next().is_some_and(|c| c.is_ascii_lowercase());
        let rest = letters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        if starts && rest && name.len() <= NAME_MOST {
            Ok(StoreName(name.to_string()))
        } else {
            Err(OpenError::Name(name.to_string()))
        }
    }

    /// The name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A drive's id: letters, digits, `-` and `_`, and not empty, LiveStore's
/// alphabet for a store's id, which a UUID and `local` both keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveId(String);

impl DriveId {
    /// The drive `drive`, or its refusal, naming it.
    pub fn new(drive: &str) -> Result<DriveId, OpenError> {
        let taken = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        if !drive.is_empty() && drive.chars().all(taken) {
            Ok(DriveId(drive.to_string()))
        } else {
            Err(OpenError::Drive(drive.to_string()))
        }
    }

    /// The drive's id.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether it is the drive `local`, whose stores never sync.
    pub fn is_local(&self) -> bool {
        self.0 == LOCAL
    }
}

/// The id of the store `name` for the drive `drive`, `<name>_<drive>`
/// (a-store-of-a-drive-is-named-by-its-store-and-its-drive).
pub fn store_id(name: &StoreName, drive: &DriveId) -> String {
    format!("{}_{}", name.0, drive.0)
}

/// Why a store did not open, naming what was refused, the file or the
/// folder.
#[derive(Debug)]
pub enum OpenError {
    /// The store's name is not one the cloud takes.
    Name(String),
    /// The drive is not an id.
    Drive(String),
    /// The first client id is empty or holds a space.
    ClientId(String),
    /// `host.toml` is at the path the tool gave and does not read: the
    /// error names the file and each refusal.
    Attachment(weir_attach::AttachmentError),
    /// Another leader holds the store, in this folder.
    Held(PathBuf),
    /// The folder, its lock or its client id could not be made or read.
    Folder {
        /// The store's folder.
        folder: PathBuf,
        /// Why.
        why: String,
    },
    /// LiveStore could not open the store in its folder.
    LiveStore {
        /// The store's folder.
        folder: PathBuf,
        /// LiveStore's words.
        why: String,
    },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenError::Name(name) => write!(
                f,
                "the store's name `{name}` is not one the cloud takes: 1 to {NAME_MOST} lowercase letters and digits, starting with a letter"
            ),
            OpenError::Drive(drive) => write!(
                f,
                "the drive `{drive}` is not a drive's id: letters, digits, `-` and `_`, and not empty"
            ),
            OpenError::ClientId(given) => write!(
                f,
                "the first client id `{given}` is empty or holds a space"
            ),
            OpenError::Attachment(error) => {
                write!(f, "the store did not open, as host.toml does not read:\n{error}")
            }
            OpenError::Held(folder) => write!(
                f,
                "another leader holds the store at {}",
                folder.display()
            ),
            OpenError::Folder { folder, why } => {
                write!(f, "the store at {}: {why}", folder.display())
            }
            OpenError::LiveStore { folder, why } => write!(
                f,
                "LiveStore could not open the store at {}: {why}",
                folder.display()
            ),
        }
    }
}

impl std::error::Error for OpenError {}

/// Why a commit failed, naming the store.
#[derive(Debug)]
pub enum CommitError {
    /// LiveStore refused the commit: the store is shut, or an event did
    /// not materialize.
    Refused {
        /// The store's id.
        store: String,
        /// LiveStore's words.
        why: String,
    },
    /// The store's leader stopped, with its cause.
    Stopped {
        /// The store's id.
        store: String,
        /// The leader's cause.
        cause: String,
    },
    /// The leader did not hold the commit's events within its limit.
    Unheld {
        /// The store's id.
        store: String,
        /// The limit.
        within: Duration,
    },
}

impl fmt::Display for CommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommitError::Refused { store, why } => {
                write!(f, "the store {store} refused the commit: {why}")
            }
            CommitError::Stopped { store, cause } => write!(
                f,
                "the leader of the store {store} stopped, so it holds no commit: {cause}"
            ),
            CommitError::Unheld { store, within } => write!(
                f,
                "the leader of the store {store} did not hold the commit within {} seconds",
                within.as_secs()
            ),
        }
    }
}

impl std::error::Error for CommitError {}

/// What a tool gives to open its store for a drive.
pub struct Opening {
    /// The tool's state folder, which holds `stores/`.
    pub state: PathBuf,
    /// The store's name.
    pub name: String,
    /// The drive's id.
    pub drive: String,
    /// The store's schema, as LiveStore keeps it: its events, its tables
    /// and the materializer of each event.
    pub schema: Arc<Schema>,
    /// The client id to keep where the store's folder holds none: a store
    /// that the tool wrote before under its own client id keeps it.
    pub first_client_id: Option<String>,
    /// The path of `host.toml` and the source of the store's sync tokens,
    /// or neither, for a tool that never syncs.
    pub attached: Option<Attached>,
}

impl Opening {
    /// The store `name` of the drive `drive`, in the state folder `state`,
    /// with the schema `schema`, no first client id and no `host.toml`.
    pub fn new(state: &Path, name: &str, drive: &str, schema: Arc<Schema>) -> Opening {
        Opening {
            state: state.to_path_buf(),
            name: name.to_string(),
            drive: drive.to_string(),
            schema,
            first_client_id: None,
            attached: None,
        }
    }
}

/// A store, open: its id, its folder, its client id, its backend,
/// LiveStore's store and its leader until its end, and the task that owns
/// its end.
pub struct OpenStore {
    id: String,
    folder: PathBuf,
    client_id: String,
    backend: Backend,
    parts: Parts,
    shut: CancellationToken,
    ended: watch::Receiver<bool>,
}

/// LiveStore's store and its leader, which the store's end takes, so that
/// LiveStore lets the store's databases go though the tool still holds the
/// open store.
type Parts = Arc<Mutex<Option<(Store, Leader)>>>;

/// The parts, though a thread panicked holding them.
fn parts(parts: &Parts) -> MutexGuard<'_, Option<(Store, Leader)>> {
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

/// Opens a store on the current tokio runtime: checks its name and its
/// drive, makes its folder, takes its lock with no wait, reads or keeps its
/// client id, and boots LiveStore's leader over the folder and its
/// session. The task that owns the store's end runs on `tasks`, and shuts
/// the store when `stop` is cancelled or the tool shuts it, whichever
/// comes first.
pub async fn open(
    opening: Opening,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<OpenStore, OpenError> {
    let name = StoreName::new(&opening.name)?;
    let drive = DriveId::new(&opening.drive)?;
    let id = store_id(&name, &drive);
    let backend = backend_of(&drive, opening.attached.as_ref())?;
    let folder = opening.state.join(STORES).join(&id);
    let at = |why: String| OpenError::Folder {
        folder: folder.clone(),
        why,
    };
    std::fs::create_dir_all(&folder)
        .map_err(|error| at(format!("its folder could not be made: {error}")))?;
    let lock = take_lock(&folder)?;
    let client_id = client_id(&folder, opening.first_client_id.as_deref())?;
    let halt = Halt::default();

    let sync = sync_options(&backend);
    let leader_folder = folder.clone();
    let booted: Arc<Mutex<Option<Leader>>> = Arc::default();
    let keep = booted.clone();
    let adapter = InMemoryAdapter {
        client_id: client_id.clone(),
        session_id: SESSION.into(),
        leader_builder: Some(Arc::new(move |builder| {
            builder
                .storage(Storage::Folder(leader_folder.clone()))
                .sync(sync.clone())
        })),
        on_leader: Some(Arc::new(move |leader| {
            *keep.lock().expect("the leader's slot") = Some(leader.clone());
        })),
        ..InMemoryAdapter::default()
    }
    .build();
    let livestore = |why: String| OpenError::LiveStore {
        folder: folder.clone(),
        why,
    };
    let store = create_store(StoreOptions::new(opening.schema, adapter, &id))
        .await
        .map_err(|error| livestore(error.to_string()))?;
    let leader = booted.lock().expect("the leader's slot").take();
    let Some(leader) = leader else {
        store.shutdown(None).await;
        return Err(livestore("its leader did not boot".to_string()));
    };

    let parts: Parts = Arc::new(Mutex::new(Some((store, leader))));
    let shut = CancellationToken::new();
    let (ended_tx, ended) = watch::channel(false);
    tasks.spawn(end(parts.clone(), lock, halt, stop, shut.clone(), ended_tx));
    Ok(OpenStore {
        id,
        folder,
        client_id,
        backend,
        parts,
        shut,
        ended,
    })
}

impl OpenStore {
    /// The store's id, `<name>_<drive>`.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The store's folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The store's client id, kept in its folder.
    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    /// The store's backend, fixed for as long as it is open.
    pub fn backend(&self) -> &Backend {
        &self.backend
    }

    /// LiveStore's store, for the tool's reads, until the store's end. A
    /// clone that the tool keeps past the end keeps the store's databases
    /// open.
    pub fn store(&self) -> Option<Store> {
        parts(&self.parts).as_ref().map(|(store, _)| store.clone())
    }

    /// LiveStore's leader of the store, until the store's end.
    pub fn leader(&self) -> Option<Leader> {
        parts(&self.parts)
            .as_ref()
            .map(|(_, leader)| leader.clone())
    }

    /// Commits `events` in one batch, all or none, and returns once the
    /// store's leader holds them in its event log in the store's folder.
    /// It waits on the leader alone, never on the network, and fails past
    /// [`HELD_WITHIN`], or where LiveStore refuses the commit or the
    /// leader stops, naming the store and why.
    pub async fn commit(&self, events: Vec<EventInput>) -> Result<(), CommitError> {
        let store_id = || self.id.clone();
        let taken = parts(&self.parts).clone();
        let Some((store, leader)) = taken else {
            return Err(CommitError::Refused {
                store: store_id(),
                why: "the store is shut".to_string(),
            });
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
        store.commit(events).map_err(|error| CommitError::Refused {
            store: store_id(),
            why: error.to_string(),
        })?;
        let head = store.sync_processor().sync_state().local_head;
        let held = tokio::time::timeout(HELD_WITHIN, async {
            loop {
                if states.borrow_and_update().local_head.compare(&head).is_ge() {
                    return Ok(());
                }
                if let Some(cause) = causes.borrow_and_update().as_ref() {
                    return Err(cause.to_string());
                }
                let gone = tokio::select! {
                    changed = states.changed() => changed.is_err(),
                    changed = causes.changed() => changed.is_err(),
                };
                if gone {
                    return Err("its leader is gone".to_string());
                }
            }
        })
        .await;
        match held {
            Ok(Ok(())) => Ok(()),
            Ok(Err(cause)) => Err(stopped(cause)),
            Err(_) => Err(CommitError::Unheld {
                store: store_id(),
                within: HELD_WITHIN,
            }),
        }
    }

    /// Shuts the store, once: its session drains, its leader stops, and
    /// then its lock goes. Returns once the store's end is done, whether
    /// this call, an earlier one or the stop token ended it.
    pub async fn shut(&self) {
        self.shut.cancel();
        let mut ended = self.ended.clone();
        let _ = ended.wait_for(|ended| *ended).await;
    }
}

impl Drop for OpenStore {
    /// A store dropped is shut, so its lock goes.
    fn drop(&mut self) {
        self.shut.cancel();
    }
}

/// The task that owns the store's end: it waits on `stop` or on the tool's
/// shut, whichever comes first, then halts the store's calls, takes the
/// store and its leader from the open store, drains the session, stops
/// the leader, waits for LiveStore to let the store's databases go, and
/// only then lets its lock go.
async fn end(
    held: Parts,
    lock: File,
    halt: Halt,
    stop: CancellationToken,
    shut: CancellationToken,
    ended: watch::Sender<bool>,
) {
    tokio::select! {
        () = stop.cancelled() => {}
        () = shut.cancelled() => {}
    }
    halt.halt();
    let taken = parts(&held).take();
    if let Some((store, leader)) = taken {
        store.shutdown(None).await;
        leader.shutdown().await;
        let databases = Arc::downgrade(leader.db());
        drop((store, leader));
        let _ = tokio::time::timeout(RELEASED_WITHIN, async {
            while databases.strong_count() > 0 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await;
    }
    drop(lock);
    ended.send_replace(true);
}

/// The leader's sync options for the backend `backend`. With no backend,
/// no failure of the leader is the network's, so the leader stops and
/// names its cause, and each commit then fails naming it.
fn sync_options(backend: &Backend) -> SyncOptions {
    match backend {
        Backend::None => SyncOptions {
            on_sync_error: OnSyncError::Shutdown,
            ..SyncOptions::default()
        },
        Backend::Cloud { .. } => SyncOptions::default(),
    }
}

/// The lock of the store's folder, taken with no wait.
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

/// The client id that the folder keeps, else `first`, else 16 random bytes
/// in lowercase hex, kept in the folder through a file beside it renamed
/// onto it.
fn client_id(folder: &Path, first: Option<&str>) -> Result<String, OpenError> {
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
    let made = match first {
        Some(first) if first.is_empty() || first.chars().any(char::is_whitespace) => {
            return Err(OpenError::ClientId(first.to_string()))
        }
        Some(first) => first.to_string(),
        None => {
            let mut bytes = [0u8; 16];
            getrandom::fill(&mut bytes)
                .map_err(|error| at(format!("no client id could be made: {error}")))?;
            bytes.iter().map(|byte| format!("{byte:02x}")).collect()
        }
    };
    let beside = folder.join(format!("{CLIENT_ID}.new"));
    std::fs::write(&beside, format!("{made}\n"))
        .and_then(|()| std::fs::rename(&beside, &path))
        .map_err(|error| at(format!("its client id could not be kept: {error}")))?;
    Ok(made)
}
