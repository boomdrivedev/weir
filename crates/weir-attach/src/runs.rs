//! The child call through which weir reads a host's key: its caller gives
//! it, and weir starts no process of its own for the read
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call).
//! weir-resident's children are such a child call.
//!
//! The read is awaited, so it blocks no thread of its caller's runtime,
//! and each run of it ends at [`KEY_READ_FOR`] or its caller's halt,
//! whichever comes first, its whole group with it
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds). The run's
//! output, which is the key, comes back in memory that is wiped and lies in
//! no file (the-hosts-key-is-kept-only-in-the-hosts-credential-store).

use std::ffi::OsString;
use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::ExitStatus;
use std::time::Duration;

use weir_bounded::{Halt, Stopped};
use zeroize::Zeroizing;

use crate::key::KeyError;

/// The most that one run for a read of the host's key may take, its start
/// included. A read takes tens of milliseconds, and a resident may not wait
/// on a person at a locked keychain past its client's bound for a line.
pub const KEY_READ_FOR: Duration = Duration::from_secs(10);

/// The most of a run's output that a read of the key keeps: the key's 64
/// hex digits and the end of their line, with room to spare.
pub(crate) const KEY_KEPT: usize = 128;

/// One run of the credential store's program for a read of the host's key.
/// Its standard input and its standard error are `/dev/null`. It holds no
/// secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreRun {
    /// The word for the run, such as `systemd-creds decrypt`, which an
    /// error and a child's record name.
    pub what: &'static str,
    /// The program.
    pub program: PathBuf,
    /// Its arguments.
    pub args: Vec<OsString>,
    /// The most that the run may take, its start included.
    pub limit: Duration,
    /// The most bytes of its standard output that the run keeps.
    pub kept: usize,
}

/// How a [`StoreRun`] ended. Its output may be a key, so it has no debug
/// form.
pub struct StoreEnd {
    /// The program's exit, or none where no process ran.
    pub status: Option<ExitStatus>,
    /// What ended the run before it ended by itself, its limit or its
    /// caller's halt.
    pub stopped: Option<Stopped>,
    /// The first bytes of its standard output, as many as the run keeps, in
    /// memory that is wiped.
    pub output: Zeroizing<Vec<u8>>,
    /// Whether it printed more than the run keeps.
    pub cut: bool,
}

/// The child call that a caller gives for the read of a host's key.
///
/// An implementation runs the program in a process group of its own, to the
/// run's limit or `halt`, whichever comes first, and ends the whole group at
/// it. A run begun with its halt set starts no process and is said halted.
/// It takes the output through a pipe into memory that is wiped, and writes
/// none of it to a file, a record or a log.
pub trait Runs: Send + Sync {
    /// Runs `run`, or gives why its program did not start or its output did
    /// not read. The words of that error hold none of the output.
    fn run<'a>(
        &'a self,
        run: StoreRun,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = io::Result<StoreEnd>> + Send + 'a>>;
}

impl StoreEnd {
    /// The run's exit, or the failure of a run `what` that its `limit` or
    /// its halt stopped.
    pub(crate) fn exit(&self, what: &str, limit: Duration) -> Result<ExitStatus, KeyError> {
        let run = what.to_string();
        match (self.stopped, self.status) {
            (Some(Stopped::Halted), _) => Err(KeyError::Halted { run }),
            (Some(Stopped::AtLimit), _) => Err(KeyError::Stopped { run, limit }),
            (None, Some(status)) => Ok(status),
            (None, None) => Err(KeyError::Store {
                run,
                why: "did not run".to_string(),
            }),
        }
    }

    /// The output of a run `what` that ended well, refused where it was cut
    /// at `kept` bytes. The refusal holds none of it.
    pub(crate) fn whole(self, what: &str, kept: usize) -> Result<Zeroizing<Vec<u8>>, KeyError> {
        if self.cut {
            return Err(KeyError::Store {
                run: what.to_string(),
                why: format!("printed more than {kept} bytes, so it gave no host's key"),
            });
        }
        Ok(self.output)
    }
}
