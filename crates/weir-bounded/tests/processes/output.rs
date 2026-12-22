//! A command run to its limit in a process group of its own, and a group
//! ended, asked first and then killed
//! (no-crate-keeps-state-or-outlives-its-call,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). Each command
//! is `sh`, `sleep` or `cat`, and reaches no network. A limit of 300 ms
//! counts once the command has written a file to say it has begun, never
//! from a fixed time (a-test-halts-a-call-only-once-the-call-has-begun).

use std::io::{Seek as _, SeekFrom, Write as _};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use weir_bounded::{
    end_group, output, output_given, output_kept, Count, Ended, Halt, Stopped, GRACE,
};

use crate::begun::{counted_once, written};

#[test]
fn a_group_already_gone_is_left_alone() {
    let mut child = Command::new("sh")
        .args(["-c", "exit 0"])
        .stdin(Stdio::null())
        .process_group(0)
        .spawn()
        .expect("sh starts");
    child.wait().expect("sh is waited on");
    let started = Instant::now();
    end_group(child.id() as i32, Duration::from_secs(10), &mut || true);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "end_group took {:?}",
        started.elapsed()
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

/// `script` run by `sh` to a limit of 300 ms with `grace`, given a file of
/// the test's as `$0`, its limit counted from when the script has written
/// that file; gives how it ended, how long it took, and the file.
fn limited_once_written(
    script: &str,
    grace: Duration,
) -> (Ended, Duration, tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("begun");
    let mut command = sh(script);
    command.arg(&file);
    let started = Instant::now();
    let ended = counted_once(
        || written(&file),
        |count: &Count| {
            output_given(
                &mut command,
                None,
                Some(Duration::from_millis(300)),
                grace,
                u64::MAX,
                &Halt::default(),
                count,
                |_| {},
            )
            .expect("sh runs")
        },
    );
    (ended, started.elapsed(), folder, file)
}

#[test]
fn a_process_that_never_ends_is_ended_with_its_group() {
    let (ended, took, _folder, pid_file) = limited_once_written(
        "echo begun; echo said >&2; sleep 60 & echo $! > \"$0\"; sleep 60",
        GRACE,
    );
    assert!(took < Duration::from_secs(5), "took {took:?}");
    assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
    assert_eq!(ended.stdout, b"begun\n");
    assert_eq!(ended.stderr, b"said\n");
    let pid: libc::pid_t = std::fs::read_to_string(&pid_file)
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
fn a_process_asked_to_end_says_so_in_its_grace() {
    let (ended, _took, _folder, _file) = limited_once_written(
        "trap 'echo asked; exit 0' TERM; echo trapped > \"$0\"; sleep 60 & wait",
        GRACE,
    );
    assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
    assert_eq!(ended.stdout, b"asked\n");
}

#[test]
fn a_process_that_will_not_end_is_killed() {
    let (ended, took, _folder, _file) = limited_once_written(
        "trap '' TERM; echo trapped > \"$0\"; while :; do :; done",
        GRACE,
    );
    assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
    assert!(took >= GRACE, "took {took:?}, less than the grace");
    assert!(took < Duration::from_secs(5), "took {took:?}");
}

#[test]
fn a_child_that_outlives_its_leader_is_ended_at_the_limit() {
    let (ended, _took, _folder, _file) = limited_once_written(
        "sleep 60 >/dev/null 2>&1 & echo $!; echo $! > \"$0\"; exit 0",
        GRACE,
    );
    assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
    assert_eq!(ended.status.and_then(|status| status.code()), Some(0));
    let pid: libc::pid_t = String::from_utf8_lossy(&ended.stdout)
        .trim()
        .parse()
        .expect("the background sleep's id");
    assert!(
        gone_within_a_second(pid),
        "the background sleep {pid} is left"
    );
}

#[test]
fn a_process_that_ends_gives_its_exit_and_all_it_printed() {
    let ended = output(
        &mut sh("echo out; echo err >&2; exit 3"),
        Duration::from_secs(10),
        &Halt::default(),
    )
    .expect("sh runs");
    assert_eq!(ended.stopped, None, "{ended:?}");
    assert_eq!(ended.status.and_then(|status| status.code()), Some(3));
    assert_eq!(ended.stdout, b"out\n");
    assert_eq!(ended.stderr, b"err\n");
    assert!(!ended.stdout_cut && !ended.stderr_cut, "{ended:?}");
}

#[test]
fn the_input_the_caller_sets_is_read() {
    let mut input = tempfile::tempfile().expect("a temporary file");
    input.write_all(b"asked").expect("the input written");
    input.seek(SeekFrom::Start(0)).expect("the input rewound");
    let ended = output(
        Command::new("cat").stdin(Stdio::from(input)),
        Duration::from_secs(10),
        &Halt::default(),
    )
    .expect("cat runs");
    assert_eq!(ended.stopped, None, "{ended:?}");
    assert_eq!(ended.stdout, b"asked");
}

#[test]
fn what_passes_the_kept_part_is_said_cut() {
    let ended = output_kept(
        &mut sh("printf 'whole\\npart' >&2; printf 'out'"),
        Duration::from_secs(10),
        8,
        &Halt::default(),
    )
    .expect("sh runs");
    assert_eq!(ended.stopped, None, "{ended:?}");
    assert_eq!(ended.stderr, b"whole\npa");
    assert!(ended.stderr_cut);
    assert_eq!(ended.stdout, b"out");
    assert!(!ended.stdout_cut);
}

#[test]
fn a_given_input_is_read_and_the_leader_is_named() {
    let mut leader = None;
    let ended = output_given(
        &mut Command::new("cat"),
        Some(b"given"),
        None,
        GRACE,
        u64::MAX,
        &Halt::default(),
        &Count::default(),
        |pid| leader = Some(pid),
    )
    .expect("cat runs");
    assert_eq!(ended.stopped, None, "{ended:?}");
    assert_eq!(ended.stdout, b"given");
    let leader = leader.expect("the leader is named") as libc::pid_t;
    assert!(gone_within_a_second(leader), "the leader {leader} is left");
}

#[test]
fn a_group_is_given_the_grace_its_caller_gives() {
    let grace = GRACE * 5;
    let (ended, _took, _folder, _file) = limited_once_written(
        "trap 'sleep 2.5; echo graced; exit 0' TERM; echo trapped > \"$0\"; sleep 60 & wait",
        grace,
    );
    assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
    assert_eq!(ended.stdout, b"graced\n");
    assert_eq!(ended.status.and_then(|status| status.code()), Some(0));
}

#[test]
fn a_limit_counted_once_the_call_has_begun() {
    // The command begins after more than its limit: the limit counts from
    // then, not from the try's start.
    let (ended, took, _folder, file) =
        limited_once_written("sleep 1; echo begun > \"$0\"; sleep 60", GRACE);
    assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
    assert!(written(&file), "the command never began");
    assert!(
        took >= Duration::from_millis(1300),
        "stopped {took:?} after the try's start, before its limit from the call's beginning"
    );
}
