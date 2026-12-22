//! A child that its owner ends is given its grace, and each child ends at
//! its resident's stop (resident-children).

use std::os::unix::process::ExitStatusExt;
use std::process::Command;
use std::time::Duration;

use weir_resident::children::{Call, Stopped};
use weir_resident::kit::{self, Setup};

use crate::support::{line, lines, runs, sh};

#[test]
fn a_child_that_ends_on_sigterm_ends_in_its_grace() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut child = children
            .start(sh("sh", "trap 'exit 0' TERM; echo ready; sleep 600 & wait"))
            .await
            .unwrap();
        assert_eq!(line(&mut lines(&mut child)).await, "ready");
        let exit = child.end().await.unwrap();
        assert_eq!(exit.status.code(), Some(0), "{:?}", exit.status);
        assert_eq!(exit.stopped, None);
        assert_eq!(kit.clock().elapsed(), Duration::ZERO);
    });
}

#[test]
fn a_child_that_ignores_sigterm_is_killed_after_its_grace() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut child = children
            .start(sh(
                "sh",
                "trap 'echo term' TERM; echo ready; while :; do sleep 1 & wait $!; done",
            ))
            .await
            .unwrap();
        let mut said = lines(&mut child);
        assert_eq!(line(&mut said).await, "ready");
        let leader = child.pid();
        let ending = tokio::spawn(async move { child.end().await });
        assert_eq!(line(&mut said).await, "term");
        assert!(runs(leader), "the child was killed in its grace");
        tokio::time::advance(Duration::from_secs(2)).await;
        let exit = ending.await.unwrap().unwrap();
        assert_eq!(exit.status.signal(), Some(nix::libc::SIGKILL));
    });
}

#[test]
fn a_stop_ends_each_child_and_removes_each_record() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut first = children
            .start(sh("first", "echo ready; sleep 600 & wait"))
            .await
            .unwrap();
        let mut second = children
            .start(sh("second", "echo ready; sleep 600 & wait"))
            .await
            .unwrap();
        assert_eq!(line(&mut lines(&mut first)).await, "ready");
        assert_eq!(line(&mut lines(&mut second)).await, "ready");
        kit.tasks().stop(kit::LIMIT).await.unwrap();
        let records: Vec<_> = std::fs::read_dir(children.folder()).unwrap().collect();
        assert!(records.is_empty(), "{records:?}");
        for child in [&mut first, &mut second] {
            let exit = child.wait().await.unwrap();
            assert_eq!(exit.stopped, Some(Stopped::Halted));
            assert_eq!(exit.status.signal(), Some(nix::libc::SIGTERM));
        }
    });
}

#[test]
fn a_start_after_the_stop_is_refused() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        kit.tasks().stop(kit::LIMIT).await.unwrap();
        let ran = kit.state().join("ran");
        let mut touch = Command::new("touch");
        touch.arg(&ran);
        let refused = children
            .start(Call::new("touch", touch, kit::LIMIT))
            .await
            .expect_err("the start is refused");
        assert!(refused.to_string().contains("stops"), "{refused}");
        assert!(!ran.exists(), "the child's program ran");
    });
}
