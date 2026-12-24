//! The sweep of a resident's start: the end it gives each record that it
//! finds in `children/`, from the facts of each process, which it reads
//! through a seam over the system
//! (a-resident-ends-its-leftover-worker-groups-when-it-starts).

use std::io;
use std::time::{Duration, UNIX_EPOCH};

use super::record::{Owner, Record};

/// How far a leftover leader's start may lie from its record's write for
/// the sweep to take it for the process that wrote the record.
pub const WRITTEN_WITHIN: Duration = Duration::from_secs(2);

/// What a read of one process answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Started {
    /// The process runs, and started at this time, in seconds since the
    /// epoch.
    At(u64),
    /// No process has the pid, or it has ended and waits to be reaped.
    Gone,
    /// The system did not answer for the process, which may run.
    Unread,
}

/// The facts of the system's processes that the sweep reads.
pub trait Processes {
    /// Whether the process `pid` runs, and since when.
    fn started(&self, pid: u32) -> Started;
}

/// The system's processes, each read by its pid alone: no read lists the
/// others, so none depends on how many start meanwhile.
#[derive(Debug, Default)]
pub struct Running;

impl Processes for Running {
    fn started(&self, pid: u32) -> Started {
        // No process that a record could name has the pid 0, and none has
        // a pid that the system's own type does not hold.
        match i32::try_from(pid) {
            Ok(pid) if pid > 0 => read(pid),
            _ => Started::Gone,
        }
    }
}

/// The read of the process `pid` through `sysctl`, which gives a process
/// of any user, where `proc_pidinfo` refuses another user's.
#[cfg(target_os = "macos")]
fn read(pid: i32) -> Started {
    /// The system's `struct kinfo_proc`, of which libc has no form: the
    /// fields read here, at their offsets, in its whole size.
    #[repr(C)]
    struct Kinfo {
        start: libc::timeval,
        _to_status: [u8; 20],
        status: libc::c_char,
        _to_pid: [u8; 3],
        pid: libc::pid_t,
        _rest: [u8; 604],
    }
    const _: () = assert!(
        size_of::<Kinfo>() == 648
            && std::mem::offset_of!(Kinfo, status) == 36
            && std::mem::offset_of!(Kinfo, pid) == 40
    );

    let mut name = [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_PID, pid];
    let mut size = size_of::<Kinfo>();
    // SAFETY: each field of `Kinfo` is an integer, for which zeros are a
    // value.
    let mut info: Kinfo = unsafe { std::mem::zeroed() };
    // SAFETY: the call reads the four words of `name`, and writes at most
    // `size` bytes to `info`, which holds that many.
    let answer = unsafe {
        libc::sysctl(
            name.as_mut_ptr(),
            name.len() as libc::c_uint,
            (&raw mut info).cast(),
            &raw mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if answer != 0 {
        return Started::Unread;
    }
    // The system answers for a pid that no process has with no bytes.
    if size == 0 {
        return Started::Gone;
    }
    if size != size_of::<Kinfo>() || info.pid != pid {
        return Started::Unread;
    }
    if info.status as u32 == libc::SZOMB {
        return Started::Gone;
    }
    u64::try_from(info.start.tv_sec).map_or(Started::Unread, Started::At)
}

/// The read of the process `pid` through sysinfo, which reads its folder in
/// `/proc` alone. Where sysinfo gives nothing, the system says whether a
/// process has the pid.
#[cfg(not(target_os = "macos"))]
fn read(pid: i32) -> Started {
    use nix::errno::Errno;
    use nix::sys::signal::kill;
    use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System};

    let listed = Pid::from_u32(pid.unsigned_abs());
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[listed]),
        true,
        ProcessRefreshKind::nothing(),
    );
    match system.process(listed) {
        Some(process) if process.status() == ProcessStatus::Zombie => Started::Gone,
        Some(process) => Started::At(process.start_time()),
        None if kill(nix::unistd::Pid::from_raw(pid), None) == Err(Errno::ESRCH) => Started::Gone,
        None => Started::Unread,
    }
}

/// The process that runs this code, as its children's records name it,
/// or why its start time does not read.
pub fn this(processes: &dyn Processes) -> io::Result<Owner> {
    let pid = std::process::id();
    match processes.started(pid) {
        Started::At(start) => Ok(Owner { pid, start }),
        Started::Gone | Started::Unread => Err(io::Error::other(format!(
            "the start time of this process, {pid}, does not read"
        ))),
    }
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
    /// Its owner runs, and is another process, or its owner or its leader
    /// does not read: leave it, for the next sweep to read again.
    Leave,
    /// Its owner ended, and its pid names no process or another one: remove
    /// the record and send no signal.
    Remove,
}

/// The end of the record of the child `pid`, for the owner `me`, from the
/// facts of `processes`. An owner ended only where it is gone or its pid
/// has another start.
pub fn fate(pid: u32, record: &Record, me: Owner, processes: &dyn Processes) -> Fate {
    if record.owner == me {
        return Fate::Wait;
    }
    match processes.started(record.owner.pid) {
        Started::Unread => return Fate::Leave,
        Started::At(start) if start == record.owner.start => return Fate::Leave,
        Started::At(_) | Started::Gone => {}
    }
    match leader(pid, record, processes) {
        Leader::Runs => Fate::Kill,
        Leader::Ended => Fate::Remove,
        Leader::Unread => Fate::Leave,
    }
}

/// The end of the record of the child `pid` that names this owner but is
/// no child of this process, as a child that a process with no runtime
/// started on the owner's behalf: where its leader runs as recorded, that
/// process owns it, and the sweep leaves it, as it does where the leader
/// does not read; else the sweep removes the record and sends no signal.
pub fn of_another_parent(pid: u32, record: &Record, processes: &dyn Processes) -> Fate {
    match leader(pid, record, processes) {
        Leader::Runs | Leader::Unread => Fate::Leave,
        Leader::Ended => Fate::Remove,
    }
}

/// What a read of a record's leader says of the process that wrote it.
enum Leader {
    /// It runs.
    Runs,
    /// It ended: its pid names no process, or one that started at another
    /// time.
    Ended,
    /// It does not read.
    Unread,
}

/// Whether the process that wrote `record` still runs as `pid`: whether
/// `pid` started within [`WRITTEN_WITHIN`] of the record's write.
fn leader(pid: u32, record: &Record, processes: &dyn Processes) -> Leader {
    let written = record
        .written
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    match processes.started(pid) {
        Started::At(start) if start.abs_diff(written) <= WRITTEN_WITHIN.as_secs() => Leader::Runs,
        Started::At(_) | Started::Gone => Leader::Ended,
        Started::Unread => Leader::Unread,
    }
}
