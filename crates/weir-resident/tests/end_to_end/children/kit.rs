//! A kit's real child is the tool's own child: it ends with the kit, and
//! the paused clock stands still while it runs (resident-test-kit).

use std::os::unix::process::ExitStatusExt;
use std::time::Duration;

use weir_resident::kit::{self, Setup};

use crate::support::{ended, line, lines, runs, sh};

#[test]
fn a_forgotten_child_ends_with_the_kit() {
    let (leader, sleep) = kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut child = children
            .start(sh("sh", "sleep 600 & echo $!; wait"))
            .await
            .unwrap();
        let sleep: u32 = line(&mut lines(&mut child)).await.parse().unwrap();
        let leader = child.pid();
        std::mem::forget(child);
        (leader, sleep)
    });
    assert!(!runs(leader), "the leader runs on after the kit");
    assert!(ended(sleep), "the leader's sleep runs on after the kit");
}

#[test]
fn a_grace_passes_only_when_the_test_moves_the_clock() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut child = children
            .start(
                sh(
                    "sh",
                    "trap 'echo term' TERM; echo ready; while :; do sleep 1 & wait $!; done",
                )
                .with_grace(Duration::from_secs(2)),
            )
            .await
            .unwrap();
        let mut said = lines(&mut child);
        assert_eq!(line(&mut said).await, "ready");
        let leader = child.pid();
        let ending = tokio::spawn(async move { child.end().await });
        assert_eq!(line(&mut said).await, "term");
        assert_eq!(
            kit.clock().elapsed(),
            Duration::ZERO,
            "the clock moved by itself"
        );
        assert!(!ending.is_finished(), "the child was killed in its grace");
        assert!(runs(leader));
        tokio::time::advance(Duration::from_secs(2)).await;
        let exit = ending.await.unwrap().unwrap();
        assert_eq!(exit.status.signal(), Some(nix::libc::SIGKILL));
    });
}
