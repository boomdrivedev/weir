//! A store's end returns once its folder's locks are free, so that the
//! store opens again at once, though a child that the process forked holds
//! a copy of its locks; and where LiveStore's lock is still held at the
//! end's bound, the end says so, naming the folder. A store's open waits
//! for LiveStore's lock where a child still holds it, and says so at its
//! own bound (tool-stores). Each test runs in the kit. A forked child's wait runs on the kit's blocking pool,
//! so the paused clock stands still while the child holds its copies, as
//! it does while any real child runs, and the test moves it.

use std::fs::File;
use std::io::{PipeWriter, Read as _, Write as _};
use std::os::fd::AsRawFd as _;
use std::os::unix::process::CommandExt as _;
use std::path::PathBuf;
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use tokio::task::JoinHandle;

use crate::kit::{self, Kit, Setup};
use crate::store::{
    open, EndError, Folders, OpenError, OpenStore, Opening, EVENT_LOG_LOCK, LEADER_LOCK,
    RELEASED_WITHIN,
};
use crate::tests::{build, test_store, test_store_spoken, written};

/// The note that each test commits before the store's end.
const NOTE: &str = "note-00000001";

/// The byte that lets a held child go on to its program.
const GO: u8 = 1;

/// The byte that lets a held child end without starting its program.
const END: u8 = 2;

/// How many threads write and sync files while
/// [`each_lock_is_free_once_the_child_holding_it_has_ended`] runs.
const SYNCING: usize = 8;

/// How many children [`each_lock_is_free_once_the_child_holding_it_has_ended`]
/// holds and ends, one after another.
const ROUNDS: usize = 3;

/// How many locks each child of
/// [`each_lock_is_free_once_the_child_holding_it_has_ended`] holds a copy
/// of.
const LOCKS: usize = 32;

/// One test at a time holds forked children, so that no test's held child
/// holds a copy of the locks of another of these tests' stores.
static HOLDING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A child forked from the test's process and held between its fork and
/// the start of its program. Until then, it holds a copy of each file that
/// the process had open when it forked, the locks of an open store among
/// them, as each child that the process starts does for a moment.
///
/// The child is held for longer than a moment, so at once it closes its
/// copy of each socket and pipe but its own. A connection or a pipe of
/// another test in the process then closes when that test closes it, and
/// not when the child goes on.
///
/// On macOS, a lock taken with `flock` can stay held after a child that
/// held a copy of its descriptor starts its program, and after that child
/// has ended, for up to a second while other threads of the process sync
/// files, as the suite's other tests do. A child that ends without starting
/// its program leaves the lock free once it has ended.
struct Forked {
    go: PipeWriter,
    status: Option<JoinHandle<std::io::Result<ExitStatus>>>,
}

impl Forked {
    /// Forks the child, and returns once it holds its copies.
    async fn hold() -> Forked {
        let (mut held, holds) = std::io::pipe().expect("a pipe");
        let (waits, go) = std::io::pipe().expect("a pipe");
        let (holds_fd, waits_fd, go_fd) = (holds.as_raw_fd(), waits.as_raw_fd(), go.as_raw_fd());
        let status = tokio::task::spawn_blocking(move || {
            let mut command = Command::new("true");
            // SAFETY: getdtablesize reads the process's limit. Between its
            // fork and the start of its program, the child calls only close,
            // fstat, write, read and _exit, each safe there.
            let most = unsafe { libc::getdtablesize() };
            unsafe {
                command.pre_exec(move || {
                    libc::close(go_fd);
                    for fd in 3..most {
                        if fd == holds_fd || fd == waits_fd {
                            continue;
                        }
                        let mut stat: libc::stat = std::mem::zeroed();
                        if libc::fstat(fd, &raw mut stat) == 0 {
                            let kind = stat.st_mode & libc::S_IFMT;
                            if kind == libc::S_IFSOCK || kind == libc::S_IFIFO {
                                libc::close(fd);
                            }
                        }
                    }
                    let byte = 1u8;
                    libc::write(holds_fd, (&raw const byte).cast(), 1);
                    let mut byte = 0u8;
                    libc::read(waits_fd, (&raw mut byte).cast(), 1);
                    if byte != GO {
                        libc::_exit(0);
                    }
                    Ok(())
                });
            }
            let status = command.status();
            drop((holds, waits));
            status
        });
        tokio::task::spawn_blocking(move || held.read_exact(&mut [0u8; 1]))
            .await
            .expect("the read's task")
            .expect("the child forked");
        Forked {
            go,
            status: Some(status),
        }
    }

    /// Lets the child go on to its program, and waits on it.
    async fn release(self) {
        self.let_go(GO).await;
    }

    /// Lets the child end without starting its program, and waits on it,
    /// so that each lock it held a copy of is free once this returns.
    async fn end(self) {
        self.let_go(END).await;
    }

    /// Sends the child `how`, [`GO`] or [`END`], and waits on it.
    async fn let_go(mut self, how: u8) {
        self.go.write_all(&[how]).expect("the child let go");
        let status = self.status.take().expect("the child's wait");
        let status = status.await.expect("the wait's task").expect("the child");
        assert!(status.success(), "{status}");
    }
}

impl Drop for Forked {
    /// A child that its test did not release, as where the test failed,
    /// goes on to its program all the same.
    fn drop(&mut self) {
        if self.status.is_some() {
            let _ = self.go.write_all(&[GO]);
        }
    }
}

/// Threads that each write a file and sync it, and take and let go a lock
/// of their own, again and again, in a scratch folder, until the value is
/// dropped. It counts the syncs.
struct Syncing {
    stop: Arc<AtomicBool>,
    synced: Arc<(Mutex<usize>, Condvar)>,
    threads: Vec<thread::JoinHandle<()>>,
    _folder: tempfile::TempDir,
}

impl Syncing {
    /// Starts `count` threads.
    fn start(count: usize) -> Syncing {
        let folder = tempfile::TempDir::new().expect("the syncing folder");
        let stop = Arc::new(AtomicBool::new(false));
        let synced = Arc::new((Mutex::new(0), Condvar::new()));
        let threads = (0..count)
            .map(|at| {
                let path = folder.path().join(format!("{at}.bin"));
                let lock = folder.path().join(format!("{at}.lock"));
                let (stop, synced) = (stop.clone(), synced.clone());
                thread::spawn(move || {
                    while !stop.load(Ordering::Relaxed) {
                        let mut file = File::create(&path).expect("a file to sync");
                        file.write_all(&[0; 4096]).expect("a write");
                        file.sync_all().expect("a sync");
                        let lock = File::create(&lock).expect("a lock");
                        let _ = lock.try_lock();
                        *synced.0.lock().expect("the count") += 1;
                        synced.1.notify_all();
                    }
                })
            })
            .collect();
        Syncing {
            stop,
            synced,
            threads,
            _folder: folder,
        }
    }

    /// Returns once the threads have synced `more` times since the call.
    fn synced(&self, more: usize) {
        let (count, changed) = &*self.synced;
        let count = count.lock().expect("the count");
        let from = *count;
        let _count = changed
            .wait_while(count, |count| *count < from + more)
            .expect("the count");
    }
}

impl Drop for Syncing {
    /// Stops each thread and waits for it.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// Moves the paused clock on by at most `span`, 10 milliseconds at a time,
/// and stops once `task` has ended.
async fn moved<T>(task: &JoinHandle<T>, span: Duration) {
    let step = Duration::from_millis(10);
    let mut moved = Duration::ZERO;
    while moved < span && !task.is_finished() {
        tokio::time::advance(step).await;
        tokio::task::yield_now().await;
        moved += step;
    }
}

/// The kit's store, open, with the note [`NOTE`] committed.
async fn with_note(kit: &Kit) -> OpenStore {
    let store = kit.store(test_store(), test_store_spoken()).await;
    store.commit(vec![written(NOTE, "Milk.")]).await.unwrap();
    assert!(store.folder().join(EVENT_LOG_LOCK).is_file());
    store
}

/// The kit's store, opened as [`Kit::store`] opens it, or the opening's
/// refusal.
async fn opened(kit: Kit) -> Result<OpenStore, OpenError> {
    let folders = Folders {
        data: kit.data().to_path_buf(),
        state: kit.state().to_path_buf(),
    };
    open(
        Opening::new(
            &folders,
            kit::STORE,
            kit::DRIVE,
            test_store(),
            test_store_spoken(),
            build(),
        ),
        kit.tasks().tracker(),
        kit.tasks().token().child_token(),
    )
    .await
}

/// The kit's store with the note [`NOTE`], shut while a held child holds a
/// copy of LiveStore's lock, so that the end lets `leader.lock` go at its
/// bound and says so: the store's folder, and the child, which holds
/// LiveStore's lock still.
async fn ended_at_the_bound(kit: &Kit) -> (PathBuf, Forked) {
    let store = with_note(kit).await;
    let folder = store.folder().to_path_buf();
    let child = Forked::hold().await;
    let closing = tokio::spawn(async move { store.shut().await });
    moved(&closing, RELEASED_WITHIN + Duration::from_secs(1)).await;
    assert!(closing.is_finished(), "the end ran past its bound");
    let refusal = closing.await.unwrap().expect_err("the end says so");
    assert_eq!(
        refusal,
        EndError::Held {
            folder: folder.clone(),
            within: RELEASED_WITHIN,
        }
    );
    assert_eq!(
        refusal.to_string(),
        format!(
            "LiveStore's lock eventlog.db.lock in the store at {} was still held after 5 seconds, so the store's end let leader.lock go all the same",
            folder.display()
        )
    );
    (folder, child)
}

/// The text of the note [`NOTE`] in `store`.
fn text(store: &OpenStore) -> String {
    let rows = store
        .store()
        .unwrap()
        .query_raw(
            &format!(r#"select "text" from "notes" where "id" = '{NOTE}'"#),
            &[],
        )
        .unwrap();
    rows[0]["text"].as_str().unwrap().to_string()
}

/// Whether no one holds the lock at `path`, which it takes and lets go.
fn free(path: &std::path::Path) -> bool {
    let file = File::open(path).unwrap();
    let taken = file.try_lock().is_ok();
    file.unlock().unwrap();
    taken
}

#[test]
fn a_store_opened_again_right_after_its_end() {
    kit::run(Setup::default(), |kit| async move {
        let store = with_note(&kit).await;
        store.shut().await.unwrap();
        let again = kit.store(test_store(), test_store_spoken()).await;
        assert_eq!(text(&again), "Milk.");
        again.shut().await.unwrap();
    });
}

#[test]
fn a_forked_child_holds_the_stores_locks_across_its_end() {
    kit::run(Setup::default(), |kit| async move {
        let _holding = HOLDING.lock().await;
        let store = with_note(&kit).await;
        // A child forked while the store is open holds a copy of each of
        // its locks, and the end waits until LiveStore's is let go.
        let first = Forked::hold().await;
        let closing = tokio::spawn(async move { store.shut().await });
        moved(&closing, Duration::from_secs(1)).await;
        assert!(
            !closing.is_finished(),
            "the end returned while a child held LiveStore's lock"
        );
        // A child forked while the end waits holds a copy of the store's
        // own lock, which the end lets go for each copy.
        let second = Forked::hold().await;
        first.release().await;
        closing.await.unwrap().unwrap();
        let again = kit.store(test_store(), test_store_spoken()).await;
        assert_eq!(text(&again), "Milk.");
        second.release().await;
        again.shut().await.unwrap();
    });
}

#[test]
fn livestores_lock_still_held_at_the_bound() {
    kit::run(Setup::default(), |kit| async move {
        let _holding = HOLDING.lock().await;
        let (folder, child) = ended_at_the_bound(&kit).await;
        assert!(!free(&folder.join(EVENT_LOG_LOCK)), "LiveStore's lock");
        assert!(free(&folder.join(LEADER_LOCK)), "the store's own lock");
        child.release().await;
        let again = kit.store(test_store(), test_store_spoken()).await;
        assert_eq!(text(&again), "Milk.");
        again.shut().await.unwrap();
    });
}

#[test]
fn a_store_opened_while_a_child_holds_livestores_lock() {
    kit::run(Setup::default(), |kit| async move {
        let _holding = HOLDING.lock().await;
        let (folder, child) = ended_at_the_bound(&kit).await;
        let opening = tokio::spawn(opened(kit.clone()));
        moved(&opening, Duration::from_secs(1)).await;
        assert!(
            !opening.is_finished(),
            "the opening returned while a child held LiveStore's lock: {:?}",
            opening.await.unwrap()
        );
        assert!(!free(&folder.join(EVENT_LOG_LOCK)), "LiveStore's lock");
        assert!(
            !free(&folder.join(LEADER_LOCK)),
            "the opening holds the store's own lock while it waits"
        );
        child.release().await;
        let again = opening.await.unwrap().unwrap();
        assert_eq!(text(&again), "Milk.");
        again.shut().await.unwrap();
    });
}

#[test]
fn livestores_lock_still_held_at_the_opens_bound() {
    kit::run(Setup::default(), |kit| async move {
        let _holding = HOLDING.lock().await;
        let (folder, child) = ended_at_the_bound(&kit).await;
        let opening = tokio::spawn(opened(kit.clone()));
        moved(&opening, RELEASED_WITHIN + Duration::from_secs(1)).await;
        assert!(opening.is_finished(), "the opening ran past its bound");
        let refusal = opening.await.unwrap().expect_err("the opening says so");
        assert!(
            matches!(
                &refusal,
                OpenError::LiveStoreHeld { folder: held, within }
                    if *held == folder && *within == RELEASED_WITHIN
            ),
            "{refusal:?}"
        );
        assert_eq!(
            refusal.to_string(),
            format!(
                "LiveStore's lock eventlog.db.lock in the store at {} was still held after 5 seconds, so the store did not open",
                folder.display()
            )
        );
        assert!(!free(&folder.join(EVENT_LOG_LOCK)), "LiveStore's lock");
        assert!(free(&folder.join(LEADER_LOCK)), "the store's own lock");
        child.release().await;
        let again = kit.store(test_store(), test_store_spoken()).await;
        assert_eq!(text(&again), "Milk.");
        again.shut().await.unwrap();
    });
}

/// Each lock that a held child holds a copy of is free once the child has
/// ended, [`LOCKS`] locks to a child and child after child, while
/// [`SYNCING`] threads of the process write and sync files, as the suite's
/// other tests do with their stores. Each child is let go once the threads
/// have synced while it holds its copies.
#[test]
fn each_lock_is_free_once_the_child_holding_it_has_ended() {
    kit::run(Setup::default(), |kit| async move {
        let _holding = HOLDING.lock().await;
        let syncing = Syncing::start(SYNCING);
        for round in 0..ROUNDS {
            let paths: Vec<_> = (0..LOCKS)
                .map(|at| kit.state().join(format!("{round}-{at}.lock")))
                .collect();
            let locks: Vec<_> = paths
                .iter()
                .map(|path| {
                    let lock = File::create(path).unwrap();
                    lock.try_lock().unwrap();
                    lock
                })
                .collect();
            let child = Forked::hold().await;
            drop(locks);
            assert!(
                paths.iter().all(|path| !free(path)),
                "round {round}: the child holds each lock"
            );
            syncing.synced(SYNCING);
            child.end().await;
            let held: Vec<_> = paths.iter().filter(|path| !free(path)).collect();
            assert!(
                held.is_empty(),
                "round {round}: {} of {LOCKS} locks were still held once their child had ended",
                held.len()
            );
        }
    });
}
