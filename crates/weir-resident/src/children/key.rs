//! A resident's children as the child call through which `weir-attach`
//! reads the host's key, and keeps and reads a tool's secret in the macOS
//! keychain: each run is a child of the resident, with its
//! group, its record, its limit, its halt and its end at the stop
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call).
//!
//! A run takes no place under the tool's limit: a tool whose children fill
//! it for hours still reads its key to sync.
//!
//! Its input or its output may be a key or a secret, so each goes through a
//! pipe, the output into memory that is wiped, and lies in no file, not even an unnamed temporary one
//! (the-hosts-key-is-kept-only-in-the-hosts-credential-store). Every other
//! run writes its output to a file, since a process that leaves the group
//! and keeps a pipe would hold the call past its limit. Here the run's limit
//! and its halt end the use of the pipes too, so none does
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds).

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::process::{Command, Stdio};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::ChildStdin;
use tokio::time::Instant;
use weir_attach::{Runs, StoreEnd, StoreInput, StoreRun};
use weir_bounded::{grouped, Halt, Stopped};
use zeroize::Zeroizing;

use super::{owner, Call, Children, Place};

/// How much of the output past what a run keeps is read, and dropped, at
/// one time.
const DROPPED: usize = 1024;

impl Runs for Children {
    fn run<'a>(
        &'a self,
        run: StoreRun,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = io::Result<StoreEnd>> + Send + 'a>> {
        Box::pin(self.run_for_store(run, halt))
    }
}

/// The end of a run that `stopped` came before: no process ran.
fn unrun(stopped: Stopped) -> StoreEnd {
    StoreEnd {
        status: None,
        stopped: Some(stopped),
        output: Zeroizing::default(),
        cut: false,
    }
}

impl Children {
    /// Runs `run` beside the tool's limit, its input written to a pipe and
    /// its output read from one beside the wait for its end, all to its
    /// limit or `halt`.
    async fn run_for_store(&self, run: StoreRun, halt: &Halt) -> io::Result<StoreEnd> {
        let until = Instant::now().checked_add(run.limit);
        if halt.halted() {
            return Ok(unrun(Stopped::Halted));
        }
        let mut command = Command::new(&run.program);
        command
            .args(&run.args)
            .stdin(match run.input {
                Some(_) => Stdio::piped(),
                None => Stdio::null(),
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let call = Call::new(run.what, command, run.limit);
        let mut child = match self.begin(call, halt, Place::Beside).await? {
            Ok(child) => child,
            Err(stopped) => return Ok(unrun(stopped)),
        };
        let pipe = child.stdout().ok_or_else(|| {
            io::Error::other(format!("the output of the child `{}` is no pipe", run.what))
        })?;
        let gives = given_to(child.stdin(), run.input);
        let pipes = async { tokio::join!(gives, kept_of(pipe, run.kept)) };
        let pipes = grouped(pipes, owner::until(until), halt);
        let (exit, piped) = tokio::join!(child.wait_or_halt(halt), pipes);
        let exit = exit?;
        let ((given, read), unread) = match piped {
            Ok(piped) => (piped, None),
            Err(stopped) => ((Ok(()), Ok(Default::default())), Some(stopped)),
        };
        // A run that was stopped gives no output that anyone reads, so what
        // its pipe said then matters to no one.
        let stopped = exit.stopped.or(unread);
        let (output, cut) = match stopped {
            Some(_) => Default::default(),
            None => {
                // A run that failed says why by its exit, whether or not it
                // took its input.
                if exit.status.success() {
                    given?;
                }
                read?
            }
        };
        Ok(StoreEnd {
            status: Some(exit.status),
            stopped,
            output,
            cut,
        })
    }
}

/// Writes `input` to `pipe`, then closes it.
async fn given_to(pipe: Option<ChildStdin>, input: Option<StoreInput>) -> io::Result<()> {
    match (pipe, input) {
        (Some(mut pipe), Some(input)) => pipe.write_all(input.as_bytes()).await,
        _ => Ok(()),
    }
}

/// What `pipe` gives to its end: its first `kept` bytes, and whether it gave
/// more, which is dropped. The bytes are read in place into memory made at
/// its full length, so no copy is left in memory that is not wiped.
async fn kept_of(
    mut pipe: impl AsyncRead + Unpin,
    kept: usize,
) -> io::Result<(Zeroizing<Vec<u8>>, bool)> {
    let mut output = Zeroizing::new(vec![0; kept]);
    let mut held = 0;
    while held < kept {
        match pipe.read(&mut output[held..]).await? {
            0 => {
                output.truncate(held);
                return Ok((output, false));
            }
            read => held += read,
        }
    }
    let mut rest = Zeroizing::new([0u8; DROPPED]);
    let mut cut = false;
    while pipe.read(rest.as_mut_slice()).await? > 0 {
        cut = true;
    }
    Ok((output, cut))
}
