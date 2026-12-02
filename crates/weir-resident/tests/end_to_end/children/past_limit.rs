//! No real child of a test runs past its limit: the kit's watch ends its
//! group on the system's clock, and the test fails. A test that blocks the
//! kit's one thread ends at its limit too, with its process
//! (resident-test-kit).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::Command;
use std::time::Duration;

use weir_resident::children::{Call, Stopped};
use weir_resident::kit::{self, Setup};

use crate::helper::{BLOCKING, BLOCKS};

#[test]
fn a_child_that_never_ends_fails_its_test_at_its_limit() {
    let caught = catch_unwind(AssertUnwindSafe(|| {
        kit::run(Setup::default(), |kit| async move {
            let children = kit.children().await;
            let mut sleep = Command::new("sleep");
            sleep.arg("600");
            let mut child = children
                .start(Call::new("sleeper", sleep).with_limit(Duration::from_secs(1)))
                .await
                .unwrap();
            let exit = child.wait().await.unwrap();
            assert_eq!(exit.stopped, Some(Stopped::AtLimit));
        })
    }));
    let payload = caught.expect_err("the test fails at its child's limit");
    let words = payload
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default();
    assert!(words.contains("`sleeper`"), "{words}");
    assert!(words.contains("its limit of 1s"), "{words}");
}

#[test]
fn a_test_that_blocks_its_thread_fails_at_its_limit() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut blocked = Command::new(std::env::current_exe().unwrap());
        blocked
            .args(["--exact", BLOCKING, "--ignored", "--test-threads=1"])
            .env(BLOCKS, "1");
        let ended = children
            .output(Call::new("a blocked test", blocked))
            .await
            .unwrap();
        assert_eq!(ended.stopped, None);
        assert!(
            !ended.status.is_some_and(|status| status.success()),
            "{ended:?}"
        );
        let words = String::from_utf8_lossy(&ended.stderr);
        assert!(words.contains("its limit of 1s"), "{words}");
    });
}
