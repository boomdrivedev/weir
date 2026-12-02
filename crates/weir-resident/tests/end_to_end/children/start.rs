//! A child starts as the leader of its own group, recorded before its
//! work, and its group ends whole (resident-children).

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use nix::unistd::{getpgid, Pid};
use weir_resident::children::{record, Call};
use weir_resident::kit::{self, Setup};

use crate::support::{line, lines, runs, sh, this};

/// The process group of `pid`.
fn group(pid: u32) -> i32 {
    getpgid(Some(Pid::from_raw(pid as i32)))
        .expect("the process is there")
        .as_raw()
}

#[test]
fn a_child_and_its_process_share_its_group() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut child = children
            .start(sh("sh", "sleep 600 & echo $!; wait"))
            .await
            .unwrap();
        let sleep: u32 = line(&mut lines(&mut child)).await.parse().unwrap();
        assert_eq!(group(child.pid()), child.pid() as i32);
        assert_eq!(group(sleep), child.pid() as i32);
        child.end().await.unwrap();
    });
}

#[test]
fn a_dropped_child_ends_with_its_whole_group() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut child = children
            .start(sh("sh", "trap '' TERM; sleep 600 & echo $!; wait"))
            .await
            .unwrap();
        let sleep: u32 = line(&mut lines(&mut child)).await.parse().unwrap();
        let (leader, file) = (child.pid(), children.folder().join(child.pid().to_string()));
        drop(child);
        while file.exists() {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(!runs(leader), "the leader runs on");
        assert!(!runs(sleep), "the leader's sleep runs on");
    });
}

#[test]
fn what_is_left_of_a_group_ends_with_its_leader() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut child = children
            .start(sh("sh", "sleep 600 & echo $!; exit 0"))
            .await
            .unwrap();
        let sleep: u32 = line(&mut lines(&mut child)).await.parse().unwrap();
        let exit = child.wait().await.unwrap();
        assert_eq!(exit.status.code(), Some(0));
        assert_eq!(exit.stopped, None);
        assert!(!runs(sleep), "the leader's sleep runs on");
        assert!(!children.folder().join(child.pid().to_string()).exists());
    });
}

#[test]
fn a_running_child_holds_its_record() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut child = children
            .start(sh("sleeper", "echo ready; exec sleep 600"))
            .await
            .unwrap();
        assert_eq!(line(&mut lines(&mut child)).await, "ready");
        let held = record::read(&children.folder().join(child.pid().to_string())).unwrap();
        assert_eq!(held.owner, this());
        assert_eq!(held.what, "sleeper");
        child.end().await.unwrap();
        assert!(!children.folder().join(child.pid().to_string()).exists());
    });
}

#[test]
fn a_folder_that_takes_no_record_refuses_the_start() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let ran = kit.state().join("ran");
        let folder = children.folder().to_path_buf();
        std::fs::set_permissions(&folder, Permissions::from_mode(0o500)).unwrap();
        let mut touch = Command::new("touch");
        touch.arg(&ran);
        let refused = children.start(Call::new("touch", touch)).await;
        std::fs::set_permissions(&folder, Permissions::from_mode(0o700)).unwrap();
        let words = refused.expect_err("the start is refused").to_string();
        assert!(words.contains(&folder.display().to_string()), "{words}");
        assert!(!ran.exists(), "the child's program ran");
    });
}
