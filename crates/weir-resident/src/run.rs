//! What a resident alone does with its version and its end: its run's
//! start, refused where the tool is older than the newest version that
//! has run; its answer to a client's ask to take over or to end; and its
//! end, with the one line of why it ends in its log
//! (an-older-client-never-ends-a-newer-resident,
//! a-resident-writes-why-it-ends).
//!
//! A tool stops its resident through [`Run::stop`], which writes the line
//! before it stops any task, so that a run killed while its stop waits has
//! said why it ended, and then stops the tasks within the tool's bound
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds). A restart in
//! place, which keeps its children and stops no task, goes through
//! [`Run::end`]. Before any of these, and before its socket shuts, the tool
//! calls [`Run::begin_end`], so that a wake that finds no answer waits for
//! this process rather than taking it for the resident.
//!
//! A run is marked in `resident/run` while it runs. A run that ends with
//! no line, as one that the service manager kills does, leaves its mark,
//! and the next start writes that the last run ended with no line
//! (the-service-manager-starts-each-resident). A resident whose work stands
//! still ends at once, with the line of an error that names what stood
//! still, and needs no call of the tool's.
//!
//! The tool gives its resident's name, its state folder, its version as
//! text, its clock and its log, and calls these parts from its own socket
//! code, which stays the tool's.

use std::fmt;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use nix::sys::signal::Signal;
use time::{OffsetDateTime, UtcOffset};

use crate::children::record::Owner;
use crate::children::sweep::{self, Running};
use crate::tasks::{Clock, StillRunning, Tasks};
use crate::version::{self, one_line, write_whole, Newest, Unraised, Version};

/// The file in [`version::FOLDER`] that marks the run while it runs.
pub const FILE: &str = "run";

/// The format and major of a run's mark
/// (every-record-names-its-format-and-major).
pub const FORMAT: &str = "weir-run/1";

/// How many files a resident may hold open at once, where its hard limit
/// allows it. launchd gives each service 256, which the stores of a few drives
/// and their callers' connections fill.
const FILES: u64 = 65_536;

/// The soft limit of open files that a process of the limits `soft` and `hard`
/// takes: none where its own is enough already, or can go no higher.
pub(crate) fn files_for(soft: u64, hard: u64) -> Option<u64> {
    let files = FILES.min(hard);
    (soft < files).then_some(files)
}

/// Raises this process's soft limit of open files, as [`files_for`] says. Each
/// process that it starts from now on has the limit too.
fn raise_files() -> io::Result<()> {
    use nix::libc::{getrlimit, rlimit, setrlimit, RLIMIT_NOFILE};
    let mut limit = rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: the call writes one `rlimit` to `limit`.
    if unsafe { getrlimit(RLIMIT_NOFILE, &raw mut limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let Some(files) = files_for(limit.rlim_cur, limit.rlim_max) else {
        return Ok(());
    };
    limit.rlim_cur = files;
    // SAFETY: the call reads one `rlimit` from `limit`.
    match unsafe { setrlimit(RLIMIT_NOFILE, &raw const limit) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

/// The file in [`version::FOLDER`] that names the process of a run that has
/// begun its end, until the next run starts: that process answers no client
/// any more, though it can still run for as long as its tasks take to stop.
const ENDING: &str = "ending";

/// The format and major of an ending run's file.
const ENDING_FORMAT: &str = "weir-ending/1";

/// Names this process as one that ends, in the state folder `state`.
fn mark_ending(state: &Path) -> Result<(), EndError> {
    let file = state.join(version::FOLDER).join(ENDING);
    let this = sweep::this(&Running).map_err(|error| (file.clone(), error));
    this.and_then(|Owner { pid, start }| {
        let text = format!("format: {ENDING_FORMAT}\npid: {pid}\nstart: {start}\n");
        write_whole(&file, text.as_bytes())
    })
    .map_err(|(path, error)| EndError::Io { path, error })
}

/// The process of the run in the state folder `state` that has begun its end:
/// none where no run did since the last start, or where its file does not
/// read, which a wake takes for none.
pub(crate) fn ending(state: &Path) -> Option<Owner> {
    let file = state.join(version::FOLDER).join(ENDING);
    let text = std::fs::read_to_string(file).ok()?;
    let (mut pid, mut start) = (None, None);
    for (name, value) in version::fields(&text, ENDING_FORMAT).ok()? {
        match name {
            "pid" => pid = value.parse().ok(),
            "start" => start = value.parse().ok(),
            _ => {}
        }
    }
    Some(Owner {
        pid: pid?,
        start: start?,
    })
}

/// A resident's run, from its start to its end: its state folder, its
/// name, its version, the newer of its version and the record that its
/// start read, its clock and its log.
pub struct Run {
    last: Arc<Last>,
    version: Option<Version>,
    /// The newer of the run's version and the record's at its start,
    /// against which the run answers a client's ask: none only for a run
    /// of no version, which starts only where no record is there.
    newest: Option<Version>,
}

/// What the end of a run takes: its state folder, its name, its clock and
/// its log. The end of a resident that stands still takes it too, beside
/// the tool, which holds the run.
struct Last {
    state: PathBuf,
    name: String,
    clock: Clock,
    log: Mutex<Box<dyn Write + Send>>,
}

/// The run of this process, while the tool holds it.
static RUN: Mutex<Weak<Last>> = Mutex::new(Weak::new());

/// The run that goes on in this process.
fn current() -> Option<Arc<Last>> {
    // The unit tests are many residents in one process, and no line of one
    // goes to another's log.
    if cfg!(test) {
        return None;
    }
    RUN.lock().unwrap_or_else(PoisonError::into_inner).upgrade()
}

/// Whether a run goes on in this process.
pub(crate) fn goes_on() -> bool {
    current().is_some()
}

/// Writes the line of an end on the error `words`, as the process ends at
/// once: to the log of its run, whose mark goes as at each end. The line goes
/// to its standard error, under its program's name, where it has no run or the
/// log refuses the line, and where that is a terminal, since the person there
/// may not see the log.
pub(crate) fn end_at_once(words: String) {
    let why = Why::Error(words);
    let taken = current().is_some_and(|last| !matches!(last.end(&why), Err(EndError::Log(_))));
    tells_stderr(taken, &format!("ends: {why}"));
}

/// Writes the line `words` to the log of the run that goes on, and to the
/// standard error as [`end_at_once`] does.
pub(crate) fn tells(words: &str) {
    let taken = current().is_some_and(|last| last.line(words).is_ok());
    tells_stderr(taken, words);
}

/// Writes the line `words` to the standard error, where the log has not
/// `taken` it or a person may read it there.
fn tells_stderr(taken: bool, words: &str) {
    if taken && !io::stderr().is_terminal() {
        return;
    }
    let name = program().unwrap_or_else(|| "resident".to_string());
    // Nothing is left that could take the line.
    let _ = write_line(&mut io::stderr(), Clock::system(), &name, words);
}

/// The name of this process's program, with no folder: none where the system
/// does not say it.
pub(crate) fn program() -> Option<String> {
    let program = std::env::current_exe().ok()?;
    Some(program.file_name()?.to_string_lossy().into_owned())
}

impl fmt::Debug for Run {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Run")
            .field("state", &self.last.state)
            .field("name", &self.last.name)
            .field("version", &self.version)
            .field("newest", &self.newest)
            .finish_non_exhaustive()
    }
}

impl Run {
    /// Starts the run of the resident that the tool names `name`, of the
    /// version that the text `version` writes, in the state folder
    /// `state`, once the tool holds its resident's lock. The run's clock
    /// is `clock`, and its log is `log`, the tool's standard error or a
    /// file. In order, it:
    ///
    /// 1. refuses the start where the record of the newest version names
    ///    a newer version, where the run gives no version and the record
    ///    is there, since no version is older than every version, or
    ///    where the record does not read, writing `starts no resident:`
    ///    and the refusal to the log, and changing no file
    ///    (an-older-client-never-ends-a-newer-resident,
    ///    a-tool-reads-its-version-from-the-package-that-installed-it);
    /// 2. writes the line for a last run whose mark is still there, which
    ///    ended with no line (a-resident-writes-why-it-ends);
    /// 3. raises the record to the run's version and executable, where the
    ///    run has a version; a run of no version, which starts only where
    ///    no record is there, writes none;
    /// 4. writes the run's mark `resident/run` whole: its format, its
    ///    process id, its version where it has one, and its start time, and
    ///    takes away the file of the last run's end, `resident/ending`.
    ///
    /// It then raises the process's soft limit of open files to 65,536, or to
    /// its hard limit where that is less, however the resident was started. It
    /// writes a line where the system refuses that, and the run goes on.
    ///
    /// It makes `resident/` in a state folder that stands, and never makes
    /// the state folder.
    pub fn start(
        state: &Path,
        name: &str,
        version: &str,
        clock: Clock,
        mut log: Box<dyn Write + Send>,
    ) -> Result<Run, StartError> {
        let own = Version::parse(version);
        let recorded = version::admit(state, own.as_ref())
            .map_err(|refused| refuse(&mut log, clock, name, refused))?;
        let mark = state.join(version::FOLDER).join(FILE);
        let last = match Mark::read(&mark) {
            Ok(None) => None,
            Ok(Some(mark)) => Some(mark.to_string()),
            Err(why) => Some(format!(
                "the last run ended with no line, and its mark does not read: {why}"
            )),
        };
        if let Some(last) = last {
            write_line(&mut log, clock, name, &last).map_err(StartError::Log)?;
        }
        if let Some(own) = &own {
            let raised = Newest {
                version: own.clone(),
                program: std::env::current_exe().ok(),
            };
            match raised.raise(state) {
                Ok(_) => {}
                Err(Unraised::Unread(unread)) => {
                    let refused = version::Refused::Unread(unread);
                    return Err(refuse(&mut log, clock, name, refused));
                }
                Err(Unraised::Io { path, error }) => return Err(StartError::Io { path, error }),
            }
        }
        let started = clock.now();
        let marked = Mark {
            pid: std::process::id(),
            version: own.clone(),
            started: utc(started),
        };
        version::folder(state)
            .and_then(|_| write_whole(&mark, marked.bytes().as_bytes()))
            .map_err(|(path, error)| StartError::Io { path, error })?;
        // A restart in place runs on as the process that the file names.
        let ending = state.join(version::FOLDER).join(ENDING);
        match std::fs::remove_file(&ending) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(StartError::Io {
                    path: ending,
                    error,
                })
            }
            _ => {}
        }
        let last = Arc::new(Last {
            state: state.to_path_buf(),
            name: name.to_string(),
            clock,
            log: Mutex::new(log),
        });
        if let Err(error) = raise_files() {
            let words = format!("could not raise its limit of open files: {error}");
            last.line(&words).map_err(StartError::Log)?;
        }
        *RUN.lock().unwrap_or_else(PoisonError::into_inner) = Arc::downgrade(&last);
        Ok(Run {
            last,
            newest: recorded.map(|newest| newest.version).max(own.clone()),
            version: own,
        })
    }

    /// The answer to a client's ask: the [`Why`] that the tool passes to
    /// [`Run::stop`], or to [`Run::end`] for a restart in place, or why the ask is refused, against the newer of the
    /// run's version and the record that its start read, in the order
    /// where no version is older than every version
    /// (an-older-client-never-ends-a-newer-resident,
    /// a-tool-reads-its-version-from-the-package-that-installed-it):
    ///
    /// - A take-over passes where the client gives a version newer than
    ///   that. A run of no version started where no record was there, so
    ///   any client of a version takes over from it. A client of no
    ///   version takes over from no resident.
    /// - An end is refused first where the client gives no version, since
    ///   such a client ends no resident, even one of no version. It then
    ///   passes where the client's version is not older than that.
    pub fn answer(&self, ask: &Ask) -> Result<Why, Refused> {
        let newest = self.newest.as_ref();
        match ask {
            Ask::TakeOver { version } => match Version::parse(version) {
                None => Err(Refused::TakeOverByNoVersion),
                Some(client) => match newest {
                    Some(newer) if client <= *newer => Err(Refused::TakeOver {
                        client,
                        newer: newer.clone(),
                    }),
                    _ => Ok(Why::TakeOver(client)),
                },
            },
            Ask::End { version, pid } => match Version::parse(version) {
                None => Err(Refused::EndByNoVersion { pid: *pid }),
                Some(client) => match newest {
                    Some(newer) if client < *newer => Err(Refused::End {
                        client,
                        pid: *pid,
                        newer: newer.clone(),
                    }),
                    _ => Ok(Why::Asked {
                        version: client,
                        pid: *pid,
                    }),
                },
            },
        }
    }

    /// Says that this process ends: names it in `resident/ending`, so that a
    /// wake waits for its end and takes it for no answer. A tool calls it
    /// before its resident shuts its socket or answers no more, however long
    /// it then drains, and ends the run by [`Run::stop`] or [`Run::end`] after
    /// that. It writes no line and leaves the run's mark, so a run killed as
    /// it drains is still one that ended with no line. A call that comes again
    /// changes nothing.
    pub fn begin_end(&self) -> Result<(), EndError> {
        mark_ending(&self.last.state)
    }

    /// Stops the resident: ends the run as [`Run::end`] does, with its line
    /// of why, before it cancels or waits for any of `tasks`, the resident's
    /// own; then stops them within `within`, as [`Tasks::stop`] does, also
    /// where the log did not take the line. Gives how both went.
    ///
    /// The line comes first, so a run that the service manager kills while
    /// its stop waits leaves its line and no mark, and the next start says
    /// nothing of it (a-resident-writes-why-it-ends).
    pub async fn stop(self, why: Why, tasks: &Tasks, within: Duration) -> Stop {
        Stop {
            line: self.end(why),
            tasks: tasks.stop(within).await,
        }
    }

    /// Ends the run: writes the one line of why it ends to the log, then names
    /// this process in `resident/ending`, as [`Run::begin_end`] does before,
    /// and removes the run's mark (a-resident-writes-why-it-ends). Where the
    /// log does not take the line, the mark stays, so the next start says
    /// that this run ended with no line. A restart in place ends its run
    /// so, with [`Why::TakeOver`], before its exec, since it stops no task;
    /// a resident's stop goes through [`Run::stop`].
    pub fn end(self, why: Why) -> Result<(), EndError> {
        self.last.end(&why)
    }
}

impl Last {
    /// Writes the line `words` to the log.
    fn line(&self, words: &str) -> io::Result<()> {
        let mut log = self.log.lock().unwrap_or_else(PoisonError::into_inner);
        write_line(&mut *log, self.clock, &self.name, words)
    }

    /// Writes the line of `why` to the log, names this process as one that
    /// ends, whatever became of the line, then removes the run's mark.
    fn end(&self, why: &Why) -> Result<(), EndError> {
        let line = self.line(&format!("ends: {why}"));
        let ending = mark_ending(&self.state);
        line.map_err(EndError::Log)?;
        let mark = self.state.join(version::FOLDER).join(FILE);
        match std::fs::remove_file(&mark) {
            Ok(()) => ending,
            Err(error) if error.kind() == io::ErrorKind::NotFound => ending,
            Err(error) => Err(EndError::Io { path: mark, error }),
        }
    }
}

/// How a resident's stop went: how the line of why it ends went to the log,
/// and what still runs at the stop's bound.
#[derive(Debug)]
#[must_use = "a stop says whether its line was written and what still runs"]
pub struct Stop {
    /// How the run's end went: its line and its mark.
    pub line: Result<(), EndError>,
    /// How the stop of the resident's tasks went.
    pub tasks: Result<(), StillRunning>,
}

/// Why a run's start failed.
#[derive(Debug)]
pub enum StartError {
    /// The tool is older than the newest version that has run, or the
    /// record of that version does not read: it starts no resident.
    Refused(version::Refused),
    /// A file or a folder of the state folder could not be written or
    /// made.
    Io {
        /// The file or the folder, or the state folder where it is gone.
        path: PathBuf,
        /// What went wrong.
        error: io::Error,
    },
    /// The log did not take the line for the last run.
    Log(io::Error),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartError::Refused(refused) => write!(f, "starts no resident: {refused}"),
            StartError::Io { path, error } => write!(f, "{}: {error}", path.display()),
            StartError::Log(error) => write!(f, "the log did not take a line: {error}"),
        }
    }
}

impl std::error::Error for StartError {}

/// Why a run's end failed.
#[derive(Debug)]
pub enum EndError {
    /// The log did not take the line of why the run ends, and the run's
    /// mark stays.
    Log(io::Error),
    /// The run's mark could not be removed, or the file of its end written.
    Io {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        error: io::Error,
    },
}

impl fmt::Display for EndError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EndError::Log(error) => write!(f, "the log did not take a line: {error}"),
            EndError::Io { path, error } => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for EndError {}

/// Why a resident's run ends, as its one line names it: idle, with the
/// limit; a take-over, with the version that takes over; a client's ask
/// to end, with the client's version and process id; a signal; or an
/// error (a-resident-writes-why-it-ends). An ask to end passes only from
/// a client of a version, so the ask always names one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// No client came for the limit.
    Idle(Duration),
    /// A client of the newer version takes over.
    TakeOver(Version),
    /// A client asked the run to end: its version and its process id.
    Asked {
        /// The client's version.
        version: Version,
        /// The client's process id.
        pid: u32,
    },
    /// The signal of this number came.
    Signal(i32),
    /// An error, in its words.
    Error(String),
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Why::Idle(limit) => write!(f, "idle for {}s", limit.as_secs()),
            Why::TakeOver(version) => write!(f, "{version} takes over"),
            Why::Asked { version, pid } => write!(f, "asked to end by {version}, pid {pid}"),
            Why::Signal(number) => match Signal::try_from(*number) {
                Ok(signal) => write!(f, "signal {}", signal.as_str()),
                Err(_) => write!(f, "signal {number}"),
            },
            Why::Error(words) => write!(f, "error: {words}"),
        }
    }
}

/// A client's ask of a resident, with the client's version as its
/// `hello` or its ask carries it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Take over from the resident.
    TakeOver {
        /// The client's version, as text.
        version: String,
    },
    /// End the resident.
    End {
        /// The client's version, as text.
        version: String,
        /// The client's process id, as the tool's socket reads it.
        pid: u32,
    },
}

/// Why a resident refuses a client's ask: a client of no version asks
/// it, or the client is not newer, for a take-over, or is older, for an
/// end, than the newer of the run's version and the record's
/// (an-older-client-never-ends-a-newer-resident,
/// a-tool-reads-its-version-from-the-package-that-installed-it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// A take-over by a client of no version, which takes over from no
    /// resident.
    TakeOverByNoVersion,
    /// A take-over by a client that is not newer than the run and the
    /// record.
    TakeOver {
        /// The client's version.
        client: Version,
        /// The newer of the run's version and the record's.
        newer: Version,
    },
    /// An end that a client of no version asks for, which ends no
    /// resident.
    EndByNoVersion {
        /// The client's process id.
        pid: u32,
    },
    /// An end that a client older than the run or the record asks for.
    End {
        /// The client's version.
        client: Version,
        /// The client's process id.
        pid: u32,
        /// The newer of the run's version and the record's.
        newer: Version,
    },
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refused::TakeOverByNoVersion => f.write_str(
                "a take-over by a client of no version is refused: \
                 a client that gives no version takes over from no resident",
            ),
            Refused::TakeOver { client, newer } => write!(
                f,
                "a take-over by {client} is refused: it is not newer than {newer}"
            ),
            Refused::EndByNoVersion { pid } => write!(
                f,
                "an end asked by a client of no version, pid {pid}, is refused: \
                 a client that gives no version ends no resident"
            ),
            Refused::End { client, pid, newer } => write!(
                f,
                "an end asked by {client}, pid {pid}, is refused: it is older than {newer}"
            ),
        }
    }
}

impl std::error::Error for Refused {}

/// The mark of a run, `resident/run`: its process id, its version where
/// it has one, and its start time.
struct Mark {
    pid: u32,
    version: Option<Version>,
    started: String,
}

impl Mark {
    /// The mark's bytes, recutils, its format first.
    fn bytes(&self) -> String {
        let mut text = format!("format: {FORMAT}\npid: {}\n", self.pid);
        if let Some(version) = &self.version {
            text.push_str(&format!("version: {version}\n"));
        }
        text.push_str(&format!("started: {}\n", self.started));
        text
    }

    /// The mark in `file`: none where it is not there, and what is wrong
    /// where it does not read.
    fn read(file: &Path) -> Result<Option<Mark>, String> {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.to_string()),
        };
        let (mut pid, mut version, mut started) = (None, None, None);
        for (name, value) in version::fields(&text, FORMAT)? {
            match name {
                "pid" => pid = Some(value),
                "version" => version = Some(value),
                "started" => started = Some(value),
                _ => {}
            }
        }
        let pid = match pid {
            None => return Err("it names no pid".to_string()),
            Some(pid) => pid
                .parse()
                .map_err(|_| format!("its pid `{pid}` is no process id"))?,
        };
        let version = match version {
            None => None,
            Some(text) => Some(
                Version::parse(text)
                    .ok_or_else(|| format!("its version `{text}` is no version"))?,
            ),
        };
        let started = started.ok_or_else(|| "it names no start".to_string())?;
        Ok(Some(Mark {
            pid,
            version,
            started: started.to_string(),
        }))
    }
}

impl fmt::Display for Mark {
    /// The line for the last run that this mark marks, which ended with
    /// no line.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the last run, of ")?;
        match &self.version {
            Some(version) => write!(f, "{version}")?,
            None => f.write_str("no version")?,
        }
        write!(
            f,
            ", pid {}, started {}, ended with no line",
            self.pid, self.started
        )
    }
}

/// The start's refusal `refused`, written to `log` as the line
/// `starts no resident:` and its words. The refusal is the start's answer,
/// which the tool says itself where the log does not take the line.
fn refuse(log: &mut dyn Write, clock: Clock, name: &str, refused: version::Refused) -> StartError {
    let _ = write_line(log, clock, name, &format!("starts no resident: {refused}"));
    StartError::Refused(refused)
}

/// Writes one line to `log`: the time of `clock` in UTC to the second, a
/// space, the resident's name `name`, `: ` and `words`, each line break a
/// space, with one write and a flush.
pub(crate) fn write_line(
    log: &mut dyn Write,
    clock: Clock,
    name: &str,
    words: &str,
) -> io::Result<()> {
    let line = format!(
        "{} {}: {}\n",
        utc(clock.now()),
        one_line(name),
        one_line(words)
    );
    log.write_all(line.as_bytes())?;
    log.flush()
}

/// `at` in UTC to the second, as `2026-12-12T05:53:31Z`.
fn utc(at: OffsetDateTime) -> String {
    let at = at.to_offset(UtcOffset::UTC);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    )
}
