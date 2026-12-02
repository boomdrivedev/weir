//! A child's record, `children/<pid>` in its owner's folder: written by
//! the child between its fork and its exec, from bytes its owner built
//! before the fork, and read back by the sweep with its time of change
//! (every-record-names-its-format-and-major).

use std::ffi::CStr;
use std::fmt;
use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use nix::fcntl::{openat, OFlag};
use nix::sys::stat::Mode;
use nix::unistd::{getpid, write};

/// The format and major of a child's record.
pub const FORMAT: &str = "weir-child/1";

/// The folder of a tool's state that holds its children's records.
pub const FOLDER: &str = "children";

/// The process that owns a child: its pid and its start time, in seconds
/// since the epoch, which tell it from a later process given its pid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    /// The owner's pid.
    pub pid: u32,
    /// The owner's start time, in seconds since the epoch.
    pub start: u64,
}

/// A child's record, as the sweep reads it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// The process that owns the child.
    pub owner: Owner,
    /// The word that the tool gave for what the child is.
    pub what: String,
    /// When the child wrote it: the file's time of change.
    pub written: SystemTime,
}

/// Why a record did not read: the file and what is wrong with it.
#[derive(Debug)]
pub struct Unread {
    /// The record's file.
    pub file: std::path::PathBuf,
    /// What is wrong with it.
    pub why: String,
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the record {} does not read: {}",
            self.file.display(),
            self.why
        )
    }
}

impl std::error::Error for Unread {}

/// The record's bytes for a child of `owner` that the tool calls `what`,
/// built before the fork: recutils, its format first. A line break in the
/// word is written as a space, so the word stays one field.
pub fn bytes(owner: Owner, what: &str) -> Vec<u8> {
    let what: String = what
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();
    format!(
        "format: {FORMAT}\nowner: {}\nowner-start: {}\nwhat: {what}\n",
        owner.pid, owner.start
    )
    .into_bytes()
}

/// The record in `file`, with its time of change.
pub fn read(file: &Path) -> Result<Record, Unread> {
    let unread = |why: String| Unread {
        file: file.to_path_buf(),
        why,
    };
    let text = std::fs::read_to_string(file).map_err(|error| unread(error.to_string()))?;
    let written = std::fs::metadata(file)
        .and_then(|metadata| metadata.modified())
        .map_err(|error| unread(error.to_string()))?;
    let mut fields = text.lines().filter_map(|line| line.split_once(": "));
    match fields.next() {
        Some(("format", format)) if format == FORMAT => {}
        Some(("format", format)) => {
            return Err(unread(format!("its format is `{format}`, not `{FORMAT}`")))
        }
        _ => return Err(unread("its first field is not its format".to_string())),
    }
    let (mut pid, mut start, mut what) = (None, None, None);
    for (name, value) in fields {
        match name {
            "owner" => pid = value.parse::<u32>().ok(),
            "owner-start" => start = value.parse::<u64>().ok(),
            "what" => what = Some(value.to_string()),
            _ => {}
        }
    }
    match (pid, start, what) {
        (Some(pid), Some(start), Some(what)) => Ok(Record {
            owner: Owner { pid, start },
            what,
            written,
        }),
        _ => Err(unread(
            "it does not name its owner, its owner's start and its word".to_string(),
        )),
    }
}

/// What writes a child's record between its fork and its exec: the
/// owner's folder, open, and the record's bytes.
#[derive(Clone, Debug)]
pub struct Recorder {
    folder: Arc<OwnedFd>,
    bytes: Arc<[u8]>,
}

impl Recorder {
    /// The recorder of `bytes` in the open folder `folder`.
    pub fn new(folder: Arc<OwnedFd>, bytes: Vec<u8>) -> Recorder {
        Recorder {
            folder,
            bytes: bytes.into(),
        }
    }

    /// Writes the record `<pid>` in the folder, with nix's calls alone:
    /// `getpid`, `openat`, `write` and `close`. It runs in the child
    /// between its fork and its exec, so it allocates nothing.
    fn write(&self) -> io::Result<()> {
        let mut name = [0u8; 24];
        let name = pid_name(getpid().as_raw(), &mut name);
        let file = openat(
            self.folder.as_fd(),
            name,
            OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_TRUNC | OFlag::O_CLOEXEC,
            Mode::from_bits_truncate(0o644),
        )?;
        let mut left: &[u8] = &self.bytes;
        while !left.is_empty() {
            let written = write(&file, left)?;
            left = &left[written..];
        }
        drop(file);
        Ok(())
    }
}

/// `pid` in decimal, ended with a nul, in `name`, with no allocation.
fn pid_name(pid: i32, name: &mut [u8; 24]) -> &CStr {
    let mut digits = [0u8; 20];
    let mut count = 0;
    let mut left = pid.unsigned_abs();
    loop {
        digits[count] = b'0' + (left % 10) as u8;
        count += 1;
        left /= 10;
        if left == 0 {
            break;
        }
    }
    for (at, digit) in digits[..count].iter().rev().enumerate() {
        name[at] = *digit;
    }
    name[count] = 0;
    CStr::from_bytes_until_nul(&name[..=count]).expect("a name ended with a nul")
}

impl process_wrap::tokio::CommandWrapper for Recorder {
    fn pre_spawn(
        &mut self,
        command: &mut tokio::process::Command,
        _core: &process_wrap::tokio::CommandWrap,
    ) -> io::Result<()> {
        let recorder = self.clone();
        // SAFETY: the hook calls only getpid, openat, write and close, each
        // safe between a fork and an exec, and allocates nothing.
        unsafe {
            command.pre_exec(move || recorder.write());
        }
        Ok(())
    }
}

impl process_wrap::std::CommandWrapper for Recorder {
    fn pre_spawn(
        &mut self,
        command: &mut std::process::Command,
        _core: &process_wrap::std::CommandWrap,
    ) -> io::Result<()> {
        use std::os::unix::process::CommandExt;
        let recorder = self.clone();
        // SAFETY: as the tokio form's hook.
        unsafe {
            command.pre_exec(move || recorder.write());
        }
        Ok(())
    }
}

/// Adds the recorder's hook to a std command, for a call that runs through
/// weir-bounded.
pub fn hook(command: &mut std::process::Command, recorder: Recorder) {
    use std::os::unix::process::CommandExt;
    // SAFETY: as the tokio form's hook.
    unsafe {
        command.pre_exec(move || recorder.write());
    }
}
