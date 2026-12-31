//! What the contract tests share: a child of `sh`, its first lines,
//! whether a process still runs, the pause between two looks, and the
//! wait for a process's end and for a file to come and to go.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System};
use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::ChildStdout;
use weir_resident::children::{Call, Child, Children, Owner};
use weir_resident::kit::{self, Setup};

/// The pause between two looks at what a test waits for.
pub const LOOK: Duration = Duration::from_millis(10);

/// The call of `sh -c script`, a child that the tool calls `what`, its
/// output piped, with the limit [`kit::LIMIT`].
pub fn sh(what: &str, script: &str) -> Call {
    let mut command = Command::new("sh");
    command.args(["-c", script]).stdout(Stdio::piped());
    Call::new(what, command, kit::LIMIT)
}

/// The setup of a kit whose children run one at a time.
pub fn one_child() -> Setup {
    Setup {
        children: 1,
        ..Setup::default()
    }
}

/// A child that takes a place of the tool's limit, begun, and runs until
/// it is ended.
pub async fn holder(children: &Children) -> Child {
    let mut child = children
        .start(sh("holder", "echo ready; exec sleep 600"))
        .await
        .unwrap();
    assert_eq!(line(&mut lines(&mut child)).await, "ready");
    child
}

/// The records that the folder `folder` of a tool's children holds.
pub fn records(folder: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect()
}

/// The lines of the child's output.
pub fn lines(child: &mut Child) -> Lines<BufReader<ChildStdout>> {
    BufReader::new(child.stdout().expect("the child's output is piped")).lines()
}

/// The next line of the child's output.
pub async fn line(lines: &mut Lines<BufReader<ChildStdout>>) -> String {
    lines
        .next_line()
        .await
        .expect("the child's output reads")
        .expect("the child printed a line")
}

/// Whether the process `pid` runs: it is there, and not ended and waiting
/// to be reaped.
pub fn runs(pid: u32) -> bool {
    let pid = Pid::from_u32(pid);
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    system
        .process(pid)
        .is_some_and(|process| process.status() != ProcessStatus::Zombie)
}

/// The parent of the process `pid`, where it runs.
pub fn parent(pid: u32) -> Option<u32> {
    let pid = Pid::from_u32(pid);
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    Some(system.process(pid)?.parent()?.as_u32())
}

/// Pauses, in a kit's test, between two looks: on the blocking pool, so
/// that the kit's runtime runs on and its paused clock stands still.
pub async fn pause() {
    tokio::task::spawn_blocking(|| std::thread::sleep(LOOK))
        .await
        .expect("the pause");
}

/// Waits, in a kit's test, until the process `pid` no longer runs: a
/// group killed with `SIGKILL` ends once the system has run the kill. The
/// test's limit bounds the wait.
pub async fn ends(pid: u32) {
    while runs(pid) {
        pause().await;
    }
}

/// Whether the process `pid` ends, waited for outside a kit, no longer than
/// a kit's [`kit::LIMIT`] on the system's clock.
pub fn ended(pid: u32) -> bool {
    let until = Instant::now() + kit::LIMIT;
    while runs(pid) {
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(LOOK);
    }
    true
}

/// Whether the file `file` is there, waited for outside a kit, no longer
/// than a kit's [`kit::LIMIT`] on the system's clock.
pub fn appears(file: &Path) -> bool {
    let until = Instant::now() + kit::LIMIT;
    while !file.exists() {
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(LOOK);
    }
    true
}

/// Whether the file `file` is gone, waited for outside a kit, no longer
/// than a kit's [`kit::LIMIT`] on the system's clock.
pub fn goes(file: &Path) -> bool {
    let until = Instant::now() + kit::LIMIT;
    while file.exists() {
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(LOOK);
    }
    true
}

/// This process, as a child's record names its owner.
pub fn this() -> Owner {
    let pid = std::process::id();
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[Pid::from_u32(pid)]),
        true,
        ProcessRefreshKind::nothing(),
    );
    let start = system
        .process(Pid::from_u32(pid))
        .expect("this process")
        .start_time();
    Owner { pid, start }
}
