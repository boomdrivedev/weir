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
//! On Linux a cgroup holds a process whatever its session and environment,
//! so there the resident starts in a scope of its own of the user's service
//! manager. Where none runs, or it gives no scope, the resident starts
//! without, and the answer says so ([`Held`]).
//!
//! A resident that serves a run's own sealed home or scratch belongs to
//! that run, and its caller says so ([`Serves::Run`]): it keeps the run's
//! whole environment, session and files, so that whatever ends the run
//! ends the resident too.
//!
//! The resident's log says before the resident's first word which program
//! woke it and which variables it was given, by their names and never their
//! values (no-record-of-weirs-holds-a-secret).
//!
//! The resident is no child in the sense of [`crate::children`]: it is not
//! recorded, no sweep ends it, and it outlives its waker.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::RawFd;
use std::os::unix::fs::OpenOptionsExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::run::{program, write_line};
use crate::tasks::Clock;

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

/// The variable of the folder where the user's service manager answers.
const RUNTIME: &str = "XDG_RUNTIME_DIR";

/// How long a wake waits for the service manager to take the resident into
/// its scope.
const SCOPE: Duration = Duration::from_secs(5);

/// The pause between two looks at whether it has.
const LOOK: Duration = Duration::from_millis(10);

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
    /// The resident's name, as its run gives it to
    /// [`Run::start`](crate::run::Run::start), for the line in its log.
    pub name: &'a str,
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
    held: Held,
}

/// What a woken resident runs in, apart from its waker or with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held {
    /// The run that woke it, whose resident it is.
    Run,
    /// A session of its own, on a system with no cgroups.
    Session,
    /// A session of its own in the scope of this name, on Linux.
    Scope(String),
    /// A session of its own on Linux, in the cgroup of its waker, for the
    /// reason given: what ends that cgroup ends the resident.
    NoScope(String),
}

impl fmt::Display for Held {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Held::Run => f.write_str("in the run that woke it"),
            Held::Session => f.write_str("in a session of its own"),
            Held::Scope(unit) => write!(f, "in the scope {unit}"),
            Held::NoScope(why) => {
                write!(
                    f,
                    "in a session of its own, with no scope of its own: {why}"
                )
            }
        }
    }
}

impl Woken {
    /// The resident's process id.
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// What the resident runs in. A tool tells its user of a
    /// [`Held::NoScope`].
    pub fn held(&self) -> &Held {
        &self.held
    }

    /// How the resident ended, where it has: none while it runs. A waker
    /// that waits for the resident's first answer looks here too, and a
    /// waker that runs on so reaps a resident that ended.
    pub fn ended(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }
}

/// Wakes the resident `wake` and returns once its program has started,
/// waiting for no answer of it, and on Linux at most 5 seconds for its scope. The resident starts in the home folder, or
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
    let file = wake.state.join(wake.log);
    let mut log = opened(&file).map_err(|error| unlogged(&file, error))?;
    let by = program().unwrap_or_else(|| "a program with no name".to_string());
    write_line(&mut log, Clock::system(), wake.name, &words(&by, &given))
        .map_err(|error| unlogged(&file, error))?;
    let held = match wake.serves {
        Serves::Run => Held::Run,
        Serves::Computer if cfg!(target_os = "linux") => match scoped(wake, &given, &log) {
            Ok((child, unit)) => {
                let held = Held::Scope(unit);
                return Ok(Woken { child, held });
            }
            Err(why) => Held::NoScope(why),
        },
        Serves::Computer => Held::Session,
    };
    let mut command = Command::new(wake.program);
    command.args(wake.args);
    let child =
        started(command, wake, &given, &log).map_err(|error| unwoken(wake.program, error))?;
    Ok(Woken { child, held })
}

/// Starts the resident `wake` in a new scope of the user's service manager,
/// and gives it with the scope's name once it is in the scope, or the words
/// of why it is in none, with nothing left running. `systemd-run` has the
/// manager put its own process in the scope and then becomes the resident's
/// program, so the resident has the number of the process started here.
fn scoped(
    wake: &Wake,
    given: &BTreeMap<OsString, OsString>,
    log: &File,
) -> Result<(Child, String), String> {
    let runtime = given.get(OsStr::new(RUNTIME)).map(Path::new);
    if !runtime.is_some_and(|runtime| runtime.join("systemd/private").exists()) {
        return Err("no service manager of the user runs".to_string());
    }
    let mut random = [0; 8];
    getrandom::fill(&mut random).map_err(|error| error.to_string())?;
    let unit = format!("weir-resident-{:016x}.scope", u64::from_ne_bytes(random));
    let mut command = Command::new("systemd-run");
    command
        .args(["--user", "--scope", "--quiet", "--collect", "--unit", &unit])
        .arg("--")
        .arg(wake.program)
        .args(wake.args);
    let mut child = started(command, wake, given, log)
        .map_err(|error| format!("systemd-run did not start: {error}"))?;
    let cgroup = format!("/proc/{}/cgroup", child.id());
    let until = Instant::now() + SCOPE;
    loop {
        if std::fs::read_to_string(&cgroup).is_ok_and(|cgroup| in_scope(&cgroup, &unit)) {
            return Ok((child, unit));
        }
        match child.try_wait() {
            Ok(None) if Instant::now() < until => std::thread::sleep(LOOK),
            Ok(Some(status)) => {
                return Err(format!(
                    "systemd-run ended with no scope, {status}, and the log holds its words"
                ))
            }
            Ok(None) | Err(_) => {
                // The process is this one's own child, not yet waited on, so
                // its number is still its own.
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "the service manager gave no scope within {}s",
                    SCOPE.as_secs()
                ));
            }
        }
    }
}

/// Whether `cgroup`, a process's file of that name in `/proc`, says that the
/// process is in the scope `unit` itself.
pub(crate) fn in_scope(cgroup: &str, unit: &str) -> bool {
    cgroup
        .lines()
        .any(|line| line.rsplit_once('/').is_some_and(|(_, last)| last == unit))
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
        return command.spawn();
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
    command.spawn()
}

/// The environment of a resident of the computer, built up from none: of
/// `whole`, the waker's, the variables that any resident needs and those
/// that `needs` names. Where `whole` names no home folder, and on Linux no
/// folder of the user's service manager, it holds the system's own.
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
    if cfg!(target_os = "linux") && !given.contains_key(OsStr::new(RUNTIME)) {
        let runtime = PathBuf::from(format!("/run/user/{}", nix::unistd::getuid()));
        if runtime.is_dir() {
            given.insert(RUNTIME.into(), runtime.into());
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
}

/// The error of a resident's log `file` that does not open or takes no line.
fn unlogged(file: &Path, error: io::Error) -> io::Error {
    let words = format!("the resident's log {}: {error}", file.display());
    io::Error::new(error.kind(), words)
}

/// The words of the log for a resident that the program `by` wakes with the
/// variables `given`: their names alone.
pub(crate) fn words(by: &str, given: &BTreeMap<OsString, OsString>) -> String {
    let names: Vec<_> = given.keys().map(|name| name.to_string_lossy()).collect();
    format!("woken by {by}, given {}", names.join(", "))
}

/// The error of a resident whose program `program` did not start.
fn unwoken(program: &Path, error: io::Error) -> io::Error {
    let words = format!("the resident {} did not start: {error}", program.display());
    io::Error::new(error.kind(), words)
}
