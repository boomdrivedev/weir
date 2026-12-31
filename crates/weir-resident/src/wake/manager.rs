//! The start of a resident by the user's service manager, launchd on a Mac
//! and the user's systemd on Linux. A merge queue writes down each process
//! that descends from a run's command while the command runs, and ends those
//! at the run's release, so a resident that descends from the command that
//! wakes it, even for a moment, ends with it. The manager starts the resident
//! as a process of its own, which descends from no command.
//!
//! The job is loaded for this one start: it stands in no folder that the
//! manager reads at a sign-in, nothing starts it a second time, and the
//! manager drops it as the resident ends. One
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

use super::{Children, PATH, RUNTIME};
use crate::children::sweep::{Processes as _, Running, Started};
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

/// The file in [`version::FOLDER`] of a job for launchd, which only the wake
/// that holds [`TURNS`] writes, and which goes with that wake.
const JOB: &str = "wake.plist";

/// The program that a process of launchd's runs until it runs its job's.
const LAUNCHES: &str = "/usr/libexec/xpcproxy";

/// What launchctl says where launchd takes a job away and is not done yet.
const GOES: &str = "Operation now in progress";

/// The programs that ask a service manager, and how long they may take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Programs {
    /// launchd's, on a Mac.
    pub launchctl: &'static str,
    /// systemd's that starts a unit, on Linux.
    pub systemd_run: &'static str,
    /// systemd's that reads a unit, on Linux.
    pub systemctl: &'static str,
    /// How long each ask may run.
    pub ask: Duration,
    /// How long the asks of one wake may take together.
    pub wake: Duration,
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

/// The failure of a resident that is gone right after its start.
fn ended_at_once() -> Unstarted {
    failed("the resident ended as it started, or its program could not be run")
}

/// The system's own programs, to the bounds of a wake.
pub(crate) const SYSTEM: Programs = Programs {
    launchctl: "/bin/launchctl",
    systemd_run: "systemd-run",
    systemctl: "systemctl",
    ask: ASK,
    wake: WAKE,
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

/// A resident that runs as the service manager's.
#[derive(Debug)]
pub(crate) struct Service {
    pub pid: u32,
    /// Its job: on a Mac the label after the domain that holds it, and on
    /// Linux the label.
    pub name: String,
}

/// Where the service manager starts a resident.
pub(crate) struct Place {
    /// launchd's domain, and empty on Linux.
    domain: String,
    /// The names of the variables that the service manager's own session
    /// holds, which it gives to each of its services beside a job's.
    pub adds: Vec<String>,
    /// The `PATH` of the user's session.
    path: SessionPath,
}

/// The `PATH` of the user's session, as its service manager says it.
#[derive(Debug, PartialEq, Eq)]
enum SessionPath {
    /// This one, which the job names.
    Is(String),
    /// The one that the service manager gives each service whose job names
    /// none.
    Managers,
    /// It says none.
    Unsaid,
}

impl Place {
    /// The variables of a job here, for a resident to be given `given`: with
    /// the `PATH` of the user's session where that says one. On Linux the
    /// service manager gives its own folder too.
    pub(crate) fn gives(
        &self,
        given: &BTreeMap<OsString, OsString>,
    ) -> BTreeMap<OsString, OsString> {
        let mut given = given.clone();
        match &self.path {
            SessionPath::Is(path) => {
                given.insert(PATH.into(), path.into());
            }
            SessionPath::Managers => {
                given.remove(OsStr::new(PATH));
            }
            SessionPath::Unsaid => {}
        }
        if cfg!(target_os = "linux") {
            given.remove(OsStr::new(RUNTIME));
        }
        given
    }
}

/// The service manager's hold of one resident, for one wake at a time.
pub(crate) struct Manager<'a> {
    programs: Programs,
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
        programs: Programs,
        name: &str,
        state: &Path,
        given: &'a BTreeMap<OsString, OsString>,
    ) -> Result<Manager<'a>, Unstarted> {
        if cfg!(target_os = "linux") {
            listens(given.get(OsStr::new(RUNTIME)).map(Path::new))?;
        }
        let state = state.canonicalize()?;
        let turn = turn(&state)?;
        // One that a killed wake left.
        drop(Written(state.join(version::FOLDER).join(JOB)));
        Ok(Manager {
            programs,
            given,
            label: label(name, &state),
            state,
            until: Instant::now() + programs.wake,
            _turn: turn,
        })
    }

    /// The resident where its job runs, and none where launchd ends it.
    pub(crate) fn running(&self) -> Result<Option<Service>, Unstarted> {
        if cfg!(target_os = "macos") {
            for domain in domains() {
                if let Some(Stands::Runs(pid)) = self.stands(&domain)? {
                    let name = format!("{domain}/{}", self.label);
                    return Ok(Some(Service { pid, name }));
                }
            }
            return Ok(None);
        }
        let pid = looked(|| main_pid(self.programs, self.given, &self.label, self.left()?))?;
        Ok(pid.map(|pid| Service {
            pid,
            name: self.label.clone(),
        }))
    }

    /// Where the service manager starts a resident now. On a Mac that is the
    /// session of the user's own screen, where the user's keychain opens as
    /// for them, and the user's own domain only where they have no such
    /// session, as over SSH.
    pub(crate) fn place(&self) -> Result<Place, Unstarted> {
        if cfg!(target_os = "macos") {
            let [screen, user] = domains();
            let (domain, printed) = match self.printed(&screen)? {
                Ok(printed) => (screen, printed),
                Err(_) => {
                    let printed = self.printed(&user)?;
                    // One that does not say refuses the job too.
                    (user, printed.unwrap_or_default())
                }
            };
            return Ok(Place {
                domain,
                adds: set_in_launchd(&printed),
                path: path_in_launchd(&printed).map_or(SessionPath::Unsaid, SessionPath::Is),
            });
        }
        let mut command = Command::new(self.programs.systemctl);
        command.args(["--user", "show-environment"]);
        let printed = looked(|| self.ask(&mut command))?.map_err(Unstarted::Refused)?;
        Ok(Place {
            domain: String::new(),
            adds: set_in_systemd(&printed),
            path: if says_path_in_systemd(&printed) {
                SessionPath::Managers
            } else {
                SessionPath::Unsaid
            },
        })
    }

    /// Has the service manager start `job` at `place`.
    pub(crate) fn start(&self, job: &Job, place: &Place) -> Result<Service, Unstarted> {
        if cfg!(target_os = "macos") {
            self.launchd(job, &place.domain)
        } else {
            self.systemd(job)
        }
    }

    /// How the job stands in `domain`, and none where launchd shows none there.
    fn stands(&self, domain: &str) -> Result<Option<Stands>, Unstarted> {
        let printed = self.printed(&format!("{domain}/{}", self.label))?;
        Ok(printed.ok().map(|printed| standing(&printed)))
    }

    /// What launchd shows of `target`, or its words where it shows none.
    fn printed(&self, target: &str) -> Result<Result<String, String>, Unstarted> {
        looked(|| self.launchctl(&["print", target]))
    }

    /// Runs `launchctl` with `args`: what it printed, or its words where it
    /// refused.
    fn launchctl(&self, args: &[&str]) -> Result<Result<String, String>, Unstarted> {
        self.ask(Command::new(self.programs.launchctl).args(args))
    }

    /// [`Manager::start`] through launchd, in `domain`. launchd refuses to load
    /// a job for any process in a sandbox, whatever else that sandbox allows.
    /// No job is left where this fails.
    fn launchd(&self, job: &Job, domain: &str) -> Result<Service, Unstarted> {
        // The file is this user's alone, and goes as soon as launchd has read
        // it.
        let file = Written::of(&self.state, &plist(&self.label, job).map_err(failed)?)?;
        let path = file.0.to_str();
        let path = path.ok_or_else(|| failed("the state folder is no text"))?;
        let target = format!("{domain}/{}", self.label);
        self.cleared()?;
        match self.launchctl(&["bootstrap", domain, path]) {
            Ok(Ok(_)) => {}
            Ok(Err(why)) => return Err(Unstarted::Refused(format!("{domain}: {why}"))),
            Err(why) => {
                let _ = self.remove(domain);
                return Err(why);
            }
        }
        // The job runs only by this ask, which gives the number of the
        // process that it started.
        let started = self
            .launchctl(&["kickstart", "-p", &target])
            .and_then(|ended| ended.map_err(failed))
            .and_then(|printed| {
                let words = || format!("launchd gave no process id: {}", one_line(printed.trim()));
                number(&printed).ok_or_else(|| failed(words()))
            })
            .and_then(|pid| self.launched(pid).map(|()| pid));
        if started.is_err() {
            let _ = self.remove(domain);
        }
        let name = target;
        started.map(|pid| Service { pid, name })
    }

    /// Returns once the process `pid`, which launchd has just started, runs
    /// its own program. Until then it runs launchd's, which ends where the
    /// program cannot be run.
    fn launched(&self, pid: u32) -> Result<(), Unstarted> {
        loop {
            match program_of(pid) {
                Some(program) if program != LAUNCHES => return Ok(()),
                None if matches!(Running.started(pid), Started::Gone) => {
                    return Err(ended_at_once())
                }
                _ if Instant::now() >= self.until => {
                    let words = "launchd did not come to run the resident's program";
                    return Err(io::Error::new(io::ErrorKind::TimedOut, words).into());
                }
                _ => std::thread::sleep(LOOK),
            }
        }
    }

    /// Returns once launchd holds no job of the resident's, or one that it does
    /// not let this process take away. launchd refuses a job while it still
    /// clears the last one of its label, in the words with which it refuses a
    /// process in a sandbox, so only a look tells the two apart: a load after
    /// this that is refused is refused for good. The bound of the wake ends
    /// this.
    fn cleared(&self) -> Result<(), Unstarted> {
        loop {
            let mut clears = false;
            for domain in domains() {
                clears |= match self.stands(&domain)? {
                    None => false,
                    Some(Stands::Ends) => true,
                    // A resident of an earlier wake that has ended: its job may
                    // name another version's program.
                    Some(Stands::Runs(_) | Stands::Idle) => goes(&self.remove(&domain)),
                };
            }
            if !clears {
                return Ok(());
            }
            std::thread::sleep(super::LOOK);
        }
    }

    /// Asks launchd to take the resident's job away from `domain`, by its own
    /// label, which can go on past this. It runs past the wake's bound too, so
    /// that a wake that fails leaves no job.
    fn remove(&self, domain: &str) -> Result<Result<String, String>, Unstarted> {
        let mut command = Command::new(self.programs.launchctl);
        command.args(["bootout", &format!("{domain}/{}", self.label)]);
        asked(&mut command, self.given, self.programs.ask)
    }

    /// [`Manager::start`] through the user's systemd, in a service of its
    /// own, which goes once the resident has ended. Each variable goes by
    /// its name, so that no argument holds a value. No service is left where
    /// this fails.
    fn systemd(&self, job: &Job) -> Result<Service, Unstarted> {
        let mut command = Command::new(self.programs.systemd_run);
        command.args(unit(&self.label, job));
        // The manager answered this process a moment ago, so it refuses none
        // here: the resident did not start.
        let started = self
            .ask(&mut command)
            .and_then(|ended| ended.map_err(failed))
            .and_then(|_| self.running())
            .and_then(|service| service.ok_or_else(ended_at_once));
        if started.is_err() {
            // One whose ask was cut short can start its service still.
            let mut command = Command::new(self.programs.systemctl);
            command
                .args(["--user", "--no-block", "stop"])
                .arg(format!("{}.service", self.label));
            let _ = asked(&mut command, self.given, self.programs.ask);
        }
        started
    }

    /// [`asked`], within the bounds of one ask and of this wake.
    fn ask(&self, command: &mut Command) -> Result<Result<String, String>, Unstarted> {
        asked(command, self.given, self.left()?)
    }

    /// How long the next ask may run.
    fn left(&self) -> Result<Duration, Unstarted> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            let bound = self.programs.wake.as_secs();
            let words = format!("the wake did not end within {bound}s");
            return Err(io::Error::new(io::ErrorKind::TimedOut, words).into());
        }
        Ok(self.programs.ask.min(left))
    }
}

/// The process id of the service `label` of the user's systemd where it runs,
/// asked with the variables `given`, for at most `limit`.
fn main_pid(
    programs: Programs,
    given: &BTreeMap<OsString, OsString>,
    label: &str,
    limit: Duration,
) -> Result<Option<u32>, Unstarted> {
    let mut command = Command::new(programs.systemctl);
    command
        .args(["--user", "show", "--property=MainPID", "--value"])
        .arg(format!("{label}.service"));
    let shown = asked(&mut command, given, limit)?.map_err(Unstarted::Refused)?;
    Ok(number(&shown).filter(|pid| *pid != 0))
}

/// Whether the resident `service` still runs. On Linux the service manager says
/// it, asked by `programs` with the variables `given`: a command in a sandbox
/// can have process ids of its own, under which the resident's is nobody's or
/// another process's.
pub(crate) fn runs(
    service: &Service,
    programs: Programs,
    given: &BTreeMap<OsString, OsString>,
) -> io::Result<bool> {
    if cfg!(target_os = "macos") {
        return Ok(!matches!(Running.started(service.pid), Started::Gone));
    }
    match main_pid(programs, given, &service.name, programs.ask) {
        Ok(pid) => Ok(pid == Some(service.pid)),
        Err(Unstarted::Failed(error)) => Err(error),
        Err(Unstarted::Absent(why) | Unstarted::Refused(why)) => Err(io::Error::other(why)),
    }
}

/// What `look` gives, an ask that changes nothing, asked once more where it did
/// not end in time: on a busy computer one answer can be slow and the next one
/// not, and a wake fails for want of either.
pub(crate) fn looked<T>(mut look: impl FnMut() -> Result<T, Unstarted>) -> Result<T, Unstarted> {
    match look() {
        Err(Unstarted::Failed(error)) if error.kind() == io::ErrorKind::TimedOut => look(),
        answer => answer,
    }
}

/// Whether launchd may still take a job away, by its answer `removed` to the
/// ask to do so. An ask that did not end in time says nothing against it, and
/// launchd refuses a load until the job is gone. Any other refusal says that
/// the job stays.
pub(crate) fn goes(removed: &Result<Result<String, String>, Unstarted>) -> bool {
    match removed {
        Ok(Ok(_)) | Err(_) => true,
        Ok(Err(why)) => why.contains(GOES),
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

/// A file that goes as this drops.
struct Written(PathBuf);

impl Written {
    /// The file [`JOB`] of the state folder `state`, this user's alone, that
    /// holds `text`.
    fn of(state: &Path, text: &str) -> io::Result<Written> {
        let written = Written(state.join(version::FOLDER).join(JOB));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&written.0)?;
        file.write_all(text.as_bytes())?;
        Ok(written)
    }
}

impl Drop for Written {
    fn drop(&mut self) {
        // Where it stays, the next wake removes it.
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The program that the process `pid` runs, by its path: none where the system
/// does not say it.
#[cfg(target_os = "macos")]
fn program_of(pid: u32) -> Option<String> {
    let mut path = vec![0_u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let size = u32::try_from(path.len()).ok()?;
    // SAFETY: the call writes at most `size` bytes to `path`.
    let length =
        unsafe { libc::proc_pidpath(i32::try_from(pid).ok()?, path.as_mut_ptr().cast(), size) };
    path.truncate(usize::try_from(length).ok().filter(|length| *length > 0)?);
    Some(String::from_utf8_lossy(&path).into_owned())
}

/// None: launchd starts nothing here.
#[cfg(not(target_os = "macos"))]
fn program_of(_pid: u32) -> Option<String> {
    None
}

/// Whether the user's systemd listens in the user's folder `runtime`. The user
/// has none only where its socket's path is missing. A sandbox can lay
/// `/dev/null` over the socket, which refuses each connection as an ended
/// manager's socket does, so whatever lies there and takes none refuses this
/// process.
pub(crate) fn listens(runtime: Option<&Path>) -> Result<(), Unstarted> {
    let socket = runtime.ok_or_else(absent)?.join("systemd/private");
    let refused = |error: io::Error| Unstarted::Refused(format!("{}: {error}", socket.display()));
    match UnixStream::connect(&socket) {
        Ok(_) => Ok(()),
        Err(error) => Err(match error.kind() {
            io::ErrorKind::NotFound => absent(),
            io::ErrorKind::ConnectionRefused | io::ErrorKind::PermissionDenied => refused(error),
            // macOS says so of a file that is no socket.
            _ if error.raw_os_error() == Some(nix::libc::ENOTSOCK) => refused(error),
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

/// The variables of a domain that `launchctl print` gives, each with its value.
fn held_in_launchd(printed: &str) -> impl Iterator<Item = (&str, &str)> {
    // The domain's own parts stand one tab in, and what each holds two.
    let lines = printed
        .lines()
        .skip_while(|line| *line != "\tenvironment = {");
    let held = lines.skip(1).take_while(|line| *line != "\t}");
    held.filter_map(|line| line.strip_prefix("\t\t")?.split_once(" => "))
}

/// The names of the variables of a domain that `launchctl print` gives.
pub(crate) fn set_in_launchd(printed: &str) -> Vec<String> {
    let names = held_in_launchd(printed);
    names.filter_map(|(name, _)| variable(name)).collect()
}

/// The `PATH` of a domain that `launchctl print` gives, where it holds one.
pub(crate) fn path_in_launchd(printed: &str) -> Option<String> {
    let mut held = held_in_launchd(printed);
    let (_, path) = held.find(|(name, _)| *name == PATH)?;
    (!path.is_empty()).then(|| path.to_string())
}

/// Whether `systemctl show-environment` gives a `PATH`. Its value stays
/// unread, since systemctl quotes some, and systemd gives it whole.
pub(crate) fn says_path_in_systemd(printed: &str) -> bool {
    let said = |line: &str| {
        line.split_once('=')
            .is_some_and(|(name, path)| name == PATH && !path.is_empty())
    };
    printed.lines().any(said)
}

/// The names of the variables that `systemctl show-environment` gives.
pub(crate) fn set_in_systemd(printed: &str) -> Vec<String> {
    let names = printed.lines().filter_map(|line| line.split_once('='));
    names.filter_map(|(name, _)| variable(name)).collect()
}

/// `name` where it is a variable's, so that no part of a value passes for one.
fn variable(name: &str) -> Option<String> {
    let whole = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    whole.then(|| name.to_string())
}

/// How a job stands in launchd.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    /// It runs, as this process.
    Runs(u32),
    /// launchd has told its process to end, and waits for that.
    Ends,
    /// It has no process.
    Idle,
}

/// How the job stands of which `launchctl print` gives `printed`.
pub(crate) fn standing(printed: &str) -> Stands {
    // A job's own lines stand one tab in, and those of its parts deeper.
    let own = |name: &str| printed.lines().find_map(|line| line.strip_prefix(name));
    // Such a state is named for the signal that launchd sent, as `SIGTERMed`,
    // and the process still has its number.
    if own("\tstate = ").is_some_and(|state| state.starts_with("SIG")) {
        return Stands::Ends;
    }
    let pid = own("\tpid = ").and_then(number);
    pid.map_or(Stands::Idle, Stands::Runs)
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
/// launchd starts it only as it is asked, once, and drops it as it ends.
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
<key>LaunchOnlyOnce</key><true/>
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
