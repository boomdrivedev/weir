//! The one call through which a tool starts each process: the child's
//! process group, its record in the tool's state folder, its end, the
//! tool's limit on its children, and the sweep of leftover groups when a
//! resident starts
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call,
//! each-worker-starts-through-process-wrap,
//! a-resident-ends-its-leftover-worker-groups-when-it-starts,
//! workers-end-with-their-owner, nothing-detached).
//!
//! The seam [`Run`] runs a call to its end, synchronously, and has three
//! forms: [`Children`] on a resident's edge, [`Direct`] in a process with
//! no runtime, and the kit's scripted fake. [`Children::count`] gives the
//! count of a resident's live children, which its idle check reads.
//!
//! [`Children`] is also the child call through which `weir-attach` reads
//! the host's key, and keeps and reads a tool's secret in the macOS
//! keychain ([`weir_attach::Runs`]).

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt;
use std::io::{self, Seek as _, SeekFrom, Write as _};
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use nix::fcntl::{open, OFlag};
use nix::sys::stat::Mode;
use nix::sys::wait::{waitpid, WaitPidFlag, WaitStatus};
use nix::unistd::Pid;
use process_wrap::tokio::{CommandWrap, KillOnDrop, ProcessGroup};
use tokio::process::{ChildStderr, ChildStdin, ChildStdout};
use tokio::runtime::Handle;
use tokio::sync::{oneshot, watch, OwnedSemaphorePermit, Semaphore};
use tokio::time::Instant;
use tokio_util::sync::{CancellationToken, DropGuard};
use weir_bounded::{end_group, span, taken, GRACE};

use crate::tasks::Tasks;

mod direct;
mod key;
mod owner;
pub mod record;
pub(crate) mod sweep;

#[cfg(test)]
pub(crate) use direct::inherits_no_owner;
pub use direct::{Direct, DirectChild};
pub use record::{Owner, Record};
pub use weir_bounded::{Ended, Halt, Stopped};

use owner::{Held, Leader, Owned};
use record::Recorder;
use sweep::{Fate, Processes, Running};

/// The variable that names a child's owner to a process that starts
/// children on the owner's behalf: `<pid>:<start>:<folder>`, the owner's
/// pid, its start time and the folder of its children's records.
pub const OWNER: &str = "WEIR_RESIDENT_OWNER";

/// A call that starts one process: its command, the word for what the
/// child is, its input, its limit, its grace, and how much of its output
/// a run to its end keeps.
pub struct Call {
    command: Command,
    what: String,
    input: Option<Vec<u8>>,
    limit: Duration,
    grace: Option<Duration>,
    kept: Option<u64>,
}

impl fmt::Debug for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Call")
            .field("what", &self.what)
            .field("command", &self.command)
            .field("limit", &self.limit)
            .field("grace", &self.grace)
            .field("kept", &self.kept)
            .finish_non_exhaustive()
    }
}

impl Call {
    /// The call of `command`, a child that the tool calls `what`, which
    /// runs at most `limit`, counted from when the call is made: past it,
    /// the child is ended. A long worker names a long limit
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    pub fn new(what: &str, command: Command, limit: Duration) -> Call {
        Call {
            command,
            what: what.to_string(),
            input: None,
            limit,
            grace: None,
            kept: None,
        }
    }

    /// The call with `input` on the child's standard input, from an
    /// unnamed temporary file, so that no task writes it.
    pub fn with_input(mut self, input: impl Into<Vec<u8>>) -> Call {
        self.input = Some(input.into());
        self
    }

    /// The call with its own grace between `SIGTERM` and `SIGKILL`.
    pub fn with_grace(mut self, grace: Duration) -> Call {
        self.grace = Some(grace);
        self
    }

    /// The call with the most of each of its output and its errors that a
    /// run to its end keeps: past it, the rest is said cut.
    pub fn with_kept(mut self, kept: u64) -> Call {
        self.kept = Some(kept);
        self
    }

    /// The word for what the child is.
    pub fn what(&self) -> &str {
        &self.what
    }

    /// The call's command.
    pub fn command(&self) -> &Command {
        &self.command
    }

    /// The call's command, to set.
    pub fn command_mut(&mut self) -> &mut Command {
        &mut self.command
    }

    /// The call's input, where it has one.
    pub fn input(&self) -> Option<&[u8]> {
        self.input.as_deref()
    }

    /// The call's limit.
    pub fn limit(&self) -> Duration {
        self.limit
    }

    /// The call with the shorter of its limit and `most`. The kit alone
    /// calls it.
    #[cfg(feature = "kit")]
    pub(crate) fn within(mut self, most: Duration) -> Call {
        self.limit = self.limit.min(most);
        self
    }

    /// The call's grace: its own, else weir-bounded's [`GRACE`].
    pub fn grace(&self) -> Duration {
        self.grace.unwrap_or(GRACE)
    }

    /// How much of each of its output and its errors a run to its end
    /// keeps: its own, else all.
    pub fn kept(&self) -> u64 {
        self.kept.unwrap_or(u64::MAX)
    }
}

/// Sets `input` on the standard input of `command` from an unnamed
/// temporary file, so that no task or thread writes it.
fn given(command: &mut Command, input: &[u8]) -> io::Result<()> {
    let mut file = tempfile::tempfile()?;
    file.write_all(input)?;
    file.seek(SeekFrom::Start(0))?;
    command.stdin(Stdio::from(file));
    Ok(())
}

/// The words of a call whose child did not start, naming its folder of
/// records.
fn unstarted(what: &str, folder: &Path, error: io::Error) -> io::Error {
    io::Error::new(
        error.kind(),
        format!(
            "the child `{what}` did not start, with its record in {}: {error}",
            folder.display()
        ),
    )
}

/// How a child ended: its leader's exit, and what stopped it, where
/// anything did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exit {
    /// The leader's exit.
    pub status: ExitStatus,
    /// What ended the child before it ended by itself: its limit, or its
    /// caller's halt or its resident's stop.
    pub stopped: Option<Stopped>,
}

/// The answer of a call that `stopped` came before its child started: no
/// process ran, so it has no exit and no output.
pub(crate) fn unrun(stopped: Stopped) -> Ended {
    Ended {
        status: None,
        stopped: Some(stopped),
        stdout: Vec::new(),
        stderr: Vec::new(),
        stdout_cut: false,
        stderr_cut: false,
    }
}

/// The seam through which a tool's code runs a program to its end:
/// synchronous, so that a core call on the blocking pool can take it.
pub trait Run: Send + Sync {
    /// Runs `call` to its end, its limit or its caller's `halt`, whichever
    /// comes first, with its input, and gives its exit, its output, its
    /// errors and what stopped it, where anything did. A call begun with
    /// its halt set starts no process, and is said halted with no exit.
    fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended>;
}

/// What a kit is told of each real child that it holds: its start, with
/// its word and its call's limit, and its end.
pub(crate) trait Watcher: Send + Sync {
    /// A child started: gives the token that the kit cancels at the
    /// child's limit on the system's clock. A child of an earlier image
    /// has no limit, since its record holds none.
    fn started(&self, pid: u32, what: &str, limit: Option<Duration>) -> CancellationToken;
    /// The child's leader ended.
    fn ended(&self, pid: u32);
}

/// The groups that a resident's children hold now, and their count as a
/// watch beside them. Each change of the groups sends their count under
/// the same lock, and only where the count changes, so that the watch
/// moves in the order of the changes, at each start and at each group's
/// end.
pub(crate) struct Groups {
    held: Mutex<BTreeSet<u32>>,
    count: watch::Sender<usize>,
}

impl Default for Groups {
    fn default() -> Groups {
        Groups {
            held: Mutex::default(),
            count: watch::Sender::new(0),
        }
    }
}

impl Groups {
    /// The groups held now, though a thread panicked holding them.
    fn held(&self) -> MutexGuard<'_, BTreeSet<u32>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sends the count of `held`, where it changed.
    fn counted(&self, held: &BTreeSet<u32>) {
        let count = held.len();
        self.count
            .send_if_modified(|was| std::mem::replace(was, count) != count);
    }

    /// Holds the group `pid`, as its child starts or is owned again.
    pub(crate) fn hold(&self, pid: u32) {
        let mut held = self.held();
        held.insert(pid);
        self.counted(&held);
    }

    /// Lets the group `pid` go, once it has ended.
    pub(crate) fn let_go(&self, pid: u32) {
        let mut held = self.held();
        held.remove(&pid);
        self.counted(&held);
    }

    /// The count of the groups held, as a watch.
    pub(crate) fn count(&self) -> watch::Receiver<usize> {
        self.count.subscribe()
    }
}

/// Whether a child takes a place under the tool's limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// It waits for a place and takes it, as each child of the tool does.
    Counted,
    /// It runs beside the limit, as the read of the host's key does.
    Beside,
}

/// A resident's children: the folder of their records, its owner, the
/// tool's limit on them, the tasks that own them, and the groups held now.
#[derive(Clone)]
pub struct Children(Arc<Inner>);

struct Inner {
    folder: PathBuf,
    open: Arc<OwnedFd>,
    owner: Owner,
    tasks: Tasks,
    permits: Arc<Semaphore>,
    handle: Handle,
    groups: Groups,
    watcher: Option<Arc<dyn Watcher>>,
}

impl fmt::Debug for Children {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Children")
            .field("folder", &self.0.folder)
            .field("owner", &self.0.owner)
            .finish_non_exhaustive()
    }
}

/// The folder `folder`, the `children/` of a state folder, made where it
/// is not, and open. The state folder is never made: where it is gone, as
/// a kit's is at its end, no child starts.
fn open_folder(folder: &Path) -> io::Result<Arc<OwnedFd>> {
    match std::fs::create_dir(folder) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let open = open(
        folder,
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC,
        Mode::empty(),
    )?;
    Ok(Arc::new(open))
}

/// Whether the leader `pid` is reaped: by this wait, or by another, where
/// it is not this process's child.
fn reaped(pid: u32) -> bool {
    !matches!(
        waitpid(Pid::from_raw(pid as i32), Some(WaitPidFlag::WNOHANG)),
        Ok(WaitStatus::StillAlive)
    )
}

/// Kills the group of `pid` with no grace, reaping its leader where it is
/// this process's child, and waits for the group to go, no longer than
/// weir-bounded's wait after a kill.
pub(crate) fn kill_recorded(pid: u32) {
    end_group(pid as i32, Duration::ZERO, &mut || reaped(pid));
}

/// The records in `folder` with their pids, each that reads.
pub(crate) fn records(folder: &Path) -> Vec<(u32, Result<Record, record::Unread>)> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let pid = entry.file_name().to_str()?.parse::<u32>().ok()?;
            Some((pid, record::read(&entry.path())))
        })
        .collect()
}

/// The sweep, before the first child: kills each live leftover group of an
/// owner that ended and removes its record, removes with no signal each
/// record of a pid given to another, leaves each record of an owner that
/// runs, and gives each child of this owner that still runs. Reaps and
/// removes each child of this owner that has ended. A record of this owner
/// whose pid is no child of this process, such as a child that a process
/// with no runtime started on the owner's behalf, is left where its leader
/// runs as recorded, since that process owns it, and removed with no
/// signal where it does not. A record whose owner or leader the system does
/// not answer for is left with its group, for the next sweep to read again.
/// A record that does not read is left as it is: it may be of another
/// major, which this sweep cannot judge.
pub(crate) fn sweep(folder: &Path, me: Owner, processes: &dyn Processes) -> Vec<u32> {
    let mut again = Vec::new();
    for (pid, record) in records(folder) {
        let Ok(record) = record else {
            continue;
        };
        let file = folder.join(pid.to_string());
        match sweep::fate(pid, &record, me, processes) {
            Fate::Kill => {
                kill_recorded(pid);
                let _ = std::fs::remove_file(&file);
            }
            Fate::Remove => {
                let _ = std::fs::remove_file(&file);
            }
            Fate::Leave => {}
            Fate::Wait => match waitpid(Pid::from_raw(pid as i32), Some(WaitPidFlag::WNOHANG)) {
                Ok(WaitStatus::StillAlive) => again.push(pid),
                Ok(_) => {
                    end_group(pid as i32, Duration::ZERO, &mut || true);
                    let _ = std::fs::remove_file(&file);
                }
                Err(_) => {
                    if sweep::of_another_parent(pid, &record, processes) == Fate::Remove {
                        let _ = std::fs::remove_file(&file);
                    }
                }
            },
        }
    }
    again
}

impl Children {
    /// The children of the resident whose state folder is `state`, under
    /// the stop of `tasks`, at most `limit` at one time. Reads this
    /// process's pid and start time, makes `children/` in the folder, and
    /// runs the sweep before its first child. Runs on the resident's
    /// runtime. The state folder must already stand: it is never made, and
    /// where it is not there, the call fails.
    pub async fn own(state: &Path, tasks: &Tasks, limit: usize) -> io::Result<Children> {
        Children::own_watched(state, tasks, limit, None).await
    }

    /// As [`Children::own`], with a kit's watcher of each child.
    pub(crate) async fn own_watched(
        state: &Path,
        tasks: &Tasks,
        limit: usize,
        watcher: Option<Arc<dyn Watcher>>,
    ) -> io::Result<Children> {
        let folder = state.join(record::FOLDER);
        let open = open_folder(&folder)?;
        let swept = folder.clone();
        let (owner, again) = tokio::task::spawn_blocking(move || {
            let owner = sweep::this(&Running)?;
            let again = sweep(&swept, owner, &Running);
            Ok::<_, io::Error>((owner, again))
        })
        .await
        .map_err(io::Error::other)??;
        let children = Children(Arc::new(Inner {
            folder,
            open,
            owner,
            tasks: tasks.clone(),
            permits: Arc::new(Semaphore::new(limit)),
            handle: Handle::current(),
            groups: Groups::default(),
            watcher,
        }));
        for pid in again {
            let leader = Leader::earlier(pid)?;
            children.own_leader(leader, pid, "a child of an earlier image", Given::default());
        }
        Ok(children)
    }

    /// The folder of the children's records.
    pub fn folder(&self) -> &Path {
        &self.0.folder
    }

    /// The process that owns the children.
    pub fn owner_of(&self) -> Owner {
        self.0.owner
    }

    /// The count of the live children, as a watch: it moves when a child
    /// starts, and when a child's group has ended and its record is gone. A
    /// child of an earlier image that the children own again counts. A
    /// resident's idle check waits on it, such as for no child with
    /// `wait_for`.
    pub fn count(&self) -> watch::Receiver<usize> {
        self.0.groups.count()
    }

    /// The variable [`OWNER`] and its value, for a tool to set on a child
    /// that starts children of its own on the resident's behalf.
    pub fn owner(&self) -> (&'static str, OsString) {
        let mut value = format!("{}:{}:", self.0.owner.pid, self.0.owner.start).into_bytes();
        value.extend_from_slice(self.0.folder.as_os_str().as_encoded_bytes());
        (OWNER, OsString::from_vec(value))
    }

    /// Starts `call` as the leader of a new process group, with its input
    /// where it has one, killed whole where the child drops, with its
    /// record written before its exec, and held by an owner task on the
    /// resident's tracker. Waits for a place under the tool's limit, and
    /// that wait counts inside the call's own limit: where the limit passes
    /// first, the start fails with [`io::ErrorKind::TimedOut`], naming the
    /// child's word and the limit, and starts no process. Fails, saying the
    /// resident stops, after the stop, and naming the folder where the
    /// child did not start.
    pub async fn start(&self, call: Call) -> io::Result<Child> {
        let (what, limit) = (call.what.clone(), call.limit);
        // The halt is this start's own and never set, so only the limit
        // stops the wait: a caller ends the wait by dropping the start.
        self.begin(call, &Halt::default(), Place::Counted)
            .await?
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                    "the child `{what}` did not start: it found no place within its limit of {}",
                    span(limit)
                ),
                )
            })
    }

    /// Starts `call` as [`Children::start`] says, or gives what stopped its
    /// wait for a place, its limit or `halt`. The start holds the resident's tracker from before
    /// it reads the stop, so that a stop that finds no task waits for the
    /// child that starts meanwhile.
    async fn begin(
        &self,
        call: Call,
        halt: &Halt,
        place: Place,
    ) -> io::Result<Result<Child, Stopped>> {
        let until = Instant::now().checked_add(call.limit);
        let inner = &self.0;
        let what = call.what.clone();
        let stops = || {
            io::Error::other(format!(
                "the child `{what}` did not start: its resident stops"
            ))
        };
        let holding = inner.tasks.hold();
        let token = inner.tasks.token();
        if token.is_cancelled() {
            return Err(stops());
        }
        let permit = match place {
            Place::Beside => None,
            Place::Counted => tokio::select! {
                biased;
                () = token.cancelled() => return Err(stops()),
                () = halt.wait() => return Ok(Err(Stopped::Halted)),
                () = owner::until(until) => return Ok(Err(Stopped::AtLimit)),
                permit = inner.permits.clone().acquire_owned() => Some(permit.map_err(|_| stops())?),
            },
        };
        let grace = call.grace();
        let Call {
            mut command,
            limit,
            input,
            ..
        } = call;
        if let Some(input) = input {
            given(&mut command, &input).map_err(|error| unstarted(&what, &inner.folder, error))?;
        }
        let recorder = Recorder::new(inner.open.clone(), record::bytes(inner.owner, &what));
        let mut wrapped = CommandWrap::from(tokio::process::Command::from(command));
        wrapped
            .wrap(ProcessGroup::leader())
            .wrap(KillOnDrop)
            .wrap(recorder);
        let mut child = wrapped
            .spawn()
            .map_err(|error| unstarted(&what, &inner.folder, error))?;
        let pid = child
            .id()
            .ok_or_else(|| io::Error::other(format!("the child `{what}` ended unseen")))?;
        let (stdin, stdout, stderr) = (
            child.stdin().take(),
            child.stdout().take(),
            child.stderr().take(),
        );
        let end = CancellationToken::new();
        let halted = CancellationToken::new();
        let dropped = CancellationToken::new();
        let (exit, exited) = oneshot::channel();
        self.own_leader(
            Leader::Started(child),
            pid,
            &what,
            Given {
                limit: Some(limit),
                until,
                grace,
                end: end.clone(),
                halted: halted.clone(),
                dropped: dropped.clone(),
                permit,
                exit: Some(exit),
            },
        );
        drop(holding);
        Ok(Ok(Child {
            pid,
            what,
            stdin,
            stdout,
            stderr,
            end,
            halted,
            _dropped: dropped.drop_guard(),
            exit: exited,
            answer: None,
        }))
    }

    /// Holds `leader`, the leader of the group `pid`, with an owner task on
    /// the resident's tracker. The guard of its group is held from here, so
    /// that a task that drops, even before its first poll, kills the group.
    fn own_leader(&self, leader: Leader, pid: u32, what: &str, given: Given) {
        let held = Held::new(leader, pid);
        self.0.groups.hold(pid);
        let at_limit = self
            .0
            .watcher
            .as_ref()
            .map(|watcher| watcher.started(pid, what, given.limit))
            .unwrap_or_default();
        let owned = Owned {
            children: self.clone(),
            pid,
            grace: given.grace,
            until: given.until,
            at_limit,
            end: given.end,
            halted: given.halted,
            dropped: given.dropped,
            permit: given.permit,
            exit: given.exit,
        };
        self.0
            .tasks
            .spawn(move |stop| owner::own(held, owned, stop));
    }

    /// Tells the kit, where there is one, that the leader `pid` ended.
    fn ended(&self, pid: u32) {
        if let Some(watcher) = &self.0.watcher {
            watcher.ended(pid);
        }
    }

    /// Removes the record of `pid`, whose group has ended.
    fn forget(&self, pid: u32) {
        let _ = std::fs::remove_file(self.0.folder.join(pid.to_string()));
        self.0.groups.let_go(pid);
    }

    /// Kills each group that the children hold now, with no grace. The kit
    /// alone calls it, so a crate that takes weir-resident without the kit
    /// builds it with no code that nothing calls.
    #[cfg(feature = "kit")]
    pub(crate) fn kill_all(&self) {
        use nix::sys::signal::{killpg, Signal};
        for pid in self.0.groups.held().iter() {
            let _ = killpg(Pid::from_raw(*pid as i32), Signal::SIGKILL);
        }
    }

    /// Runs `call` to its end, its limit or its caller's `halt`, whichever
    /// comes first: its input from an unnamed temporary file, and its
    /// output and its errors written to two more, as weir-bounded writes
    /// them, and read once its group has ended. A process that left the
    /// group and keeps a copy of either holds a file, never the call.
    ///
    /// The limit and the halt cover the wait for a place too. Where one of
    /// them comes before the child has started, as where the halt was set
    /// before the call, no process runs, and the answer has no exit. Once
    /// the child runs, it is ended with its grace
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    pub async fn output(&self, mut call: Call, halt: &Halt) -> io::Result<Ended> {
        if halt.halted() {
            return Ok(unrun(Stopped::Halted));
        }
        let what = call.what.clone();
        let unmade = |error| unstarted(&what, &self.0.folder, error);
        let (mut out, mut err) = (
            tempfile::tempfile().map_err(unmade)?,
            tempfile::tempfile().map_err(unmade)?,
        );
        let (out_given, err_given) = (
            out.try_clone().map_err(unmade)?,
            err.try_clone().map_err(unmade)?,
        );
        if call.input.is_none() {
            call.command.stdin(Stdio::null());
        }
        call.command
            .stdout(Stdio::from(out_given))
            .stderr(Stdio::from(err_given));
        let kept = call.kept();
        let mut child = match self.begin(call, halt, Place::Counted).await? {
            Ok(child) => child,
            Err(stopped) => return Ok(unrun(stopped)),
        };
        let exit = child.wait_or_halt(halt).await?;
        let (stdout, stdout_cut) = taken(&mut out, kept)?;
        let (stderr, stderr_cut) = taken(&mut err, kept)?;
        Ok(Ended {
            status: Some(exit.status),
            stopped: exit.stopped,
            stdout,
            stderr,
            stdout_cut,
            stderr_cut,
        })
    }
}

/// What an owner task is given beside its leader: the call's limit, when
/// that limit passes, and its grace, the handles of its [`Child`], its permit, and where its exit
/// goes. A child of an earlier image has none of the handles, no permit
/// and no limit, since its record holds none: the stop ends it.
struct Given {
    limit: Option<Duration>,
    until: Option<Instant>,
    grace: Duration,
    end: CancellationToken,
    halted: CancellationToken,
    dropped: CancellationToken,
    permit: Option<OwnedSemaphorePermit>,
    exit: Option<oneshot::Sender<io::Result<Exit>>>,
}

impl Default for Given {
    fn default() -> Given {
        Given {
            limit: None,
            until: None,
            grace: GRACE,
            end: CancellationToken::new(),
            halted: CancellationToken::new(),
            dropped: CancellationToken::new(),
            permit: None,
            exit: None,
        }
    }
}

impl Run for Children {
    /// Gives `call` to an owner task on the resident's edge, and waits for
    /// its answer. Runs on the blocking pool, or on a thread with no
    /// runtime, never on the runtime's own threads.
    fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
        let (answer, answered) = oneshot::channel();
        let (children, halt) = (self.clone(), halt.clone());
        let _entered = self.0.handle.enter();
        self.0.tasks.spawn(move |_| async move {
            let _ = answer.send(children.output(call, &halt).await);
        });
        answered.blocking_recv().unwrap_or_else(|_| {
            Err(io::Error::other(
                "the resident stopped before the call answered",
            ))
        })
    }
}

/// A child that runs on the resident's edge: its pid, its word, its pipes,
/// and the handles of its owner task. Dropped, its whole group is killed at
/// once.
#[derive(Debug)]
pub struct Child {
    pid: u32,
    what: String,
    stdin: Option<ChildStdin>,
    stdout: Option<ChildStdout>,
    stderr: Option<ChildStderr>,
    end: CancellationToken,
    halted: CancellationToken,
    _dropped: DropGuard,
    exit: oneshot::Receiver<io::Result<Exit>>,
    answer: Option<Result<Exit, (io::ErrorKind, String)>>,
}

impl Child {
    /// The leader's pid, its group's id.
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// The word for what the child is.
    pub fn what(&self) -> &str {
        &self.what
    }

    /// The child's standard input, where it is piped and not yet taken.
    pub fn stdin(&mut self) -> Option<ChildStdin> {
        self.stdin.take()
    }

    /// The child's standard output, where it is piped and not yet taken.
    pub fn stdout(&mut self) -> Option<ChildStdout> {
        self.stdout.take()
    }

    /// The child's standard error, where it is piped and not yet taken.
    pub fn stderr(&mut self) -> Option<ChildStderr> {
        self.stderr.take()
    }

    /// Waits for the child's end: its leader reaped, what is left of its
    /// group killed and its record gone.
    pub async fn wait(&mut self) -> io::Result<Exit> {
        if self.answer.is_none() {
            let answer = (&mut self.exit).await.unwrap_or_else(|_| {
                Err(io::Error::other(format!(
                    "the owner of the child `{}` ended with no answer",
                    self.what
                )))
            });
            self.answer = Some(answer.map_err(|error| (error.kind(), error.to_string())));
        }
        match self.answer.as_ref() {
            Some(Ok(exit)) => Ok(*exit),
            Some(Err((kind, words))) => Err(io::Error::new(*kind, words.clone())),
            None => unreachable!("the answer is kept above"),
        }
    }

    /// Waits for the child's end as [`Child::wait`] does, or for `halt`,
    /// at which the child is ended with its grace and said halted.
    async fn wait_or_halt(&mut self, halt: &Halt) -> io::Result<Exit> {
        tokio::select! {
            biased;
            exit = self.wait() => return exit,
            () = halt.wait() => {}
        }
        self.halted.cancel();
        self.wait().await
    }

    /// Ends the child: `SIGTERM` to its group, its grace on tokio's clock,
    /// then `SIGKILL` and at most weir-bounded's `KILLED_FOR` more, and
    /// gives its exit.
    pub async fn end(&mut self) -> io::Result<Exit> {
        self.end.cancel();
        self.wait().await
    }
}
