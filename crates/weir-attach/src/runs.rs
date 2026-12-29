//! The child call through which weir reads a host's key, and on macOS keeps
//! and reads a tool's secret: its caller gives it, and weir starts no
//! process of its own for any of them
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call).
//! weir-resident's children are such a child call.
//!
//! Each is awaited, so it blocks no thread of its caller's runtime, and
//! each run ends at [`KEY_READ_FOR`] or its caller's halt,
//! whichever comes first, its whole group with it
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds). The run's
//! output, a key or a secret, comes back in memory that is wiped and lies in
//! no file (the-hosts-key-is-kept-only-in-the-hosts-credential-store).

use std::ffi::OsString;
use std::fmt;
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
/// included, and on macOS one run for a keep or a read of a tool's secret.
/// A read takes tens of milliseconds, and a resident may not wait
/// on a person at a locked keychain past its client's bound for a line.
pub const KEY_READ_FOR: Duration = Duration::from_secs(10);

/// The most of a run's output that a read of the key keeps: the key's 64
/// hex digits and the end of their line, with room to spare.
pub(crate) const KEY_KEPT: usize = 128;

/// What a [`StoreRun`] reads on its standard input, which may hold a secret:
/// it lies in memory that is wiped, and its debug form is `StoreInput(..)`.
#[derive(Clone, PartialEq, Eq)]
pub struct StoreInput(Zeroizing<String>);

impl StoreInput {
    /// The input of `text`.
    pub(crate) fn new(text: Zeroizing<String>) -> StoreInput {
        StoreInput(text)
    }

    /// The input's bytes.
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl fmt::Debug for StoreInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StoreInput(..)")
    }
}

/// One run of the credential store's program for a read of the host's key,
/// or for a keep or a read of a tool's secret. Its standard error is
/// `/dev/null`. Only its input may hold a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreRun {
    /// The word for the run, such as `systemd-creds decrypt`, which an
    /// error and a child's record name.
    pub what: &'static str,
    /// The program.
    pub program: PathBuf,
    /// Its arguments.
    pub args: Vec<OsString>,
    /// What it reads on its standard input, then the end of the input;
    /// `/dev/null` where there is none.
    pub input: Option<StoreInput>,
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

/// The child call that a caller gives for the runs of its credential store.
///
/// An implementation runs the program in a process group of its own, to the
/// run's limit or `halt`, whichever comes first, and ends the whole group at
/// it. A run begun with its halt set starts no process and is said halted.
/// It gives the input and takes the output through pipes, the output into
/// memory that is wiped, and writes none of either to a file, a record or a
/// log.
pub trait Runs: Send + Sync {
    /// Runs `run`, or gives why its program did not start or its output did
    /// not read, or why the program did not take its input. The words of
    /// that error hold none of the input or the output.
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
    /// at `kept` bytes, as it then gave no `wanted`. The refusal holds none
    /// of it.
    pub(crate) fn whole(
        self,
        what: &str,
        kept: usize,
        wanted: &str,
    ) -> Result<Zeroizing<Vec<u8>>, KeyError> {
        if self.cut {
            return Err(KeyError::Store {
                run: what.to_string(),
                why: format!("printed more than {kept} bytes, so it gave no {wanted}"),
            });
        }
        Ok(self.output)
    }
}
