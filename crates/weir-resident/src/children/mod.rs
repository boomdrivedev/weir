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
//! no runtime, and the kit's scripted fake.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use nix::fcntl::{open, OFlag};
use nix::sys::signal::{killpg, Signal};
use nix::sys::stat::Mode;
use nix::sys::wait::{waitpid, WaitPidFlag, WaitStatus};
use nix::unistd::Pid;
use process_wrap::tokio::{CommandWrap, KillOnDrop, ProcessGroup};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::{ChildStderr, ChildStdin, ChildStdout};
use tokio::runtime::Handle;
use tokio::sync::{oneshot, Semaphore};
use tokio_util::sync::{CancellationToken, DropGuard};
use weir_bounded::{end_group, GRACE};

use crate::tasks::Tasks;

mod direct;
mod owner;
pub mod record;
pub(crate) mod sweep;

pub use direct::{Direct, DirectChild};
pub use record::{Owner, Record};
pub use weir_bounded::{Ended, Stopped};

use owner::{Leader, Owned};
use record::Recorder;
use sweep::{Fate, Running};

/// The variable that names a child's owner to a process that starts
/// children on the owner's behalf: `<pid>:<start>:<folder>`, the owner's
/// pid, its start time and the folder of its children's records.
pub const OWNER: &str = "WEIR_RESIDENT_OWNER";

/// How long an owner waits for a leader after it kills the leader's group.
pub const KILLED_FOR: Duration = Duration::from_secs(5);

/// A call that starts one process: its command, the word for what the
/// child is, its input, its limit and its grace.
pub struct Call {
    command: Command,
    what: String,
    input: Option<Vec<u8>>,
    limit: Option<Duration>,
    grace: Option<Duration>,
}

impl fmt::Debug for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Call")
            .field("what", &self.what)
            .field("command", &self.command)
            .field("limit", &self.limit)
            .field("grace", &self.grace)
            .finish_non_exhaustive()
    }
}

impl Call {
    /// The call of `command`, a child that the tool calls `what`.
    pub fn new(what: &str, command: Command) -> Call {
        Call {
            command,
            what: what.to_string(),
            input: None,
            limit: None,
            grace: None,
        }
    }

    /// The call with `input` written on the child's standard input.
    pub fn with_input(mut self, input: impl Into<Vec<u8>>) -> Call {
        self.input = Some(input.into());
        self
    }

    /// The call with its own limit: past it, the child is ended.
    pub fn with_limit(mut self, limit: Duration) -> Call {
        self.limit = Some(limit);
        self
    }

    /// The call with its own grace between `SIGTERM` and `SIGKILL`.
    pub fn with_grace(mut self, grace: Duration) -> Call {
        self.grace = Some(grace);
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

    /// The call's own limit, where it has one.
    pub fn limit(&self) -> Option<Duration> {
        self.limit
    }

    /// The call's grace: its own, else weir-bounded's [`GRACE`].
    pub fn grace(&self) -> Duration {
        self.grace.unwrap_or(GRACE)
    }
}

/// How a child ended: its leader's exit, and what stopped it, where
/// anything did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exit {
    /// The leader's exit.
    pub status: ExitStatus,
    /// What ended the child before it ended by itself: its limit, or its
    /// resident's stop.
    pub stopped: Option<Stopped>,
}

/// The seam through which a tool's code runs a program to its end:
/// synchronous, so that a core call on the blocking pool can take it.
pub trait Run: Send + Sync {
    /// Runs `call` to its end, with its input, and gives its exit, its
    /// output and its errors.
    fn output(&self, call: Call) -> io::Result<Ended>;
}

/// What a kit is told of each real child that it holds: its start, with
/// its word and its call's limit, and its end.
pub(crate) trait Watcher: Send + Sync {
    /// A child started: gives the token that the kit cancels at the
    /// child's limit on the system's clock.
    fn started(&self, pid: u32, what: &str, limit: Option<Duration>) -> CancellationToken;
    /// The child's leader ended.
    fn ended(&self, pid: u32);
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
    live: Mutex<BTreeSet<u32>>,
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

/// The groups held now, though a thread panicked holding them.
fn live(inner: &Inner) -> MutexGuard<'_, BTreeSet<u32>> {
    inner.live.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The folder `folder`, made where it is not, and open.
fn open_folder(folder: &Path) -> io::Result<Arc<OwnedFd>> {
    std::fs::create_dir_all(folder)?;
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
/// removes each child of this owner that has ended.
fn sweep(folder: &Path, me: Owner) -> Vec<u32> {
    let mut again = Vec::new();
    for (pid, record) in records(folder) {
        let Ok(record) = record else {
            continue;
        };
        let file = folder.join(pid.to_string());
        match sweep::fate(pid, &record, me, &Running) {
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
                Err(_) => {}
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
    /// runtime.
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
            let again = sweep(&swept, owner);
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
            live: Mutex::default(),
            watcher,
        }));
        for pid in again {
            let leader = Leader::earlier(pid)?;
            children.own_leader(
                leader,
                pid,
                "a child of an earlier image",
                None,
                GRACE,
                None,
                None,
                None,
            );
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

    /// The variable [`OWNER`] and its value, for a tool to set on a child
    /// that starts children of its own on the resident's behalf.
    pub fn owner(&self) -> (&'static str, OsString) {
        let mut value = format!("{}:{}:", self.0.owner.pid, self.0.owner.start).into_bytes();
        value.extend_from_slice(self.0.folder.as_os_str().as_encoded_bytes());
        (OWNER, OsString::from_vec(value))
    }

    /// Starts `call` as the leader of a new process group, killed whole
    /// where the child drops, with its record written before its exec, and
    /// held by an owner task on the resident's tracker. Waits for a place
    /// under the tool's limit. Fails, saying the resident stops, after the
    /// stop, and naming the folder where the child did not start.
    pub async fn start(&self, call: Call) -> io::Result<Child> {
        let inner = &self.0;
        let what = call.what.clone();
        let stops = || {
            io::Error::other(format!(
                "the child `{what}` did not start: its resident stops"
            ))
        };
        let token = inner.tasks.token();
        if token.is_cancelled() {
            return Err(stops());
        }
        let permit = tokio::select! {
            biased;
            () = token.cancelled() => return Err(stops()),
            permit = inner.permits.clone().acquire_owned() => permit.map_err(|_| stops())?,
        };
        let grace = call.grace();
        let Call { command, limit, .. } = call;
        let recorder = Recorder::new(inner.open.clone(), record::bytes(inner.owner, &what));
        let mut wrapped = CommandWrap::from(tokio::process::Command::from(command));
        wrapped
            .wrap(ProcessGroup::leader())
            .wrap(KillOnDrop)
            .wrap(recorder);
        let mut child = wrapped.spawn().map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "the child `{what}` did not start, with its record in {}: {error}",
                    inner.folder.display()
                ),
            )
        })?;
        let pid = child
            .id()
            .ok_or_else(|| io::Error::other(format!("the child `{what}` ended unseen")))?;
        let (stdin, stdout, stderr) = (
            child.stdin().take(),
            child.stdout().take(),
            child.stderr().take(),
        );
        let end = CancellationToken::new();
        let dropped = CancellationToken::new();
        let (exit, exited) = oneshot::channel();
        self.own_leader(
            Leader::Started(child),
            pid,
            &what,
            limit,
            grace,
            Some((end.clone(), dropped.clone())),
            Some(permit),
            Some(exit),
        );
        Ok(Child {
            pid,
            what,
            stdin,
            stdout,
            stderr,
            end,
            _dropped: dropped.drop_guard(),
            exit: exited,
            answer: None,
        })
    }

    /// Holds `leader` with an owner task on the resident's tracker.
    #[allow(clippy::too_many_arguments)]
    fn own_leader(
        &self,
        leader: Leader,
        pid: u32,
        what: &str,
        limit: Option<Duration>,
        grace: Duration,
        handles: Option<(CancellationToken, CancellationToken)>,
        permit: Option<tokio::sync::OwnedSemaphorePermit>,
        exit: Option<oneshot::Sender<io::Result<Exit>>>,
    ) {
        live(&self.0).insert(pid);
        let at_limit = self
            .0
            .watcher
            .as_ref()
            .map(|watcher| watcher.started(pid, what, limit))
            .unwrap_or_default();
        let (end, dropped) = handles.unwrap_or_default();
        let owned = Owned {
            children: self.clone(),
            pid,
            grace,
            limit,
            at_limit,
            end,
            dropped,
            permit,
            exit,
        };
        self.0
            .tasks
            .spawn(move |stop| owner::own(leader, owned, stop));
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
        live(&self.0).remove(&pid);
    }

    /// Kills each group that the children hold now, with no grace.
    pub(crate) fn kill_all(&self) {
        for pid in live(&self.0).iter() {
            let _ = killpg(Pid::from_raw(*pid as i32), Signal::SIGKILL);
        }
    }

    /// Runs `call` to its end: its input written, its output and its
    /// errors read beside the wait, to its limit, where it has one.
    pub async fn output(&self, mut call: Call) -> io::Result<Ended> {
        let input = call.input.take();
        let stdin = if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        };
        call.command
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = self.start(call).await?;
        let (stdin, stdout, stderr) = (child.stdin(), child.stdout(), child.stderr());
        let writing = async move {
            if let (Some(mut stdin), Some(input)) = (stdin, input) {
                let _ = stdin.write_all(&input).await;
            }
        };
        let (_, stdout, stderr, exit) =
            tokio::join!(writing, read_all(stdout), read_all(stderr), child.wait());
        let exit = exit?;
        Ok(Ended {
            status: Some(exit.status),
            stopped: exit.stopped,
            stdout: stdout?,
            stderr: stderr?,
            stdout_cut: false,
            stderr_cut: false,
        })
    }
}

/// All that `pipe` gives until its end, where there is one.
async fn read_all(pipe: Option<impl AsyncRead + Unpin>) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    if let Some(mut pipe) = pipe {
        pipe.read_to_end(&mut bytes).await?;
    }
    Ok(bytes)
}

impl Run for Children {
    /// Gives `call` to an owner task on the resident's edge, and waits for
    /// its answer. Runs on the blocking pool, or on a thread with no
    /// runtime, never on the runtime's own threads.
    fn output(&self, call: Call) -> io::Result<Ended> {
        let (answer, answered) = oneshot::channel();
        let children = self.clone();
        let _entered = self.0.handle.enter();
        self.0.tasks.spawn(move |_| async move {
            let _ = answer.send(children.output(call).await);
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

    /// Ends the child: `SIGTERM` to its group, its grace on tokio's clock,
    /// then `SIGKILL` and at most [`KILLED_FOR`] more, and gives its exit.
    pub async fn end(&mut self) -> io::Result<Exit> {
        self.end.cancel();
        self.wait().await
    }
}
