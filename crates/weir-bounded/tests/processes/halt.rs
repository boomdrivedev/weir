//! A caller's halt: one flag its clones share, awaited on a runtime of one
//! thread, and a command ended at the first of its limit and its halt
//! (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
//! no-crate-keeps-state-or-outlives-its-call,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
//! a-halt-can-be-awaited-on-tokios-notify). Each command
//! is `sh`, and reaches no network. A halt
//! set mid-call is set from a thread the test makes, never the crate.

use std::future::Future;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use weir_bounded::{output, Halt, Stopped};

#[test]
fn a_halt_is_one_flag_its_clones_share() {
    let first = Halt::default();
    let clone = first.clone();
    assert!(!first.halted(), "a halt made is set");
    clone.halt();
    clone.halt();
    let second = Halt::default();
    assert!(first.halted(), "the clone's halt did not reach the first");
    assert!(!second.halted(), "a second halt is set");
    assert_eq!(first, clone);
    assert_ne!(first, second);
}

#[tokio::test(flavor = "current_thread")]
async fn a_wait_on_a_halt_set_later() {
    let halt = Halt::default();
    let setter = halt.clone();
    let begun = Instant::now();
    let thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        setter.halt();
        Instant::now()
    });
    tokio::time::timeout(Duration::from_secs(5), halt.wait())
        .await
        .expect("the wait never returned");
    let returned = Instant::now();
    let set = thread.join().expect("the setter's thread");
    assert!(set >= begun + Duration::from_millis(200), "set too soon");
    assert!(
        returned.saturating_duration_since(set) < Duration::from_secs(1),
        "the wait returned {:?} after the set",
        returned.saturating_duration_since(set)
    );
    assert!(halt.halted());
}

#[tokio::test(flavor = "current_thread")]
async fn a_wait_on_a_halt_already_set() {
    let halt = Halt::default();
    halt.halt();
    let mut wait = std::pin::pin!(halt.wait());
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    assert!(
        wait.as_mut().poll(&mut context).is_ready(),
        "the wait on a set halt did not return at once"
    );
}

/// Whether the process `pid` is gone within a second: `kill(pid, 0)`
/// failing with `ESRCH`.
fn gone_within_a_second(pid: libc::pid_t) -> bool {
    let until = Instant::now() + Duration::from_secs(1);
    loop {
        // SAFETY: kill reads its two integer arguments and touches no
        // memory of this process; signal 0 sends nothing and only asks.
        let asked = unsafe { libc::kill(pid, 0) };
        if asked != 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn sh(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", script]).stdin(Stdio::null());
    command
}

/// `command` run to `limit`, its halt set from a thread of the test's
/// `after` the call begins.
fn halted_after(command: &mut Command, limit: Duration, after: Duration) -> weir_bounded::Ended {
    let halt = Halt::default();
    std::thread::scope(|scope| {
        let setter = halt.clone();
        scope.spawn(move || {
            std::thread::sleep(after);
            setter.halt();
        });
        output(command, limit, &halt).expect("sh runs")
    })
}

#[test]
fn a_halt_ends_a_command_with_its_group() {
    // Halted, and not at its limit or by its own end: the halt ended it.
    let ended = halted_after(
        &mut sh("echo begun; sleep 60 >/dev/null 2>&1 & echo $!; sleep 60"),
        Duration::from_secs(10),
        Duration::from_millis(300),
    );
    assert_eq!(ended.stopped, Some(Stopped::Halted), "{ended:?}");
    let printed = String::from_utf8_lossy(&ended.stdout);
    assert!(printed.starts_with("begun\n"), "{ended:?}");
    let pid: libc::pid_t = printed
        .lines()
        .nth(1)
        .expect("the background sleep's id")
        .trim()
        .parse()
        .expect("a process id");
    assert!(
        gone_within_a_second(pid),
        "the background sleep {pid} is left"
    );
}

#[test]
fn a_command_begun_with_its_halt_set_runs_no_process() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let written = folder.path().join("written");
    let mut command = sh("echo ran > \"$0\"");
    command.arg(&written);
    let halt = Halt::default();
    halt.halt();
    let ended = output(&mut command, Duration::from_secs(10), &halt).expect("nothing runs");
    assert_eq!(ended.stopped, Some(Stopped::Halted), "{ended:?}");
    assert!(ended.status.is_none(), "{ended:?}");
    assert!(
        ended.stdout.is_empty() && ended.stderr.is_empty(),
        "{ended:?}"
    );
    assert!(!ended.stdout_cut && !ended.stderr_cut, "{ended:?}");
    assert!(!written.exists(), "the command ran");
}

#[test]
fn a_halt_after_the_limit_changes_nothing() {
    let ended = halted_after(
        &mut sh("trap '' TERM; while :; do :; done"),
        Duration::from_millis(300),
        Duration::from_secs(1),
    );
    assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
}
