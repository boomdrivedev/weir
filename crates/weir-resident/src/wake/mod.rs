//! The wake of a tool's resident: the one call by which a command starts
//! the resident that none answers for
//! (the-service-manager-starts-each-resident). The resident serves the
//! user's whole computer and every later command on it, so it belongs to
//! the computer, whoever woke it, and holds nothing of the one who did. The
//! user's service manager starts it, so that it descends from
//! no command, in the home folder, with an environment built up of the few
//! variables that any resident needs and those that its tool names. So the
//! mark, the token, the port or the key of a check or of an agent never comes
//! along, and the resident neither ends with that run nor lives on with its
//! keys. Its `PATH` is that of the user's own session, and never the waker's,
//! so it runs the computer's programs, whoever woke it ([`session`]).
//!
//! Where the user has no service manager, as in a container, the resident
//! starts as a child of the command, in a session of its own, and the answer
//! says so ([`Held::NoManager`]): there what ends all that a run started can
//! end the resident, and the next command wakes it again.
//!
//! Where the service manager is there and refuses, as it refuses each command
//! in a sandbox, no resident starts ([`Unwoken::Refused`]): one born there
//! would hold the sandbox for good, and serve every other command on the
//! computer with that sandbox's rights. The tool then does what it does where
//! no resident answers.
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
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use weir_words::SecretForm;

use crate::children::sweep::{Processes as _, Running, Started};
use crate::run::{ending, program, write_line};
use crate::tasks::Clock;

pub(crate) mod manager;
pub(crate) mod session;

use manager::{Job, Manager, Programs, Service, Unstarted};
use session::{is_xdg, Runs};

/// The variables that any resident needs, each given where the waker has it:
/// the home, the user and the language. Its temporary folder is the user's own
/// ([`temporary`]), and its [`PATH`] that of the user's session.
const ANY: &[&str] = &[
    "HOME",
    "USER",
    "LOGNAME",
    "LANG",
    "LANGUAGE",
    "LC_ALL",
    "LC_COLLATE",
    "LC_CTYPE",
    "LC_MESSAGES",
    "LC_MONETARY",
    "LC_NUMERIC",
    "LC_TIME",
];

/// The variable of the folders where a program is found by its name.
const PATH: &str = "PATH";

/// What macOS itself gives each process of a user: the encoding of its text.
const MACOS: &str = "__CF_USER_TEXT_ENCODING";

/// The variable of the temporary folder.
const TEMPORARY: &str = "TMPDIR";

/// The variable of the folder where the user's service manager answers.
const RUNTIME: &str = "XDG_RUNTIME_DIR";

/// The words of a log's line between the variables that a resident was given
/// and those that the service manager gives each service of the user's.
const BESIDE: &str = ", and by the service manager ";

/// The pause between two looks at whether an earlier resident has ended.
const LOOK: Duration = Duration::from_millis(50);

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

/// What becomes of the processes that a resident started, once the resident
/// has ended and the service manager cleans up behind it. A process that ends
/// by weir's own rules, as each of [`crate::children`], ends either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Children {
    /// The service manager ends them: on Linux each one, whatever its group
    /// and its session, and on a Mac those of the resident's own group.
    EndWithIt,
    /// The service manager leaves them, as a tool needs whose resident starts
    /// terminals, or agents that go on past it.
    OutliveIt,
}

/// A resident to wake, as its tool gives it.
#[derive(Clone, Copy, Debug)]
pub struct Wake<'a> {
    /// The resident's name, as its run gives it to
    /// [`Run::start`](crate::run::Run::start), for the line in its log.
    pub name: &'a str,
    /// The resident's program, by its whole path.
    pub program: &'a Path,
    /// The program's arguments, none of which holds a key or a token for a
    /// resident of the computer.
    pub args: &'a [&'a OsStr],
    /// The tool's state folder, which stands: weir never makes it.
    pub state: &'a Path,
    /// The file of the resident's log, by its path in the state folder. It
    /// takes the resident's output and errors after what it holds.
    pub log: &'a Path,
    /// The names of the variables that this tool's resident needs beside
    /// those that any resident needs. One that the waker lacks is not given.
    /// A resident of the computer gets an XDG folder, as `XDG_CONFIG_HOME`,
    /// only where this names it and it lies in no folder of a run, and never
    /// the waker's `PATH` or `TMPDIR`, even where this names them.
    /// A resident of a run is given every one that the run has. None holds a
    /// key or a token for a resident of the computer, whose service manager
    /// shows its variables: name the file or the store that holds the key.
    pub needs: &'a [&'a str],
    /// What the resident serves.
    pub serves: Serves,
    /// What becomes of the processes that a resident of the computer started,
    /// once it has ended.
    pub children: Children,
}

/// A resident that was woken. It runs on where this drops.
#[derive(Debug)]
pub struct Woken {
    process: Process,
    held: Held,
}

/// The process of a woken resident.
#[derive(Debug)]
enum Process {
    /// A child of this process.
    Child(Child),
    /// The service manager's, with what asks for it again.
    Managed {
        service: Service,
        programs: Programs,
        asks: BTreeMap<OsString, OsString>,
    },
}

/// What started a woken resident, which says what it runs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held {
    /// The run that woke it, whose resident it is.
    Run,
    /// The user's service manager, as this job: on a Mac launchd's, by its
    /// domain and its label, as `gui/501/<label>`, or `user/501/<label>` where
    /// the user has no session at the screen, in which the keychain does not
    /// open by itself; and a service of systemd's on Linux, by its label.
    Service(String),
    /// The command that woke it, in a session of its own, since the user has
    /// no service manager, as the words say: what ends all that the command
    /// started ends the resident.
    NoManager(String),
}

/// Why a wake started no resident.
#[derive(Debug)]
pub enum Unwoken {
    /// The user's service manager is there and refuses this command, in its
    /// own words, as launchd refuses each command in a sandbox. A tool does
    /// here what it does where no resident answers, or says that the resident
    /// is to be started outside of the check or the sandbox.
    Refused(String),
    /// A step of the wake failed, as the error says.
    Failed(io::Error),
}

impl fmt::Display for Unwoken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unwoken::Refused(why) => write!(
                f,
                "the service manager refuses to start the resident for this command: {why}"
            ),
            Unwoken::Failed(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Unwoken {}

impl From<io::Error> for Unwoken {
    fn from(error: io::Error) -> Unwoken {
        Unwoken::Failed(error)
    }
}

impl From<Unstarted> for Unwoken {
    fn from(why: Unstarted) -> Unwoken {
        match why {
            Unstarted::Refused(why) => Unwoken::Refused(why),
            Unstarted::Failed(error) => Unwoken::Failed(error),
            Unstarted::Absent(why) => Unwoken::Failed(io::Error::other(why)),
        }
    }
}

impl fmt::Display for Held {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Held::Run => f.write_str("in the run that woke it"),
            Held::Service(label) => write!(f, "as the service {label}"),
            Held::NoManager(why) => write!(
                f,
                "in a session of its own, started by no service manager: {why}"
            ),
        }
    }
}

impl Woken {
    /// The resident's process id.
    pub fn pid(&self) -> u32 {
        match &self.process {
            Process::Child(child) => child.id(),
            Process::Managed { service, .. } => service.pid,
        }
    }

    /// What started the resident. A tool tells its user of a
    /// [`Held::NoManager`].
    pub fn held(&self) -> &Held {
        &self.held
    }

    /// Whether the resident still runs. A waker that waits for the resident's
    /// first answer looks here too, and a waker that runs on so reaps a
    /// child that ended.
    pub fn runs(&mut self) -> io::Result<bool> {
        match &mut self.process {
            Process::Child(child) => Ok(child.try_wait()?.is_none()),
            Process::Managed {
                service,
                programs,
                asks,
            } => manager::runs(service, *programs, asks),
        }
    }
}

/// Wakes the resident `wake` and returns once its program has started,
/// waiting for no answer of it. Each ask of the service manager has its bound,
/// and where one resident of the tool's name and state folder runs already as
/// the manager's job, it is the answer, and none starts. One that has begun its
/// end, by [`Run::begin_end`](crate::run::Run::begin_end),
/// [`Run::stop`](crate::run::Run::stop) or
/// [`Run::end`](crate::run::Run::end), is no answer: the wake waits for its
/// process to go, and then starts the next. The resident starts in the home
/// folder, or in its state folder where there is no home folder.
///
/// Is [`Unwoken::Refused`] where the user's service manager is there and
/// refuses. Fails, naming the path, where the program is not a file by its whole path,
/// where the log does not open, or where the program does not start; and
/// naming the variable or the argument, where one that the tool names for a
/// resident of the computer holds a key or a token. Where it does not succeed, it leaves no
/// resident that it started.
pub fn wake(wake: &Wake) -> Result<Woken, Unwoken> {
    woken(wake, std::env::vars_os(), Some(manager::SYSTEM))
}

/// [`wake`] as on a computer whose user has no service manager, for a test
/// of a tool, whose own service manager may refuse the test.
#[cfg(feature = "kit")]
pub fn wake_with_no_manager(wake: &Wake) -> Result<Woken, Unwoken> {
    woken(wake, std::env::vars_os(), None)
}

/// The label of the job that [`wake`] has the service manager start for the
/// resident `name` of the state folder `state`, which stands: what a test
/// that asks the real one takes away again, by this label alone.
#[cfg(feature = "kit")]
pub fn label_of(name: &str, state: &Path) -> io::Result<String> {
    Ok(manager::label(name, &state.canonicalize()?))
}

/// [`wake`] from the environment `whole`, by the service manager's programs
/// `programs`, or with no service manager.
pub(crate) fn woken(
    wake: &Wake,
    whole: impl IntoIterator<Item = (OsString, OsString)>,
    programs: Option<Programs>,
) -> Result<Woken, Unwoken> {
    if !wake.program.is_absolute() || !wake.program.is_file() {
        return Err(unwoken(
            wake.program,
            io::Error::new(io::ErrorKind::NotFound, "it is no file by its whole path"),
        )
        .into());
    }
    let whole: BTreeMap<OsString, OsString> = whole.into_iter().collect();
    let given = match wake.serves {
        Serves::Computer => given(&whole, wake.needs),
        Serves::Run => whole.clone(),
    };
    if wake.serves == Serves::Computer {
        no_key(&given, wake.needs, wake.args)?;
    }
    let file = std::path::absolute(wake.state.join(wake.log))?;
    let log = opened(&file).map_err(|error| unlogged(&file, error))?;
    let held = match wake.serves {
        Serves::Run => {
            told(&log, &file, wake, &given, &[])?;
            Held::Run
        }
        Serves::Computer => match managed(wake, &whole, &given, &log, &file, programs) {
            Ok(woken) => return Ok(woken),
            Err(why @ (Unstarted::Refused(_) | Unstarted::Failed(_))) => return Err(why.into()),
            Err(Unstarted::Absent(why)) => {
                past_ending(wake.state, Instant::now() + manager::WAKE, || Ok(None))?;
                told(&log, &file, wake, &given, &[])?;
                Held::NoManager(why)
            }
        },
    };
    let child = started(wake, &given, &log).map_err(|error| unwoken(wake.program, error))?;
    let process = Process::Child(child);
    Ok(Woken { process, held })
}

/// Has the service manager start the resident `wake`, where it does not run
/// already, with the variables `given` and the `PATH` of the user's session.
/// `whole` is the waker's environment. The log `log`, whose file is `file`, then says who wakes it, and
/// why it did not start where it did not.
fn managed(
    wake: &Wake,
    whole: &BTreeMap<OsString, OsString>,
    given: &BTreeMap<OsString, OsString>,
    log: &File,
    file: &Path,
    programs: Option<Programs>,
) -> Result<Woken, Unstarted> {
    let programs = programs.ok_or_else(manager::absent)?;
    let asks = asks(whole, given);
    let manager = Manager::of(programs, wake.name, wake.state, &asks)?;
    let service = match past_ending(wake.state, manager.until, || manager.running())? {
        Some(service) => service,
        None => {
            let place = manager.place()?;
            let given = place.gives(given);
            told(log, file, wake, &given, &place.adds)?;
            let folder = std::path::absolute(folder(wake, &given))?;
            let job = Job {
                program: wake.program,
                args: wake.args,
                given: &given,
                folder: &folder,
                log: file,
                children: wake.children,
            };
            manager.start(&job, &place).inspect_err(|why| {
                let why = match why {
                    Unstarted::Absent(why) | Unstarted::Refused(why) => why.clone(),
                    Unstarted::Failed(error) => error.to_string(),
                };
                // The wake's answer says it too.
                let _ = noted(log, file, wake, &format!("started no resident: {why}"));
            })?
        }
    };
    Ok(Woken {
        held: Held::Service(service.name.clone()),
        process: Process::Managed {
            service,
            programs,
            asks,
        },
    })
}

/// What `managed` gives, the service manager's job where it runs,
/// once no resident of the state folder `state` is one that ends. Such a
/// resident answers nobody any more and holds its stores until its process
/// goes, so it is no answer to a wake, and the next one could not start beside
/// it. Fails where it still runs at `until`.
fn past_ending(
    state: &Path,
    until: Instant,
    managed: impl Fn() -> Result<Option<Service>, Unstarted>,
) -> Result<Option<Service>, Unstarted> {
    loop {
        let runs = managed()?;
        // The manager's word counts too: this process may see no process of
        // the computer's, as in a sandbox of Linux.
        let ends = ending(state).filter(|ending| {
            runs.as_ref().is_some_and(|runs| runs.pid == ending.pid)
                || Running.started(ending.pid) == Started::At(ending.start)
        });
        let Some(ends) = ends else {
            return Ok(runs);
        };
        if Instant::now() >= until {
            let words = format!("the last resident, pid {}, has not ended yet", ends.pid);
            return Err(io::Error::new(io::ErrorKind::TimedOut, words).into());
        }
        std::thread::sleep(LOOK);
    }
}

/// Writes to the log `log`, whose file is `file`, who wakes the resident
/// `wake`, which variables of `given` it is given, and which of `adds` the
/// service manager gives it beside them.
fn told(
    log: &File,
    file: &Path,
    wake: &Wake,
    given: &BTreeMap<OsString, OsString>,
    adds: &[String],
) -> io::Result<()> {
    let by = program().unwrap_or_else(|| "a program with no name".to_string());
    noted(log, file, wake, &words(&by, given, adds))
}

/// Writes the line `words` of the resident `wake` to the log `log`, whose
/// file is `file`.
fn noted(mut log: &File, file: &Path, wake: &Wake, words: &str) -> io::Result<()> {
    write_line(&mut log, Clock::system(), wake.name, words).map_err(|error| unlogged(file, error))
}

/// Refuses a variable of `given` that `needs` names, or an argument of `args`,
/// that holds a key or a token, naming it and never its value: the service
/// manager shows both to each process of the user.
pub(crate) fn no_key(
    given: &BTreeMap<OsString, OsString>,
    needs: &[&str],
    args: &[&OsStr],
) -> io::Result<()> {
    let needed = needs.iter().filter_map(|name| {
        let value = given.get(OsStr::new(name))?;
        Some((format!("the variable {name}"), value.as_os_str()))
    });
    let args = args
        .iter()
        .enumerate()
        .map(|(at, arg)| (format!("the argument {}", at + 1), *arg));
    for (what, value) in needed.chain(args) {
        if let Some(held) = key_in(&value.to_string_lossy()) {
            let words =
                format!("{what} holds {held}, which a resident of the computer is not given");
            return Err(io::Error::new(io::ErrorKind::InvalidInput, words));
        }
    }
    Ok(())
}

/// The least hexadecimal digits in a row that count as a key: 128 bits. The
/// parts of a UUID are shorter.
const HEXADECIMAL: usize = 32;

/// The key or the token that `value` holds, in words, or none. weir's one set
/// of patterns passes a run of hexadecimal digits, since an event may name a
/// commit. No resident needs one from its waker, so here it counts. A path
/// passes both, since a folder's name can look like a key.
fn key_in(value: &str) -> Option<String> {
    // The value of an argument such as `--config=/a/path`.
    let own = match value.split_once('=') {
        Some((name, own)) if name.starts_with('-') => own,
        _ => value,
    };
    let path = Path::new(own).is_absolute();
    let mut forms = vec![SecretForm::PrivateKey, SecretForm::Token];
    if !path {
        forms.push(SecretForm::MixedRun);
    }
    if let Some((_, form)) = weir_words::first_secret(value, &forms) {
        return Some(form.to_string());
    }
    if holds_password(value) {
        return Some("an address with a password".to_string());
    }
    let mut runs = own.split(|c: char| !c.is_ascii_hexdigit());
    (!path && runs.any(|run| run.len() >= HEXADECIMAL))
        .then(|| "a long run of hexadecimal digits".to_string())
}

/// Whether `value` holds an address such as `https://user:password@host`.
fn holds_password(value: &str) -> bool {
    value.split("://").skip(1).any(|rest| {
        let ends = |c: char| matches!(c, '/' | '?' | '#') || c.is_whitespace();
        let host = rest.split(ends).next().unwrap_or_default();
        host.rsplit_once('@')
            .and_then(|(user, _)| user.split_once(':'))
            .is_some_and(|(_, password)| !password.is_empty())
    })
}

/// The folder in which the resident `wake` starts: the home folder that
/// `given` names, or the state folder where there is none.
fn folder<'a>(wake: &Wake<'a>, given: &'a BTreeMap<OsString, OsString>) -> &'a Path {
    given
        .get(OsStr::new("HOME"))
        .map(Path::new)
        .filter(|home| home.is_absolute() && home.is_dir())
        .unwrap_or(wake.state)
}

/// Starts the resident `wake` as a child, with the variables `given` alone,
/// its output and its errors to `log`.
fn started(wake: &Wake, given: &BTreeMap<OsString, OsString>, log: &File) -> io::Result<Child> {
    let mut command = Command::new(wake.program);
    command
        .args(wake.args)
        .env_clear()
        .envs(given)
        .current_dir(folder(wake, given))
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
/// that `needs` names, an XDG folder among them only where it lies in no
/// folder of a run. Where `whole` names no home folder, and on Linux no
/// folder of the user's service manager that `needs` names, it holds the
/// system's own. Its temporary folder is never the waker's, even where `needs`
/// names it: a run's goes with the run, and each child call of the resident
/// needs one. Nor is its `PATH`, which is the fixed one until the user's
/// session says its own ([`manager::Place::gives`]).
pub(crate) fn given(
    whole: &BTreeMap<OsString, OsString>,
    needs: &[&str],
) -> BTreeMap<OsString, OsString> {
    let user = temporary();
    let runs = Runs::of(
        whole.get(OsStr::new(TEMPORARY)).map(OsString::as_os_str),
        user.as_deref(),
    );
    let mut given: BTreeMap<OsString, OsString> = whole
        .iter()
        .filter(|(name, value)| {
            let is = |one: &&str| name.as_os_str() == OsStr::new(one);
            let named = needs.iter().any(is);
            if is_xdg(name) {
                return named && runs.hold_none_of(value);
            }
            named || ANY.iter().any(is) || (cfg!(target_os = "macos") && is(&MACOS))
        })
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    given.insert(PATH.into(), session::fixed_path());
    given.remove(OsStr::new(TEMPORARY));
    if let Some(folder) = user {
        given.insert(TEMPORARY.into(), folder);
    }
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

/// The environment of each ask of the service manager: that of the resident,
/// `given`, with the folder where the manager answers the waker, as its
/// environment `whole` names it.
fn asks(
    whole: &BTreeMap<OsString, OsString>,
    given: &BTreeMap<OsString, OsString>,
) -> BTreeMap<OsString, OsString> {
    let mut asks = given.clone();
    if let Some(folder) = whole.get(OsStr::new(RUNTIME)) {
        asks.insert(RUNTIME.into(), folder.clone());
    }
    asks
}

/// The user's own temporary folder, as macOS gives it to each of the user's
/// sessions.
#[cfg(target_os = "macos")]
pub(crate) fn temporary() -> Option<OsString> {
    use std::os::unix::ffi::OsStringExt as _;
    let mut path = vec![0_u8; 1024];
    // SAFETY: the call writes at most the length that it is given to `path`.
    let length = unsafe {
        nix::libc::confstr(
            nix::libc::_CS_DARWIN_USER_TEMP_DIR,
            path.as_mut_ptr().cast(),
            path.len(),
        )
    };
    // The length counts the zero that ends the path, and is 0 for no answer.
    path.truncate(
        length
            .checked_sub(1)
            .filter(|length| *length < path.len())?,
    );
    (!path.is_empty()).then(|| OsString::from_vec(path))
}

/// None: elsewhere a program with no such variable takes the system's.
#[cfg(not(target_os = "macos"))]
pub(crate) fn temporary() -> Option<OsString> {
    None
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
/// variables `given`, beside which the service manager gives it `adds`: their
/// names alone.
pub(crate) fn words(by: &str, given: &BTreeMap<OsString, OsString>, adds: &[String]) -> String {
    let names: Vec<_> = given.keys().map(|name| name.to_string_lossy()).collect();
    let mut words = format!("woken by {by}, given {}", names.join(", "));
    // A variable of the job's own goes before the service manager's.
    let mut adds = adds.to_vec();
    adds.retain(|name| !given.contains_key(OsStr::new(name)));
    if !adds.is_empty() {
        words.push_str(&format!("{BESIDE}{}", adds.join(", ")));
    }
    words
}

/// The error of a resident whose program `program` did not start.
fn unwoken(program: &Path, error: io::Error) -> io::Error {
    let words = format!("the resident {} did not start: {error}", program.display());
    io::Error::new(error.kind(), words)
}
