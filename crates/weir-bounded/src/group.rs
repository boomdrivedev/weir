//! How a group ends: a process group is asked, given its grace, then
//! killed, and a group of calls in its caller's process is dropped at its
//! limit or its caller's halt
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
//! weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote).

use std::future::{poll_fn, Future};
use std::io;
use std::pin::pin;
use std::task::Poll;
use std::time::{Duration, Instant};

use crate::halt::Halt;
use crate::run::Stopped;

/// How often a group asked to end is looked at within its grace.
const ASKED_LOOK: Duration = Duration::from_millis(50);

/// How often a killed group is looked at.
const KILLED_LOOK: Duration = Duration::from_millis(20);

/// The most a call waits for a group's leader after the group is killed.
pub const KILLED_FOR: Duration = Duration::from_secs(5);

/// Ends the process group `group`: asks it to end, waits up to `grace`
/// for it to go, then kills what is left and waits up to five seconds for
/// it to go. Before each look `reap` is called, which reaps the group's
/// leader, whose parent the caller is, since a leader left a zombie keeps
/// its group there. Returns at once when no process of the group is left.
pub fn end_group(group: i32, grace: Duration, reap: &mut dyn FnMut() -> bool) {
    let mut there = || {
        reap();
        is_there(group)
    };
    if !there() {
        return;
    }
    signal(group, libc::SIGTERM);
    let until = Instant::now() + grace;
    while Instant::now() < until {
        if !there() {
            return;
        }
        std::thread::sleep(ASKED_LOOK);
    }
    signal(group, libc::SIGKILL);
    let until = Instant::now() + KILLED_FOR;
    while there() && Instant::now() < until {
        std::thread::sleep(KILLED_LOOK);
    }
}

/// Whether any process of `group` is left: `killpg(group, 0)` succeeds,
/// or fails with anything but `ESRCH`, as for a process that may not be
/// signalled.
pub(crate) fn is_there(group: i32) -> bool {
    // SAFETY: killpg reads its two integer arguments and touches no memory
    // of this process; signal 0 sends nothing and only asks.
    let asked = unsafe { libc::killpg(group, 0) };
    asked == 0 || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

/// Sends `signal` to every process of `group`, whatever it answers: a
/// group gone meanwhile is what was asked for.
fn signal(group: i32, signal: libc::c_int) {
    // SAFETY: killpg reads its two integer arguments and touches no memory
    // of this process.
    unsafe {
        libc::killpg(group, signal);
    }
}

/// Runs `calls`, a group of calls that its caller makes in its own process,
/// to one limit and one halt, whatever number of calls it holds. `at_limit`
/// returns at the limit: the caller gives the timer, since the crate starts
/// none (a-halt-can-be-awaited-on-tokios-notify). Gives the calls' answer,
/// or what came first and ended them. The halt is read first, then the
/// calls, then the limit, so a group begun with its halt set makes no call
/// (an-in-process-call-to-a-remote-reads-its-halt-before-its-try). Where
/// the halt or the limit ends the group, `calls` is dropped before this
/// returns: the call in flight ends, and no later one begins.
pub async fn grouped<T>(
    calls: impl Future<Output = T>,
    at_limit: impl Future<Output = ()>,
    halt: &Halt,
) -> Result<T, Stopped> {
    let mut halted = pin!(halt.wait());
    let mut calls = pin!(calls);
    let mut at_limit = pin!(at_limit);
    poll_fn(|cx| {
        if halted.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Err(Stopped::Halted));
        }
        if let Poll::Ready(answer) = calls.as_mut().poll(cx) {
            return Poll::Ready(Ok(answer));
        }
        at_limit.as_mut().poll(cx).map(|()| Err(Stopped::AtLimit))
    })
    .await
}
