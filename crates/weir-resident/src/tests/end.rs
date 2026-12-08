//! A store's end returns once its folder's locks are free, so that the
//! store opens again at once, though a child that the process forked holds
//! a copy of its locks; and where LiveStore's lock is still held at the
//! end's bound, the end says so, naming the folder, and the store opens
//! again once every copy of that lock is let go (tool-stores). Each test
//! runs in the kit. A forked child's wait runs on the kit's blocking pool,
//! so the paused clock stands still while the child holds its copies, as
//! it does while any real child runs, and the test moves it.

use std::fs::File;
use std::io::{PipeWriter, Read as _, Write as _};
use std::os::fd::AsRawFd as _;
use std::os::unix::process::CommandExt as _;
use std::process::{Command, ExitStatus};
use std::time::Duration;

use tokio::task::JoinHandle;

use crate::kit::{self, Kit, Setup};
use crate::store::{EndError, OpenStore, EVENT_LOG_LOCK, LEADER_LOCK, RELEASED_WITHIN};
use crate::tests::{test_store, test_store_spoken, written};

/// The note that each test commits before the store's end.
const NOTE: &str = "note-00000001";

/// How long, on the system's clock, a test waits for a lock that its own
/// child has let go to be free.
const LET_GO_WITHIN: Duration = Duration::from_secs(5);

/// One test at a time holds forked children, so that no two tests'
/// children each hold a copy of the other's pipe and wait on it.
static HOLDING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A child forked from the test's process and held between its fork and
/// the start of its program. Until then, it holds a copy of each
/// descriptor that the process had open when it forked, the locks of an
/// open store among them, as each child that the process starts does for
/// a moment.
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
            // SAFETY: between its fork and the start of its program, the
            // child calls only close, write and read, each safe there.
            unsafe {
                command.pre_exec(move || {
                    libc::close(go_fd);
                    let byte = 1u8;
                    libc::write(holds_fd, (&raw const byte).cast(), 1);
                    let mut byte = 0u8;
                    libc::read(waits_fd, (&raw mut byte).cast(), 1);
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
    async fn release(mut self) {
        self.go.write_all(&[1]).expect("the child let go");
        let status = self.status.take().expect("the child's wait");
        let status = status.await.expect("the wait's task").expect("the child");
        assert!(status.success(), "{status}");
    }
}

impl Drop for Forked {
    /// A child that its test did not let go, as where the test failed, goes
    /// on to its program all the same.
    fn drop(&mut self) {
        if self.status.is_some() {
            let _ = self.go.write_all(&[1]);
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

/// Returns once no one holds the lock at `path`, looking every 10
/// milliseconds on the system's clock for at most [`LET_GO_WITHIN`]. It
/// waits on the kit's blocking pool, so the paused clock stands still.
/// Another test's child, forked while the store was open, holds a copy of
/// the store's locks until it starts its program, as this file's children
/// do, so the lock can still be held after the test's own child lets go
/// (a-stores-end-looks-at-livestores-lock-on-the-blocking-pool).
async fn let_go(path: std::path::PathBuf) {
    let named = path.display().to_string();
    let freed = tokio::task::spawn_blocking(move || {
        let started = std::time::Instant::now();
        while !free(&path) {
            if started.elapsed() >= LET_GO_WITHIN {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        true
    })
    .await
    .expect("the wait's task");
    assert!(
        freed,
        "the lock {named} was still held {} seconds after the test's child let it go",
        LET_GO_WITHIN.as_secs()
    );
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
        let store = with_note(&kit).await;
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
        assert!(!free(&folder.join(EVENT_LOG_LOCK)), "LiveStore's lock");
        assert!(free(&folder.join(LEADER_LOCK)), "the store's own lock");
        child.release().await;
        let_go(folder.join(EVENT_LOG_LOCK)).await;
        let again = kit.store(test_store(), test_store_spoken()).await;
        assert_eq!(text(&again), "Milk.");
        again.shut().await.unwrap();
    });
}
