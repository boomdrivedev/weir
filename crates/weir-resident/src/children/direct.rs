//! The child call of a process with no runtime, such as a client, a run's
//! supervisor or a hook: the same group, the same kill on drop and the same
//! record, under the owner that the process names; a look at a child with
//! no wait, which holds the child to its call's limit, a wait to that
//! limit or the caller's halt, and its end with the call's grace, as the
//! edge ends a child; and a call run to its end through weir-bounded, with
//! the call's own limit and grace
//! (a-try-waits-a-bounded-time-for-its-group-after-the-kill,
//! no-wait-on-another-tool-holds-a-resident-past-its-bounds).

use std::ffi::OsStr;
use std::fmt;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{ChildStderr, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;
use process_wrap::std::{ChildWrapper, CommandWrap, KillOnDrop, ProcessGroup};
use weir_bounded::{end_group, output_given, span, Count, Ended, Halt, Stopped, KILLED_FOR};

use super::owner::signal_group;
use super::record::{self, Owner, Recorder};
use super::sweep::{self, Running};
use super::{given, open_folder, unstarted, Call, Exit, Run, OWNER};

/// How often a wait looks at its child, as weir-bounded looks at a command.
const LOOK: Duration = Duration::from_millis(10);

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
    /// record written before its exec. The child keeps the call's limit,
    /// counted from here, and its grace.
    pub fn start(&self, call: Call) -> io::Result<DirectChild> {
        let until = Instant::now().checked_add(call.limit);
        let grace = call.grace();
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
            grace,
            until,
            asked: None,
            killed: None,
            record: self.folder.join(pid.to_string()),
            exit: None,
        })
    }

    /// Runs `call` through weir-bounded, as [`super::Children::output`]
    /// runs it: to its end, its limit or its caller's `halt`, with its own
    /// grace, its input, the part of its output it keeps and its
    /// record, and removes its record once its group has ended.
    pub fn output(&self, mut call: Call, halt: &Halt) -> io::Result<Ended> {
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
            Some(call.limit),
            grace,
            kept,
            halt,
            &Count::default(),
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
    fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
        Direct::output(self, call, halt)
    }
}

/// A child of a process with no runtime: its leader looked at with no
/// wait, waited on, or ended with its grace; dropped, its whole group is
/// killed, and its record goes. The process has no task that ends the child
/// at its call's limit, so each look, a wait's among them, does: past the
/// limit it asks the group to end, and past the grace after that it kills
/// it.
pub struct DirectChild {
    child: Option<Box<dyn ChildWrapper>>,
    pid: u32,
    what: String,
    grace: Duration,
    /// When the call's limit passes: none where it lies past the clock's
    /// end, and so never comes.
    until: Option<Instant>,
    /// When a look asked the group to end at the limit.
    asked: Option<Instant>,
    /// When a look killed the group after its grace.
    killed: Option<Instant>,
    record: PathBuf,
    exit: Option<Exit>,
}

impl fmt::Debug for DirectChild {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DirectChild")
            .field("pid", &self.pid)
            .field("what", &self.what)
            .field("grace", &self.grace)
            .field("exit", &self.exit)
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

    /// The child's grace between `SIGTERM` and `SIGKILL`: its call's own,
    /// else weir-bounded's `GRACE`.
    pub fn grace(&self) -> Duration {
        self.grace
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

    /// Looks, with no wait, whether the leader has ended. Once it has,
    /// kills what is left of its group at once and removes its record, as
    /// the edge's owner does, and gives its exit, as each later look,
    /// wait or end gives it again. Where the leader runs past the call's
    /// limit, the look sends `SIGTERM` to its group, and a look past the
    /// grace after that sends `SIGKILL`: the exit then says that the child
    /// was stopped at its limit.
    pub fn try_wait(&mut self) -> io::Result<Option<Exit>> {
        if let Some(exit) = self.exit {
            return Ok(Some(exit));
        }
        if let Some(status) = self.leader()?.try_wait()? {
            return Ok(Some(self.ended(status, self.at_limit())));
        }
        let now = Instant::now();
        match self.asked {
            None if passed(self.until, now) => {
                signal_group(self.pid, Signal::SIGTERM);
                self.asked = Some(now);
            }
            Some(asked) if self.killed.is_none() && passed(asked.checked_add(self.grace), now) => {
                signal_group(self.pid, Signal::SIGKILL);
                self.killed = Some(now);
            }
            _ => {}
        }
        Ok(None)
    }

    /// Waits for the leader's end, the call's limit or `halt`, whichever
    /// comes first, kills what is left of its group at once, removes its
    /// record, and gives its exit, as each later look, wait or end gives it
    /// again. At the limit the child ends as [`DirectChild::try_wait`]
    /// says, and at the halt as [`DirectChild::end`] ends it, and the exit
    /// says which. Where the leader is still there [`KILLED_FOR`] after a
    /// kill, the wait fails as the end does.
    pub fn wait(&mut self, halt: &Halt) -> io::Result<Exit> {
        loop {
            if let Some(exit) = self.try_wait()? {
                return Ok(exit);
            }
            let killed = self.killed.and_then(|at| at.checked_add(KILLED_FOR));
            if passed(killed, Instant::now()) {
                return Err(self.unreaped());
            }
            if self.asked.is_none() && halt.halted() {
                return self.end_as(Some(Stopped::Halted));
            }
            std::thread::sleep(LOOK);
        }
    }

    /// Ends the child as the edge ends one, through weir-bounded's end of
    /// a group: `SIGTERM` to its group, its grace for the leader, then
    /// `SIGKILL` and at most weir-bounded's [`KILLED_FOR`] more. Once the
    /// leader ends, what is left of its group is killed at once. Its
    /// record goes, and the call gives its exit, as each later look, wait
    /// or end gives it again. Where the leader is still there
    /// [`KILLED_FOR`] after the kill, it is left unreaped and the end
    /// fails, saying so.
    pub fn end(&mut self) -> io::Result<Exit> {
        self.end_as(self.at_limit())
    }

    /// Ends the child as [`DirectChild::end`] says, `stopped` by what its
    /// exit then names.
    fn end_as(&mut self, stopped: Option<Stopped>) -> io::Result<Exit> {
        if let Some(exit) = self.exit {
            return Ok(exit);
        }
        let (pid, grace) = (self.pid, self.grace);
        let leader = self.leader()?;
        let mut status = None;
        end_group(pid as i32, grace, &mut || {
            if status.is_none() {
                status = leader.try_wait().ok().flatten();
                if status.is_some() {
                    signal_group(pid, Signal::SIGKILL);
                }
            }
            status.is_some()
        });
        let status = match status {
            Some(status) => Some(status),
            None => leader.try_wait()?,
        };
        match status {
            Some(status) => Ok(self.ended(status, stopped)),
            None => Err(self.unreaped()),
        }
    }

    /// The call's limit, where a look asked the group to end at it.
    fn at_limit(&self) -> Option<Stopped> {
        self.asked.map(|_| Stopped::AtLimit)
    }

    /// Leaves unreaped a leader that was still there [`KILLED_FOR`] after
    /// its kill, removes its record, and gives the words that say so.
    fn unreaped(&mut self) -> io::Error {
        self.unheld();
        let _ = std::fs::remove_file(&self.record);
        io::Error::other(format!(
            "the leader of the child `{}` was still there {} after it was killed, and is left unreaped",
            self.what,
            span(KILLED_FOR)
        ))
    }

    /// The leader, while the child holds it.
    fn leader(&mut self) -> io::Result<&mut Box<dyn ChildWrapper>> {
        let what = &self.what;
        self.child
            .as_mut()
            .ok_or_else(|| io::Error::other(format!("the child `{what}` was already waited on")))
    }

    /// Lets the leader go, taken out of process-wrap's kill on drop, so
    /// that no drop signals its group's number or waits on it again.
    fn unheld(&mut self) {
        if let Some(child) = self.child.take() {
            drop(child.into_inner());
        }
    }

    /// The leader ended with `status`, where `stopped` ended it: what is
    /// left of its group is killed at once, with no wait, as the edge's
    /// owner kills it, its record goes, and its exit is kept.
    fn ended(&mut self, status: ExitStatus, stopped: Option<Stopped>) -> Exit {
        self.unheld();
        signal_group(self.pid, Signal::SIGKILL);
        let _ = std::fs::remove_file(&self.record);
        let exit = Exit { status, stopped };
        self.exit = Some(exit);
        exit
    }
}

/// Whether `at` has come by `now`: a time past the clock's end never does.
fn passed(at: Option<Instant>, now: Instant) -> bool {
    at.is_some_and(|at| now >= at)
}

impl Drop for DirectChild {
    /// A child dropped before its leader is waited on: its whole group is
    /// killed, its leader reaped, what is left of the group waited for,
    /// then its record goes.
    fn drop(&mut self) {
        if let Some(child) = self.child.take() {
            drop(child);
            end_group(self.pid as i32, Duration::ZERO, &mut || true);
            let _ = std::fs::remove_file(&self.record);
        }
    }
}
