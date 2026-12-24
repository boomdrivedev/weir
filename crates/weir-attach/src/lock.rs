//! The exclusive lock on the folder of the host's `host.toml` files, which
//! a drive's make, an attach and a copy each hold while they write there, so
//! that writers at once take turns. The lock is the folder's own, and leaves
//! no file behind.

use std::fs::{File, TryLockError};
use std::io;
use std::path::Path;
use std::time::Duration;

use weir_bounded::Halt;

use crate::attachment::AttachmentError;

/// The wait between two tries of a lock that is awaited.
const AGAIN: Duration = Duration::from_millis(50);

/// Makes `folder` where none is, and holds an exclusive lock on it until
/// the file that it answers drops. It blocks its thread while another
/// writer holds the lock.
pub(crate) fn lock(folder: &Path) -> Result<File, AttachmentError> {
    let opened = opened(folder)?;
    opened.lock().map_err(|error| failed(folder, error))?;
    Ok(opened)
}

/// As [`lock`], trying again on tokio's clock, so that it blocks no thread
/// of its caller's runtime, on which the lock's holder may run. It answers
/// `None` where `halt` was set before the lock was held.
pub(crate) async fn lock_awaited(
    folder: &Path,
    halt: &Halt,
) -> Result<Option<File>, AttachmentError> {
    let opened = opened(folder)?;
    loop {
        if halt.halted() {
            return Ok(None);
        }
        match opened.try_lock() {
            Ok(()) => return Ok(Some(opened)),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(error)) => return Err(failed(folder, error)),
        }
        tokio::select! {
            biased;
            () = halt.wait() => {}
            () = tokio::time::sleep(AGAIN) => {}
        }
    }
}

/// `folder`, opened for its lock, made where none is.
fn opened(folder: &Path) -> Result<File, AttachmentError> {
    std::fs::create_dir_all(folder).map_err(|error| failed(folder, error))?;
    File::open(folder).map_err(|error| failed(folder, error))
}

/// The error of an I/O on `folder`.
fn failed(folder: &Path, error: io::Error) -> AttachmentError {
    AttachmentError::Io {
        path: folder.to_path_buf(),
        error,
    }
}
