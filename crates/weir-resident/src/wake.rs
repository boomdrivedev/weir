//! The wake of a tool's resident: the one call by which a command starts
//! the resident that none answers for
//! (the-service-manager-starts-each-resident). The resident serves the
//! user's whole computer and every later command on it, so it belongs to
//! the computer, whoever woke it, and holds nothing of the one who did: it
//! starts in a session of its own, in the home folder, and its environment
//! is built up from none, of the few variables that any resident needs and
//! those that its tool names. So the mark, the token, the port or the key
//! of a check or of an agent never comes along, and the resident neither
//! ends with that run nor lives on with its keys.
//!
//! A resident that serves a run's own sealed home or scratch belongs to
//! that run, and its caller says so ([`Serves::Run`]): it keeps the run's
//! whole environment, session and files, so that whatever ends the run
//! ends the resident too.
//!
//! The resident is no child in the sense of [`crate::children`]: it is not
//! recorded, no sweep ends it, and it outlives its waker.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::RawFd;
use std::os::unix::fs::OpenOptionsExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};

/// The variables that any resident needs, each given where the waker has it:
/// the home, the user, the path, the language, the temporary folder and the
/// XDG folders.
const ANY: &[&str] = &[
    "HOME",
    "USER",
    "LOGNAME",
    "PATH",
    "LANG",
    "LANGUAGE",
    "LC_ALL",
    "LC_COLLATE",
    "LC_CTYPE",
    "LC_MESSAGES",
    "LC_MONETARY",
    "LC_NUMERIC",
    "LC_TIME",
    "TMPDIR",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_DIRS",
    "XDG_CONFIG_HOME",
    "XDG_DATA_DIRS",
    "XDG_DATA_HOME",
    "XDG_RUNTIME_DIR",
    "XDG_STATE_HOME",
];

/// What macOS itself gives each process of a user: the encoding of its text.
const MACOS: &str = "__CF_USER_TEXT_ENCODING";

/// What a resident serves, which says whose it is. The caller says it, and
/// weir guesses it from no path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Serves {
    /// The user's whole computer: the resident holds nothing of its waker,
    /// and outlives it.
    Computer,
    /// One run, as a test whose state folder lies in its own scratch: the
    /// resident keeps the run's whole environment, its session and the files
    /// that it holds open, and ends with it. It leads a group of its own.
    Run,
}

/// A resident to wake, as its tool gives it.
#[derive(Clone, Copy, Debug)]
pub struct Wake<'a> {
    /// The resident's program, by its whole path.
    pub program: &'a Path,
    /// The program's arguments.
    pub args: &'a [&'a OsStr],
    /// The tool's state folder, which stands: weir never makes it.
    pub state: &'a Path,
    /// The file of the resident's log, by its path in the state folder. It
    /// takes the resident's output and errors after what it holds.
    pub log: &'a Path,
    /// The names of the variables that this tool's resident needs beside
    /// those that any resident needs. One that the waker lacks is not given.
    /// A resident of a run is given every one that the run has.
    pub needs: &'a [&'a str],
    /// What the resident serves.
    pub serves: Serves,
}

/// A resident that was woken. It runs on where this drops.
#[derive(Debug)]
pub struct Woken {
    child: Child,
}

impl Woken {
    /// The resident's process id.
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// How the resident ended, where it has: none while it runs. A waker
    /// that waits for the resident's first answer looks here too, and a
    /// waker that runs on so reaps a resident that ended.
    pub fn ended(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }
}

/// Wakes the resident `wake` and returns once its program has started,
/// waiting for no answer of it. The resident starts in the home folder, or
/// in its state folder where there is no home folder.
///
/// Fails, naming the path, where the program is not a file by its whole path,
/// where the log does not open, or where the program does not start.
pub fn wake(wake: &Wake) -> io::Result<Woken> {
    if !wake.program.is_absolute() || !wake.program.is_file() {
        return Err(unwoken(
            wake.program,
            io::Error::new(io::ErrorKind::NotFound, "it is no file by its whole path"),
        ));
    }
    let given = match wake.serves {
        Serves::Computer => given(std::env::vars_os(), wake.needs),
        Serves::Run => std::env::vars_os().collect(),
    };
    let log = opened(&wake.state.join(wake.log))?;
    let mut command = Command::new(wake.program);
    command.args(wake.args);
    let child = started(command, wake, &given, &log)?;
    Ok(Woken { child })
}

/// Starts `command` as the resident `wake`, with the variables `given`
/// alone, its output and its errors to `log`.
fn started(
    mut command: Command,
    wake: &Wake,
    given: &BTreeMap<OsString, OsString>,
    log: &File,
) -> io::Result<Child> {
    let home = given.get(OsStr::new("HOME")).map(PathBuf::from);
    let folder = home.filter(|home| home.is_absolute() && home.is_dir());
    command
        .env_clear()
        .envs(given)
        .current_dir(folder.as_deref().unwrap_or(wake.state))
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log.try_clone()?);
    if wake.serves == Serves::Run {
        command.process_group(0);
        return spawned(command, wake);
    }
    let files = open_files();
    // SAFETY: the hook calls only setsid and fcntl, each safe between a
    // fork and an exec, and allocates nothing.
    unsafe {
        command.pre_exec(move || {
            nix::unistd::setsid()?;
            for file in &files {
                // One that has closed since is no fault.
                nix::libc::fcntl(*file, nix::libc::F_SETFD, nix::libc::FD_CLOEXEC);
            }
            Ok(())
        });
    }
    spawned(command, wake)
}

/// Spawns `command`, the resident `wake`.
fn spawned(mut command: Command, wake: &Wake) -> io::Result<Child> {
    command
        .spawn()
        .map_err(|error| unwoken(wake.program, error))
}

/// The environment of a resident of the computer, built up from none: of
/// `whole`, the waker's, the variables that any resident needs and those
/// that `needs` names, and the home folder of the user where `whole` names
/// none.
pub(crate) fn given(
    whole: impl IntoIterator<Item = (OsString, OsString)>,
    needs: &[&str],
) -> BTreeMap<OsString, OsString> {
    let mut given: BTreeMap<OsString, OsString> = whole
        .into_iter()
        .filter(|(name, _)| {
            ANY.iter().chain(needs).any(|named| name == named)
                || (cfg!(target_os = "macos") && name == MACOS)
        })
        .collect();
    if !given.contains_key(OsStr::new("HOME")) {
        if let Some(home) = std::env::home_dir() {
            given.insert("HOME".into(), home.into());
        }
    }
    given
}

/// The files that this process holds open past its standard three. One that
/// it inherited would pass on to the resident, and a pipe among them would
/// keep its reader waiting for the resident's end. None where the system does
/// not list them.
fn open_files() -> Vec<RawFd> {
    let Ok(listed) = std::fs::read_dir("/dev/fd") else {
        return Vec::new();
    };
    listed
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
        .filter(|file| *file > 2)
        .collect()
}

/// The log's file `file`, opened to write after what it holds, and made for
/// its user alone where it is not there.
fn opened(file: &Path) -> io::Result<File> {
    OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(file)
        .map_err(|error| {
            let words = format!("the resident's log {}: {error}", file.display());
            io::Error::new(error.kind(), words)
        })
}

/// The error of a resident whose program `program` did not start.
fn unwoken(program: &Path, error: io::Error) -> io::Error {
    let words = format!("the resident {} did not start: {error}", program.display());
    io::Error::new(error.kind(), words)
}
