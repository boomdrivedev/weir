//! The sweep of a resident's start: the end it gives each record that it
//! finds in `children/`, from the facts of each process, which it reads
//! through a seam over sysinfo
//! (a-resident-ends-its-leftover-worker-groups-when-it-starts).

use std::io;
use std::time::{Duration, UNIX_EPOCH};

use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System};

use super::record::{Owner, Record};

/// How far a leftover leader's start may lie from its record's write for
/// the sweep to take it for the process that wrote the record.
pub const WRITTEN_WITHIN: Duration = Duration::from_secs(2);

/// The facts of the system's processes that the sweep reads.
pub trait Processes {
    /// The start time of the process `pid`, in seconds since the epoch,
    /// where it runs; none where no process has the pid or it has ended
    /// and waits to be reaped.
    fn started(&self, pid: u32) -> Option<u64>;
}

/// The system's processes, read through sysinfo.
#[derive(Debug, Default)]
pub struct Running;

impl Processes for Running {
    fn started(&self, pid: u32) -> Option<u64> {
        let pid = Pid::from_u32(pid);
        let mut system = System::new();
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing(),
        );
        let process = system.process(pid)?;
        (process.status() != ProcessStatus::Zombie).then(|| process.start_time())
    }
}

/// The process that runs this code, as its children's records name it,
/// or why its start time does not read.
pub fn this(processes: &dyn Processes) -> io::Result<Owner> {
    let pid = std::process::id();
    let start = processes.started(pid).ok_or_else(|| {
        io::Error::other(format!(
            "the start time of this process, {pid}, does not read"
        ))
    })?;
    Ok(Owner { pid, start })
}

/// The end that the sweep gives one record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Its owner ended and its leader runs, started as the record was
    /// written: kill its group and remove the record.
    Kill,
    /// Its owner is this process, as before an image's replacement: wait on
    /// it again.
    Wait,
    /// Its owner runs, and is another process: leave it.
    Leave,
    /// Its owner ended, and its pid names no process or another one: remove
    /// the record and send no signal.
    Remove,
}

/// The end of the record of the child `pid`, for the owner `me`, from the
/// facts of `processes`.
pub fn fate(pid: u32, record: &Record, me: Owner, processes: &dyn Processes) -> Fate {
    if record.owner == me {
        return Fate::Wait;
    }
    if processes.started(record.owner.pid) == Some(record.owner.start) {
        return Fate::Leave;
    }
    if runs_as_recorded(pid, record, processes) {
        Fate::Kill
    } else {
        Fate::Remove
    }
}

/// The end of the record of the child `pid` that names this owner but is
/// no child of this process, as a child that a process with no runtime
/// started on the owner's behalf: where its leader runs as recorded, that
/// process owns it, and the sweep leaves it; else the sweep removes the
/// record and sends no signal.
pub fn of_another_parent(pid: u32, record: &Record, processes: &dyn Processes) -> Fate {
    if runs_as_recorded(pid, record, processes) {
        Fate::Leave
    } else {
        Fate::Remove
    }
}

/// Whether the process `pid` runs and started within [`WRITTEN_WITHIN`] of
/// its record's write, so that it is the process that wrote the record.
fn runs_as_recorded(pid: u32, record: &Record, processes: &dyn Processes) -> bool {
    let written = record
        .written
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    processes
        .started(pid)
        .is_some_and(|start| start.abs_diff(written) <= WRITTEN_WITHIN.as_secs())
}
