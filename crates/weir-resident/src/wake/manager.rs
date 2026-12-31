//! The start of a resident by the user's service manager, launchd on a Mac
//! and the user's systemd on Linux. A merge queue writes down each process
//! that descends from a run's command while the command runs, and ends those
//! at the run's release, so a resident that descends from the command that
//! wakes it, even for a moment, ends with it. The manager starts the resident
//! as a process of its own, which descends from no command.
//!
//! The job is loaded for this one start: it stands in no folder that the
//! manager reads at a sign-in, and nothing starts it a second time. One
//! label for each tool and state folder makes two wakes at once one resident.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Write as _};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use weir_bounded::Halt;

use super::{Children, RUNTIME};
use crate::version::{self, one_line};

/// How long each ask of the service manager may run.
const ASK: Duration = Duration::from_secs(5);

/// How long the asks of one wake may take together.
pub(super) const WAKE: Duration = Duration::from_secs(30);

/// How long a wake waits for another wake of the same resident: longer than
/// that one can take, with what it cleans up past [`WAKE`].
const TURN: Duration = Duration::from_secs(60);

/// The pause between two looks at whether the other wake is done.
const LOOK: Duration = Duration::from_millis(10);

/// The most that is kept of what an ask prints.
const KEPT: u64 = 1 << 20;

/// The file in [`version::FOLDER`] that a wake holds locked, so that two
/// wakes at once take turns. It holds nothing.
const TURNS: &str = "wake.lock";

/// The programs that ask a service manager.
#[derive(Clone, Copy)]
pub(crate) struct Programs<'a> {
    /// launchd's, on a Mac.
    pub launchctl: &'a str,
    /// systemd's that starts a unit, on Linux.
    pub systemd_run: &'a str,
    /// systemd's that reads a unit, on Linux.
    pub systemctl: &'a str,
}

/// Why the service manager started no resident.
#[derive(Debug)]
pub(crate) enum Unstarted {
    /// The user has none, as in a container.
    Absent(String),
    /// It is there and refuses this process, as it refuses each one in a
    /// sandbox.
    Refused(String),
    /// A step failed, or did not end in time.
    Failed(io::Error),
}

impl From<io::Error> for Unstarted {
    fn from(error: io::Error) -> Unstarted {
        Unstarted::Failed(error)
    }
}

/// The user has no service manager.
pub(crate) fn absent() -> Unstarted {
    Unstarted::Absent("no service manager of the user runs".to_string())
}

/// A failed step, in these words.
fn failed(words: impl Into<String>) -> Unstarted {
    Unstarted::Failed(io::Error::other(words.into()))
}

/// The system's own programs.
pub(crate) const SYSTEM: Programs = Programs {
    launchctl: "/bin/launchctl",
    systemd_run: "systemd-run",
    systemctl: "systemctl",
};

/// What a job starts, each path whole.
pub(crate) struct Job<'a> {
    pub program: &'a Path,
    pub args: &'a [&'a OsStr],
    pub given: &'a BTreeMap<OsString, OsString>,
    pub folder: &'a Path,
    pub log: &'a Path,
    pub children: Children,
}

/// The service manager's hold of one resident, for one wake at a time.
pub(crate) struct Manager<'a> {
    programs: Programs<'a>,
    given: &'a BTreeMap<OsString, OsString>,
    state: PathBuf,
    /// The label of the resident's job.
    pub label: String,
    /// When the asks of this wake end.
    pub until: Instant,
    _turn: File,
}

impl<'a> Manager<'a> {
    /// The hold of the resident that its tool names `name`, whose state
    /// folder is `state`, once no other wake holds it. `given` is the
    /// environment of each ask.
    pub(crate) fn of(
        programs: Programs<'a>,
        name: &str,
        state: &Path,
        given: &'a BTreeMap<OsString, OsString>,
    ) -> Result<Manager<'a>, Unstarted> {
        if cfg!(target_os = "linux") {
            listens(given.get(OsStr::new(RUNTIME)).map(Path::new))?;
        }
        let state = state.canonicalize()?;
        let turn = turn(&state)?;
        Ok(Manager {
            programs,
            given,
            label: label(name, &state),
            state,
            until: Instant::now() + WAKE,
            _turn: turn,
        })
    }

    /// The process id of the resident where its job runs.
    pub(crate) fn running(&self) -> Result<Option<u32>, Unstarted> {
        if cfg!(target_os = "macos") {
            for domain in domains() {
                if let Some(Some(pid)) = self.stands(&domain)? {
                    return Ok(Some(pid));
                }
            }
            return Ok(None);
        }
        let shown = self
            .ask(
                Command::new(self.programs.systemctl)
                    .args(["--user", "show", "--property=MainPID", "--value"])
                    .arg(format!("{}.service", self.label)),
            )?
            .map_err(Unstarted::Refused)?;
        Ok(number(&shown).filter(|pid| *pid != 0))
    }

    /// Has the service manager start `job`, and gives the resident's process
    /// id.
    pub(crate) fn start(&self, job: &Job) -> Result<u32, Unstarted> {
        if cfg!(target_os = "macos") {
            self.launchd(job)
        } else {
            self.systemd(job)
        }
    }

    /// Whether the job stands in `domain`, with its process id where it
    /// runs.
    fn stands(&self, domain: &str) -> Result<Option<Option<u32>>, Unstarted> {
        let printed = self.launchctl(&["print", &format!("{domain}/{}", self.label)])?;
        Ok(printed.ok().map(|printed| pid_of(&printed)))
    }

    /// Runs `launchctl` with `args`: what it printed, or its words where it
    /// refused.
    fn launchctl(&self, args: &[&str]) -> Result<Result<String, String>, Unstarted> {
        self.ask(Command::new(self.programs.launchctl).args(args))
    }

    /// [`Manager::start`] through launchd: in the session of the user's own
    /// screen, where the user's keychain opens as for them, else in the
    /// user's, as over SSH. launchd refuses to load a job for any process in
    /// a sandbox, whatever else that sandbox allows. No job is left where
    /// this fails.
    fn launchd(&self, job: &Job) -> Result<u32, Unstarted> {
        for domain in domains() {
            // A resident of an earlier wake that has ended: its job may name
            // another version's program.
            if self.stands(&domain)?.is_some() {
                self.remove(&domain);
            }
        }
        // The file is this user's alone, and goes as soon as launchd has read
        // it.
        let mut file = tempfile::Builder::new()
            .prefix(".weir-")
            .suffix(".plist")
            .tempfile_in(&self.state)?;
        file.write_all(plist(&self.label, job).map_err(failed)?.as_bytes())?;
        let path = file.path().to_str();
        let path = path.ok_or_else(|| failed("the state folder is no text"))?;
        let mut refused = Vec::new();
        for domain in domains() {
            match self.launchctl(&["bootstrap", &domain, path]) {
                Ok(Ok(_)) => {}
                Ok(Err(why)) => {
                    refused.push(format!("{domain}: {why}"));
                    continue;
                }
                Err(why) => {
                    self.remove(&domain);
                    return Err(why);
                }
            }
            // The job runs only by this ask, which gives the number of the
            // process that it started.
            let target = format!("{domain}/{}", self.label);
            let started = self.launchctl(&["kickstart", "-p", &target]);
            return match started {
                Ok(Ok(printed)) => number(&printed).ok_or_else(|| {
                    self.remove(&domain);
                    let printed = one_line(printed.trim());
                    failed(format!("launchd gave no process id: {printed}"))
                }),
                Ok(Err(why)) => {
                    self.remove(&domain);
                    Err(failed(why))
                }
                Err(why) => {
                    self.remove(&domain);
                    Err(why)
                }
            };
        }
        Err(Unstarted::Refused(refused.join("; ")))
    }

    /// Removes the resident's job from `domain`, by its own label.
    fn remove(&self, domain: &str) {
        // Where it stays, the next bootstrap is refused and says so.
        let mut command = Command::new(self.programs.launchctl);
        command.args(["bootout", &format!("{domain}/{}", self.label)]);
        let _ = asked(&mut command, self.given, ASK);
    }

    /// [`Manager::start`] through the user's systemd, in a service of its
    /// own, which goes once the resident has ended. Each variable goes by
    /// its name, so that no argument holds a value. No service is left where
    /// this fails.
    fn systemd(&self, job: &Job) -> Result<u32, Unstarted> {
        let mut command = Command::new(self.programs.systemd_run);
        command.args(unit(&self.label, job));
        // The manager answered this process a moment ago, so it refuses none
        // here: the resident did not start.
        let started = self
            .ask(&mut command)
            .and_then(|ended| ended.map_err(failed))
            .and_then(|_| self.running())
            .and_then(|pid| pid.ok_or_else(|| failed("the resident ended as it started")));
        if started.is_err() {
            // One whose ask was cut short can start its service still.
            let mut command = Command::new(self.programs.systemctl);
            command
                .args(["--user", "--no-block", "stop"])
                .arg(format!("{}.service", self.label));
            let _ = asked(&mut command, self.given, ASK);
        }
        started
    }

    /// [`asked`], at most [`ASK`] and within this wake's [`WAKE`].
    fn ask(&self, command: &mut Command) -> Result<Result<String, String>, Unstarted> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            let words = format!("the wake did not end within {}s", WAKE.as_secs());
            return Err(io::Error::new(io::ErrorKind::TimedOut, words).into());
        }
        asked(command, self.given, ASK.min(left))
    }
}

/// Runs `command` with the variables `given` to its end, at most `limit`: what
/// it printed, or its words where it refused. Fails where the command did not
/// start or was still running.
fn asked(
    command: &mut Command,
    given: &BTreeMap<OsString, OsString>,
    limit: Duration,
) -> Result<Result<String, String>, Unstarted> {
    let program = command.get_program().to_string_lossy().into_owned();
    command.env_clear().envs(given).stdin(Stdio::null());
    let ended =
        weir_bounded::output_kept(command, limit, KEPT, &Halt::default()).map_err(|error| {
            io::Error::new(error.kind(), format!("{program} did not start: {error}"))
        })?;
    let Some(status) = ended.status.filter(|_| ended.stopped.is_none()) else {
        let words = format!(
            "{program} did not end within {}s",
            limit.as_secs_f32().ceil()
        );
        return Err(io::Error::new(io::ErrorKind::TimedOut, words).into());
    };
    if status.success() {
        return Ok(Ok(String::from_utf8_lossy(&ended.stdout).into_owned()));
    }
    let words = String::from_utf8_lossy(&ended.stderr);
    let words = one_line(words.trim());
    Ok(Err(format!("{program} ended with {status}: {words}")))
}

/// Whether the user's systemd listens in the user's folder `runtime`. One
/// that this process may not reach is there and refuses it.
fn listens(runtime: Option<&Path>) -> Result<(), Unstarted> {
    let socket = runtime.ok_or_else(absent)?.join("systemd/private");
    match UnixStream::connect(&socket) {
        Ok(_) => Ok(()),
        Err(error) => Err(match error.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => absent(),
            io::ErrorKind::PermissionDenied => {
                Unstarted::Refused(format!("{}: {error}", socket.display()))
            }
            _ => Unstarted::Failed(error),
        }),
    }
}

/// launchd's domains of the user: that of the user's own screen, then the
/// user's.
fn domains() -> [String; 2] {
    let user = nix::unistd::getuid();
    [format!("gui/{user}"), format!("user/{user}")]
}

/// The lock of the state folder `state`, held until it drops, once no other
/// wake holds it.
fn turn(state: &Path) -> Result<File, Unstarted> {
    let folder = version::folder(state).map_err(|(path, error)| {
        io::Error::new(error.kind(), format!("{}: {error}", path.display()))
    })?;
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(folder.join(TURNS))?;
    let until = Instant::now() + TURN;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) if Instant::now() < until => std::thread::sleep(LOOK),
            Err(TryLockError::WouldBlock) => {
                let words = "another wake of the resident still runs";
                return Err(io::Error::new(io::ErrorKind::TimedOut, words).into());
            }
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
    }
}

/// The label of the resident that its tool names `name`, whose state folder
/// is `state` by its whole path: the same for each version of the tool.
pub(crate) fn label(name: &str, state: &Path) -> String {
    let name: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    // FNV-1a of 64 bits: it only tells one user's folders apart, and gives
    // the same number in each build, as std's hasher does not promise.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in state.as_os_str().as_bytes() {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    }
    format!("weir-resident.{name}.{hash:016x}")
}

/// The process id that `launchctl print` gives of a job that runs.
pub(crate) fn pid_of(printed: &str) -> Option<u32> {
    // A job's own lines stand one tab in, and those of its parts deeper.
    let pid = printed
        .lines()
        .find_map(|line| line.strip_prefix("\tpid = "));
    pid.and_then(number)
}

/// The number that `printed` is.
fn number(printed: &str) -> Option<u32> {
    printed.trim().parse().ok()
}

/// The arguments with which `systemd-run` starts `job` as the service `label`.
pub(crate) fn unit(label: &str, job: &Job) -> Vec<OsString> {
    let mut args = ["--user", "--quiet", "--collect", "--service-type=exec"]
        .map(OsString::from)
        .to_vec();
    args.push(format!("--unit={label}").into());
    args.push(joined("--working-directory=", job.folder));
    args.push(joined("--property=StandardOutput=append:", job.log));
    args.push(joined("--property=StandardError=append:", job.log));
    args.push(match job.children {
        // systemd's own default, said, so that no default of the user's
        // changes it.
        Children::EndWithIt => "--property=KillMode=control-group".into(),
        Children::OutliveIt => "--property=KillMode=process".into(),
    });
    args.extend(job.given.keys().map(|name| joined("--setenv=", name)));
    args.push("--".into());
    args.push(job.program.into());
    args.extend(job.args.iter().map(|arg| literal(arg)));
    args
}

/// The file of `job` for launchd, under the label `label`, or the words of
/// what it cannot hold. It says nothing of when launchd starts the job, so
/// launchd starts it only as it is asked.
pub(crate) fn plist(label: &str, job: &Job) -> Result<String, String> {
    let mut args = text(job.program.as_os_str())?;
    for arg in job.args {
        args.push_str(&text(arg)?);
    }
    let mut given = String::new();
    for (name, value) in job.given {
        let value = text(value)
            .map_err(|_| format!("the variable {} is no plain text", name.to_string_lossy()))?;
        let name = text(name)?.replace("string>", "key>");
        given.push_str(&format!("{name}{value}"));
    }
    let label = text(OsStr::new(label))?;
    let folder = text(job.folder.as_os_str())?;
    let log = text(job.log.as_os_str())?;
    let outlive = job.children == Children::OutliveIt;
    // Interactive: launchd slows the processor and the disk of a job of any
    // other type, and each command waits on the resident.
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>Label</key>{label}
<key>ProgramArguments</key><array>{args}</array>
<key>EnvironmentVariables</key><dict>{given}</dict>
<key>WorkingDirectory</key>{folder}
<key>StandardOutPath</key>{log}
<key>StandardErrorPath</key>{log}
<key>AbandonProcessGroup</key><{outlive}/>
<key>ProcessType</key><string>Interactive</string>
<key>LimitLoadToSessionType</key><array><string>Aqua</string><string>Background</string></array>
</dict>
</plist>
"#
    ))
}

/// `value` as a text of launchd's file, or that it cannot be one.
fn text(value: &OsStr) -> Result<String, String> {
    let value = value
        .to_str()
        .filter(|value| {
            !value
                .chars()
                .any(|c| c.is_control() && c != '\n' && c != '\t')
        })
        .ok_or_else(|| format!("{} is no plain text", value.to_string_lossy()))?;
    let value = value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    Ok(format!("<string>{value}</string>"))
}

/// `opening` with `rest` after it.
fn joined(opening: &str, rest: impl AsRef<OsStr>) -> OsString {
    let mut joined = OsString::from(opening);
    joined.push(rest);
    joined
}

/// `arg` as systemd reads it back whole: it takes `$$` for a `$`, and any
/// other `$` for the name of a variable.
pub(crate) fn literal(arg: &OsStr) -> OsString {
    use std::os::unix::ffi::OsStringExt as _;
    let mut literal = Vec::with_capacity(arg.len());
    for byte in arg.as_bytes() {
        literal.push(*byte);
        if *byte == b'$' {
            literal.push(b'$');
        }
    }
    OsString::from_vec(literal)
}
