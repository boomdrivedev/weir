//! What the contract tests share: a child of `sh`, its first lines, and
//! whether a process still runs.

use std::process::{Command, Stdio};

use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System};
use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::ChildStdout;
use weir_resident::children::{Call, Child, Owner};

/// The call of `sh -c script`, a child that the tool calls `what`, its
/// output piped.
pub fn sh(what: &str, script: &str) -> Call {
    let mut command = Command::new("sh");
    command.args(["-c", script]).stdout(Stdio::piped());
    Call::new(what, command)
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
