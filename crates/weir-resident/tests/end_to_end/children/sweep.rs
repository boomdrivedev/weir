//! A resident's children, owned, end the groups left over by an owner that
//! ended, and wait again on the children of an earlier image of their own
//! owner (resident-children).

use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use weir_resident::children::record::{self, Owner};
use weir_resident::kit::{self, Setup};

use crate::support::{runs, this};

/// A group that a resident started before this one, `sh` and its `sleep`,
/// as `sh`'s pid and `sleep`'s, `sh` started by this process.
fn group_left() -> (u32, u32) {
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
    let pids = (leader.id(), said.trim().parse().unwrap());
    // Left as a resident that ended leaves its child: the sweep, or the
    // children that wait on it again, reap it.
    std::mem::forget(leader);
    pids
}

/// Writes the record of the child `pid`, owned by `owner`, in `state`.
fn recorded(state: &Path, pid: u32, owner: Owner) -> std::path::PathBuf {
    let folder = state.join(record::FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join(pid.to_string());
    std::fs::write(&file, record::bytes(owner, "left")).unwrap();
    file
}

#[test]
fn a_leftover_group_of_an_ended_owner_is_killed() {
    kit::run(Setup::default(), |kit| async move {
        let (leader, sleep) = group_left();
        let mut ended = Command::new("true").spawn().unwrap();
        ended.wait().unwrap();
        let owner = Owner {
            pid: ended.id(),
            start: 1,
        };
        let file = recorded(kit.state(), leader, owner);
        kit.children().await;
        assert!(!file.exists(), "the record is still there");
        assert!(!runs(leader), "the leftover leader runs on");
        assert!(!runs(sleep), "the leftover's sleep runs on");
    });
}

#[test]
fn a_child_of_an_earlier_image_is_waited_on_again() {
    kit::run(Setup::default(), |kit| async move {
        let (leader, sleep) = group_left();
        let file = recorded(kit.state(), leader, this());
        kit.children().await;
        assert!(file.exists(), "the record of a child that runs went");
        assert!(runs(leader), "the child of the earlier image was ended");
        kit.tasks().stop().await;
        assert!(!file.exists(), "the record is still there");
        assert!(!runs(leader), "the child of the earlier image runs on");
        assert!(!runs(sleep), "its sleep runs on");
    });
}
