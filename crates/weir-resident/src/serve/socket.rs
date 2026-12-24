//! The making of a resident's socket: in the place of one that no process
//! answers on, and never in the place of one that a process does, or of a
//! file (residents-speak-json-lines-over-a-unix-socket).
//!
//! Two residents that start at once take turns by a lock on the file
//! `<path>.lock`, which stays. A resident leaves its socket when it ends,
//! as removing it could remove a successor's. The folder of the socket is
//! the tool's.

use std::fmt;
use std::fs::{File, OpenOptions, Permissions, TryLockError};
use std::io;
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::net::{UnixListener, UnixSocket, UnixStream};
use tokio::time::Instant;

/// How long a start waits for another that is making the same socket.
const LOCKED_WITHIN: Duration = Duration::from_secs(5);

/// How often it tries the lock meanwhile.
const TRIES_EVERY: Duration = Duration::from_millis(10);

/// How many connections may wait to be taken.
const WAITING: u32 = 1024;

/// Why a resident's socket was not made. Whatever is at the path is as it
/// was, but where making the new socket itself failed.
#[derive(Debug)]
pub enum SocketError {
    /// A process answers on the socket.
    Answered {
        /// The socket's path.
        path: PathBuf,
    },
    /// The path holds something that is not a socket.
    NotASocket {
        /// The socket's path.
        path: PathBuf,
    },
    /// The operating system refused a step.
    Io {
        /// The path that the step was on.
        path: PathBuf,
        /// The step, in words.
        step: &'static str,
        /// The operating system's error.
        error: io::Error,
    },
}

impl fmt::Display for SocketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SocketError::Answered { path } => write!(
                f,
                "a process already answers on the socket {}",
                path.display()
            ),
            SocketError::NotASocket { path } => write!(
                f,
                "{} is not a socket, so no socket was made in its place",
                path.display()
            ),
            SocketError::Io { path, step, error } => {
                write!(f, "could not {step} {}: {error}", path.display())
            }
        }
    }
}

impl std::error::Error for SocketError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SocketError::Io { error, .. } => Some(error),
            SocketError::Answered { .. } | SocketError::NotASocket { .. } => None,
        }
    }
}

/// A listening socket at `path` that its owner alone reads and writes.
pub(crate) async fn listening(path: &Path) -> Result<UnixListener, SocketError> {
    let mut beside = path.as_os_str().to_os_string();
    beside.push(".lock");
    let beside = PathBuf::from(beside);
    let lock = locked(&beside).await.map_err(failed(&beside, "lock"))?;
    let made = made(path).await;
    // A child that this process is starting can hold the file open for a
    // moment more, so the drop alone would not let the lock go.
    lock.unlock().map_err(failed(&beside, "unlock"))?;
    made
}

/// The refusal of `step` on `path`.
fn failed(path: &Path, step: &'static str) -> impl FnOnce(io::Error) -> SocketError {
    let path = path.to_path_buf();
    move |error| SocketError::Io { path, step, error }
}

/// The file `path`, locked by this process.
async fn locked(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)?;
    let until = Instant::now() + LOCKED_WITHIN;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) if Instant::now() < until => {
                tokio::time::sleep(TRIES_EVERY).await;
            }
            Err(TryLockError::WouldBlock) => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "another process holds it",
                ))
            }
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
}

/// Makes the socket, while the lock is held.
async fn made(path: &Path) -> Result<UnixListener, SocketError> {
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(failed(path, "look at")(error)),
        Ok(held) if !held.file_type().is_socket() => {
            return Err(SocketError::NotASocket {
                path: path.to_path_buf(),
            })
        }
        // Only a refused connection says that no process listens. Any other
        // failure can come from a process that does.
        Ok(_) => match UnixStream::connect(path).await {
            Ok(_) => {
                return Err(SocketError::Answered {
                    path: path.to_path_buf(),
                })
            }
            Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
                std::fs::remove_file(path).map_err(failed(path, "remove the ended socket"))?;
            }
            Err(error) => return Err(failed(path, "connect to")(error)),
        },
    }
    let socket = UnixSocket::new_stream().map_err(failed(path, "make a socket for"))?;
    socket.bind(path).map_err(failed(path, "bind"))?;
    // A bound socket that does not listen refuses each connection, so no
    // caller comes in under a wider mode.
    std::fs::set_permissions(path, Permissions::from_mode(0o600))
        .map_err(failed(path, "set the mode of"))?;
    socket.listen(WAITING).map_err(failed(path, "listen on"))
}
