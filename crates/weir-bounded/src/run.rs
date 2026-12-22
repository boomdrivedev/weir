//! A command run to its limit or its caller's halt, whichever comes first,
//! in a process group of its own, its output written to unnamed temporary
//! files and read once it has ended, with no thread
//! (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
//! no-crate-keeps-state-or-outlives-its-call,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).

use std::fs::File;
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::count::Count;
use crate::group::{end_group, is_there, KILLED_FOR};
use crate::halt::Halt;
use crate::{span, GRACE};

/// How often a running command is looked at.
const LOOK: Duration = Duration::from_millis(10);

/// What came first and ended a command's group: its limit or its caller's
/// halt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    /// Its limit came first.
    AtLimit,
    /// Its caller's halt came first.
    Halted,
}

/// How a command ended, and what it printed until then.
#[derive(Debug)]
pub struct Ended {
    /// Its leader's exit: by itself, or by the signal that ended its group;
    /// none only where no process ran.
    pub status: Option<ExitStatus>,
    /// What came first and ended its group, its limit or its caller's halt;
    /// none where it ended by itself.
    pub stopped: Option<Stopped>,
    /// What it printed on standard output, its first `kept` bytes.
    pub stdout: Vec<u8>,
    /// What it printed on standard error, its first `kept` bytes.
    pub stderr: Vec<u8>,
    /// Whether what was kept of its standard output is less than all it
    /// printed there.
    pub stdout_cut: bool,
    /// Whether what was kept of its standard error is less than all it
    /// printed there.
    pub stderr_cut: bool,
}

/// `command` run in a process group of its own to `limit` or `halt`,
/// whichever comes first, everything it printed kept, as [`output_kept`].
/// Its standard input is the caller's to set. `Err` is the command failing
/// to start, or a temporary file not made or read.
pub fn output(command: &mut Command, limit: Duration, halt: &Halt) -> io::Result<Ended> {
    output_kept(command, limit, u64::MAX, halt)
}

/// `command` run in a process group of its own to `limit` or `halt`,
/// whichever comes first, the first `kept` bytes of each of its standard
/// output and error kept. The command has ended once its leader has exited
/// and no process of its group is left. At the first of the limit and the
/// halt its group is asked to end, given [`GRACE`], then killed, and the
/// command is said stopped by that one; a halt set while the group is
/// being ended changes nothing. A command begun with its halt set runs no
/// process, and is said halted with no exit and nothing printed. Its
/// standard input is the caller's to set.
pub fn output_kept(
    command: &mut Command,
    limit: Duration,
    kept: u64,
    halt: &Halt,
) -> io::Result<Ended> {
    output_given(
        command,
        None,
        Some(limit),
        GRACE,
        kept,
        halt,
        &Count::default(),
        |_| {},
    )
}

/// `command` run as [`output_kept`] runs it, with what its caller gives:
/// `input`, where given, on its standard input from an unnamed temporary
/// file, so that no thread writes it; its `limit`, where it has one, else
/// none but `halt`, counted as `count` says, from the try's start unless a
/// test holds it; and its own `grace` between the ask and the kill. Its
/// leader's pid is given to `started` once it has started, so that its
/// caller can name the process it started. Where `input` is none, its
/// standard input is the caller's to set.
#[allow(clippy::too_many_arguments)]
pub fn output_given(
    command: &mut Command,
    input: Option<&[u8]>,
    limit: Option<Duration>,
    grace: Duration,
    kept: u64,
    halt: &Halt,
    count: &Count,
    started: impl FnOnce(u32),
) -> io::Result<Ended> {
    if halt.halted() {
        return Ok(Ended {
            status: None,
            stopped: Some(Stopped::Halted),
            stdout: Vec::new(),
            stderr: Vec::new(),
            stdout_cut: false,
            stderr_cut: false,
        });
    }
    if let Some(input) = input {
        let mut given = tempfile::tempfile()?;
        io::Write::write_all(&mut given, input)?;
        given.seek(SeekFrom::Start(0))?;
        command.stdin(Stdio::from(given));
    }
    let mut out = tempfile::tempfile()?;
    let mut err = tempfile::tempfile()?;
    let mut child = command
        .stdout(Stdio::from(out.try_clone()?))
        .stderr(Stdio::from(err.try_clone()?))
        .process_group(0)
        .spawn()?;
    started(child.id());
    let group = child.id() as libc::pid_t;
    let (status, stopped) = wait(&mut child, group, limit, grace, halt, count)?;
    let (stdout, stdout_cut) = taken(&mut out, kept)?;
    let (stderr, stderr_cut) = taken(&mut err, kept)?;
    Ok(Ended {
        status: Some(status),
        stopped,
        stdout,
        stderr,
        stdout_cut,
        stderr_cut,
    })
}

/// Waits for `child`, the leader of `group`, until it is reaped and its
/// group is gone, or to `limit`, where there is one, counted as `count`
/// says, or `halt`, whichever comes first, when the group is ended with
/// `grace`. Gives the leader's exit and what stopped the command,
/// if anything did. The wait is the caller's thread
/// (no-crate-keeps-state-or-outlives-its-call). No wait of
/// it runs with no limit: once the group is killed, the leader is waited
/// for no longer than [`KILLED_FOR`].
fn wait(
    child: &mut Child,
    group: libc::pid_t,
    limit: Option<Duration>,
    grace: Duration,
    halt: &Halt,
    count: &Count,
) -> io::Result<(ExitStatus, Option<Stopped>)> {
    let start = Instant::now();
    let at_limit = |now: Instant| {
        limit.is_some_and(|limit| {
            count
                .from(start, now)
                .and_then(|from| from.checked_add(limit))
                .is_some_and(|until| now >= until)
        })
    };
    let mut status = None;
    let stopped = loop {
        if status.is_none() {
            status = match child.try_wait() {
                Ok(status) => status,
                Err(error) => {
                    end(child, group, grace, &mut status);
                    return Err(error);
                }
            };
        }
        if let Some(status) = status {
            if !is_there(group) {
                return Ok((status, None));
            }
        }
        if at_limit(Instant::now()) {
            break Stopped::AtLimit;
        }
        if halt.halted() {
            break Stopped::Halted;
        }
        std::thread::sleep(LOOK);
    };
    end(child, group, grace, &mut status);
    let status = reaped(status, || child.try_wait())?;
    Ok((status, Some(stopped)))
}

/// The leader's exit once its group is ended: `status` where the end
/// reaped it, or else one last look by `reap`, with no wait. The end has
/// already waited [`KILLED_FOR`] for the leader after the kill, so a
/// leader still not reaped, such as one held in a kernel wait, outlived
/// that wait: it is left unreaped, and the command fails with words that
/// say so.
pub(crate) fn reaped(
    status: Option<ExitStatus>,
    reap: impl FnOnce() -> io::Result<Option<ExitStatus>>,
) -> io::Result<ExitStatus> {
    match status {
        Some(status) => Ok(status),
        None => reap()?.ok_or_else(|| {
            io::Error::other(format!(
                "its leader was still there {} after it was killed, and is left unreaped",
                span(KILLED_FOR)
            ))
        }),
    }
}

/// Ends `group` with `grace`, reaping its leader `child` into `status` as
/// it goes.
fn end(child: &mut Child, group: libc::pid_t, grace: Duration, status: &mut Option<ExitStatus>) {
    end_group(group, grace, &mut || {
        if status.is_none() {
            *status = child.try_wait().ok().flatten();
        }
        status.is_some()
    });
}

/// The first `kept` bytes of `file` from its start, and whether it holds
/// more: what a command printed in an unnamed temporary file, read once
/// the command has ended.
pub fn taken(file: &mut File, kept: u64) -> io::Result<(Vec<u8>, bool)> {
    file.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    file.by_ref().take(kept).read_to_end(&mut bytes)?;
    let cut = file.metadata()?.len() > bytes.len() as u64;
    Ok((bytes, cut))
}
