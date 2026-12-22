//! A resident's children, owned, end the groups left over by an owner that
//! ended, and wait again on the children of an earlier image of their own
//! owner, which count among its live children (resident-children).

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, UNIX_EPOCH};

use nix::sys::signal::{killpg, Signal};
use nix::unistd::Pid;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
use weir_resident::children::record::{self, Owner};
use weir_resident::kit::{self, Setup};

use crate::support::{ends, runs, this};

/// A group that a resident started before this one, `sh` and its `sleep`,
/// `sh` started by this process. Where the test fails before it sees the
/// group end, its drop kills the group.
struct Left {
    leader: u32,
    sleep: u32,
}

impl Left {
    /// The group, seen to end: no drop kills it then, as its leader is
    /// reaped and its pid may be another group's.
    fn ended(self) {
        std::mem::forget(self);
    }
}

impl Drop for Left {
    fn drop(&mut self) {
        let _ = killpg(Pid::from_raw(self.leader as i32), Signal::SIGKILL);
    }
}

/// The group left, as `sh`'s pid and `sleep`'s.
fn group_left() -> Left {
    let mut leader = Command::new("sh")
        .args(["-c", "sleep 600 & echo $!; wait"])
        .stdout(Stdio::piped())
        .process_group(0)
        .spawn()
        .unwrap();
    let mut said = String::new();
    BufReader::new(leader.stdout.take().unwrap())
        .read_line(&mut said)
        .unwrap();
    let left = Left {
        leader: leader.id(),
        sleep: said.trim().parse().unwrap(),
    };
    // Left as a resident that ended leaves its child: the sweep, or the
    // children that wait on it again, reap it.
    std::mem::forget(leader);
    left
}

/// The start time of the process `pid`, as the sweep reads it.
fn started(pid: u32) -> u64 {
    let pid = sysinfo::Pid::from_u32(pid);
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    system.process(pid).expect("the process runs").start_time()
}

/// Writes the record of the child `pid`, owned by `owner`, in `state`, at
/// the child's own start time, as the child writes its record before its
/// exec, so that the sweep takes the child for the record's writer
/// however loaded the host is.
fn recorded(state: &Path, pid: u32, owner: Owner) -> std::path::PathBuf {
    let folder = state.join(record::FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join(pid.to_string());
    std::fs::write(&file, record::bytes(owner, "left")).unwrap();
    File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(started(pid)))
        .unwrap();
    file
}

#[test]
fn a_leftover_group_of_an_ended_owner_is_killed() {
    kit::run(Setup::default(), |kit| async move {
        let left = group_left();
        let (leader, sleep) = (left.leader, left.sleep);
        let mut ended = Command::new("true").spawn().unwrap();
        ended.wait().unwrap();
        let owner = Owner {
            pid: ended.id(),
            start: 1,
        };
        let file = recorded(kit.state(), leader, owner);
        kit.children().await;
        assert!(!file.exists(), "the record is still there");
        ends(leader).await;
        ends(sleep).await;
        left.ended();
    });
}

#[test]
fn a_child_of_an_earlier_image_is_waited_on_again() {
    kit::run(Setup::default(), |kit| async move {
        let left = group_left();
        let (leader, sleep) = (left.leader, left.sleep);
        let file = recorded(kit.state(), leader, this());
        kit.children().await;
        assert!(file.exists(), "the record of a child that runs went");
        assert!(runs(leader), "the child of the earlier image was ended");
        kit.tasks().stop(kit::LIMIT).await.unwrap();
        assert!(!file.exists(), "the record is still there");
        ends(leader).await;
        ends(sleep).await;
        left.ended();
    });
}

#[test]
fn a_child_of_an_earlier_image_counts() {
    kit::run(Setup::default(), |kit| async move {
        let left = group_left();
        let (leader, sleep) = (left.leader, left.sleep);
        recorded(kit.state(), leader, this());
        let count = kit.children().await.count();
        assert_eq!(*count.borrow(), 1);
        kit.tasks().stop(kit::LIMIT).await.unwrap();
        assert_eq!(*count.borrow(), 0);
        ends(leader).await;
        ends(sleep).await;
        left.ended();
    });
}
