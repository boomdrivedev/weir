//! The child call of a process with no runtime, such as a client, a run's
//! supervisor or a hook: the same group, the same kill on drop and the same
//! record, under the owner that the process names, and a call run to its
//! end through weir-bounded, with the call's own limit and grace
//! (a-try-waits-a-bounded-time-for-its-group-after-the-kill).

use std::ffi::OsStr;
use std::fmt;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{ChildStderr, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::time::Duration;

use process_wrap::std::{ChildWrapper, CommandWrap, KillOnDrop, ProcessGroup};
use weir_bounded::{end_group, output_given, Ended, Halt};

use super::record::{self, Owner, Recorder};
use super::sweep::{self, Running};
use super::{given, open_folder, unstarted, Call, Run, OWNER};

/// The child call of a process with no runtime: the folder of the
/// records, open, and the owner that they name.
#[derive(Clone)]
pub struct Direct {
    folder: PathBuf,
    open: Arc<OwnedFd>,
    owner: Owner,
}

impl fmt::Debug for Direct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Direct")
            .field("folder", &self.folder)
            .field("owner", &self.owner)
            .finish_non_exhaustive()
    }
}

/// Takes the variable [`OWNER`] out of the environment that `command`
/// inherits, so that a child does not take its parent's owner for its own;
/// a command that sets the variable itself keeps it.
pub(crate) fn inherits_no_owner(command: &mut Command) {
    if !command.get_envs().any(|(name, _)| name == OWNER) {
        command.env_remove(OWNER);
    }
}

/// The owner and the folder that the variable [`OWNER`] names, where it
/// reads: `<pid>:<start>:<folder>`.
fn named(value: &OsStr) -> Option<(Owner, PathBuf)> {
    let mut parts = value.as_bytes().splitn(3, |byte| *byte == b':');
    let pid = std::str::from_utf8(parts.next()?).ok()?.parse().ok()?;
    let start = std::str::from_utf8(parts.next()?).ok()?.parse().ok()?;
    let folder = PathBuf::from(OsStr::from_bytes(parts.next()?));
    Some((Owner { pid, start }, folder))
}

impl Direct {
    /// The child call of this process, whose state folder is `state`. Its
    /// records name the owner that the variable [`OWNER`] names, in that
    /// owner's folder, else this process, in `state`'s `children/`, which
    /// it makes. The state folder, or the owner's, must already stand: it
    /// is never made, and where it is not there, the call fails. The
    /// variable stays in this process's environment, which no thread
    /// changes, and is taken out of each child's.
    pub fn new(state: &Path) -> io::Result<Direct> {
        let value = std::env::var_os(OWNER);
        let (owner, folder) = match value.as_deref().and_then(named) {
            Some(named) => named,
            None => (sweep::this(&Running)?, state.join(record::FOLDER)),
        };
        let open = open_folder(&folder)?;
        Ok(Direct {
            folder,
            open,
            owner,
        })
    }

    /// The owner that the records name.
    pub fn owner(&self) -> Owner {
        self.owner
    }

    /// The folder of the records.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The recorder of a child that the tool calls `what`.
    fn recorder(&self, what: &str) -> Recorder {
        Recorder::new(self.open.clone(), record::bytes(self.owner, what))
    }

    /// The words of a child that did not start.
    fn unstarted(&self, what: &str, error: io::Error) -> io::Error {
        unstarted(what, &self.folder, error)
    }

    /// Starts `call` as the leader of a new process group, with its input
    /// where it has one, killed whole where the child drops, with its
    /// record written before its exec.
    pub fn start(&self, call: Call) -> io::Result<DirectChild> {
        let Call {
            mut command,
            what,
            input,
            ..
        } = call;
        if let Some(input) = input {
            given(&mut command, &input).map_err(|error| self.unstarted(&what, error))?;
        }
        inherits_no_owner(&mut command);
        let mut wrapped = CommandWrap::from(command);
        wrapped
            .wrap(ProcessGroup::leader())
            .wrap(KillOnDrop)
            .wrap(self.recorder(&what));
        let child = wrapped
            .spawn()
            .map_err(|error| self.unstarted(&what, error))?;
        let pid = child.id();
        Ok(DirectChild {
            child: Some(child),
            pid,
            what,
            record: self.folder.join(pid.to_string()),
        })
    }

    /// Runs `call` through weir-bounded, as [`super::Children::output`]
    /// runs it: to its own limit where it has one, else to its end, with
    /// its own grace, its input, the part of its output it keeps and its
    /// record, and removes its record once its group has ended.
    pub fn output(&self, mut call: Call) -> io::Result<Ended> {
        if call.input.is_none() {
            call.command.stdin(Stdio::null());
        }
        inherits_no_owner(&mut call.command);
        record::hook(&mut call.command, self.recorder(&call.what));
        let (grace, kept) = (call.grace(), call.kept());
        let mut leader = None;
        let ended = output_given(
            &mut call.command,
            call.input.as_deref(),
            call.limit,
            grace,
            kept,
            &Halt::default(),
            |pid| leader = Some(pid),
        );
        if let Some(pid) = leader {
            let _ = std::fs::remove_file(self.folder.join(pid.to_string()));
        }
        ended.map_err(|error| match leader {
            Some(_) => error,
            None => self.unstarted(&call.what, error),
        })
    }
}

impl Run for Direct {
    fn output(&self, call: Call) -> io::Result<Ended> {
        Direct::output(self, call)
    }
}

/// A child of a process with no runtime: dropped, its whole group is
/// killed, and its record goes.
pub struct DirectChild {
    child: Option<Box<dyn ChildWrapper>>,
    pid: u32,
    what: String,
    record: PathBuf,
}

impl fmt::Debug for DirectChild {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DirectChild")
            .field("pid", &self.pid)
            .field("what", &self.what)
            .finish_non_exhaustive()
    }
}

impl DirectChild {
    /// The leader's pid, its group's id.
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// The word for what the child is.
    pub fn what(&self) -> &str {
        &self.what
    }

    /// The child's standard input, where it is piped and not yet taken.
    pub fn stdin(&mut self) -> Option<ChildStdin> {
        self.child.as_mut()?.stdin().take()
    }

    /// The child's standard output, where it is piped and not yet taken.
    pub fn stdout(&mut self) -> Option<ChildStdout> {
        self.child.as_mut()?.stdout().take()
    }

    /// The child's standard error, where it is piped and not yet taken.
    pub fn stderr(&mut self) -> Option<ChildStderr> {
        self.child.as_mut()?.stderr().take()
    }

    /// Waits for the leader's end, kills what is left of its group, and
    /// removes its record.
    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        let Some(mut child) = self.child.take() else {
            return Err(io::Error::other(format!(
                "the child `{}` was already waited on",
                self.what
            )));
        };
        let status = child.wait();
        drop(child.into_inner());
        end_group(self.pid as i32, Duration::ZERO, &mut || true);
        let _ = std::fs::remove_file(&self.record);
        status
    }
}

impl Drop for DirectChild {
    /// A child dropped before it is waited on: its whole group is killed,
    /// its leader reaped, what is left of the group waited for, then its
    /// record goes.
    fn drop(&mut self) {
        if let Some(child) = self.child.take() {
            drop(child);
            end_group(self.pid as i32, Duration::ZERO, &mut || true);
            let _ = std::fs::remove_file(&self.record);
        }
    }
}
