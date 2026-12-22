//! The owner task of each child on the resident's edge: it holds the
//! child's leader, waits on it, ends it, kills what is left of its group,
//! removes its record and gives its exit
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call,
//! workers-end-with-their-owner, nothing-detached).

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::time::Duration;

use nix::errno::Errno;
use nix::sys::signal::{killpg, Signal};
use nix::sys::wait::{waitpid, WaitPidFlag, WaitStatus};
use nix::unistd::Pid;
use process_wrap::tokio::ChildWrapper;
use tokio::signal::unix::{signal, SignalKind};
use tokio::sync::{oneshot, OwnedSemaphorePermit};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use weir_bounded::{span, Stopped, KILLED_FOR};

use super::{Children, Exit};

/// A child's leader, as its owner waits on it.
pub(super) enum Leader {
    /// A child that this image started, through process-wrap.
    Started(Box<dyn ChildWrapper>),
    /// A child of an earlier image of this process, waited on again at
    /// each `SIGCHLD`.
    Earlier {
        /// Its pid.
        pid: Pid,
        /// The stream of `SIGCHLD`, taken before its first wait.
        ended: tokio::signal::unix::Signal,
    },
}

impl Leader {
    /// A child of an earlier image, with the stream of `SIGCHLD` taken
    /// before it is first waited on, so that no end is missed.
    pub(super) fn earlier(pid: u32) -> io::Result<Leader> {
        Ok(Leader::Earlier {
            pid: Pid::from_raw(pid as i32),
            ended: signal(SignalKind::child())?,
        })
    }

    /// Waits for the leader's end and reaps it.
    async fn wait(&mut self) -> io::Result<ExitStatus> {
        match self {
            Leader::Started(child) => child.wait().await,
            Leader::Earlier { pid, ended } => loop {
                match waitpid(*pid, Some(WaitPidFlag::WNOHANG)) {
                    Ok(WaitStatus::Exited(_, code)) => {
                        return Ok(ExitStatus::from_raw((code & 0xff) << 8))
                    }
                    Ok(WaitStatus::Signaled(_, signal, _)) => {
                        return Ok(ExitStatus::from_raw(signal as i32))
                    }
                    Ok(_) => {
                        if ended.recv().await.is_none() {
                            return Err(io::Error::other(
                                "the runtime's signal of a child's end is gone",
                            ));
                        }
                    }
                    Err(Errno::EINTR) => {}
                    Err(error) => return Err(error.into()),
                }
            },
        }
    }
}

/// A child's leader with the guard of its group. Dropped, it sends
/// `SIGKILL` to the whole group, on the edge with no wait, before the
/// leader itself drops: what is left of the group once the leader is
/// waited on, or the whole group where its owner task drops before that,
/// as where a runtime drops its tasks with no stop. process-wrap's tokio
/// form of `KillOnDrop` sets tokio's own kill on drop, which reaches the
/// leader alone (each-worker-starts-through-process-wrap).
pub(super) struct Held {
    leader: Leader,
    pid: u32,
}

impl Held {
    /// The leader of the group `pid`, held.
    pub(super) fn new(leader: Leader, pid: u32) -> Held {
        Held { leader, pid }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        signal_group(self.pid, Signal::SIGKILL);
    }
}

/// What an owner task holds of its child, besides its leader.
pub(super) struct Owned {
    /// The children that the child is one of.
    pub children: Children,
    /// The leader's pid, its group's id.
    pub pid: u32,
    /// How long the child has between `SIGTERM` and `SIGKILL`.
    pub grace: Duration,
    /// When the call's limit passes, on tokio's clock; none for a child of
    /// an earlier image, and for a limit past the clock's end.
    pub until: Option<Instant>,
    /// Cancelled by a kit's watch at the child's limit on the system's
    /// clock.
    pub at_limit: CancellationToken,
    /// Cancelled where the child's owner ends it.
    pub end: CancellationToken,
    /// Cancelled at the halt of the caller of a run to its end.
    pub halted: CancellationToken,
    /// Cancelled where the child's owner drops it.
    pub dropped: CancellationToken,
    /// The child's place under the tool's limit, held until its group has
    /// ended.
    pub permit: Option<OwnedSemaphorePermit>,
    /// Where the child's exit goes.
    pub exit: Option<oneshot::Sender<io::Result<Exit>>>,
}

/// Why the owner stopped waiting for the leader alone.
enum Why {
    /// The leader ended by itself.
    Itself(io::Result<ExitStatus>),
    /// The group is to be killed at once.
    Kill(Option<Stopped>),
    /// The group is to be ended with its grace.
    End(Option<Stopped>),
}

/// Sends `signal` to the group of the leader `pid`, whatever it answers: a
/// group gone meanwhile is what was asked for. A child of a process with no
/// runtime takes it too, so that both forms kill what is left of a group
/// the same way.
pub(super) fn signal_group(pid: u32, signal: Signal) {
    let _ = killpg(Pid::from_raw(pid as i32), signal);
}

/// Sleeps until `at`, or for ever where there is none.
pub(super) async fn until(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at).await,
        None => std::future::pending().await,
    }
}

/// The owner task of one child: waits on its leader until it ends, its
/// owner ends, halts or drops it, the resident stops, or its limit passes;
/// ends the group as each asks; then kills what is left of the group at once,
/// with no pass through the blocking pool, so that a core call that waits
/// on the child's answer there never waits on the pool itself; removes the
/// record, lets the child's permit go and gives the exit.
pub(super) async fn own(mut held: Held, owned: Owned, stop: CancellationToken) {
    let pid = owned.pid;
    let why = tokio::select! {
        biased;
        status = held.leader.wait() => Why::Itself(status),
        () = owned.dropped.cancelled() => Why::Kill(None),
        () = owned.at_limit.cancelled() => Why::Kill(Some(Stopped::AtLimit)),
        () = owned.end.cancelled() => Why::End(None),
        () = owned.halted.cancelled() => Why::End(Some(Stopped::Halted)),
        () = stop.cancelled() => Why::End(Some(Stopped::Halted)),
        () = until(owned.until) => Why::End(Some(Stopped::AtLimit)),
    };
    let (status, stopped) = match why {
        Why::Itself(status) => (status, None),
        Why::Kill(stopped) => {
            signal_group(pid, Signal::SIGKILL);
            (killed(&mut held.leader).await, stopped)
        }
        Why::End(stopped) => {
            signal_group(pid, Signal::SIGTERM);
            let status = match tokio::time::timeout(owned.grace, held.leader.wait()).await {
                Ok(status) => status,
                Err(_) => {
                    signal_group(pid, Signal::SIGKILL);
                    killed(&mut held.leader).await
                }
            };
            (status, stopped)
        }
    };
    drop(held);
    let children = owned.children;
    children.ended(pid);
    children.forget(pid);
    drop(owned.permit);
    if let Some(exit) = owned.exit {
        let _ = exit.send(status.map(|status| Exit { status, stopped }));
    }
}

/// The leader's exit once its group is killed, waited for no longer than
/// [`KILLED_FOR`].
async fn killed(leader: &mut Leader) -> io::Result<ExitStatus> {
    match tokio::time::timeout(KILLED_FOR, leader.wait()).await {
        Ok(status) => status,
        Err(_) => Err(io::Error::other(format!(
            "its leader was still there {} after it was killed",
            span(KILLED_FOR)
        ))),
    }
}
