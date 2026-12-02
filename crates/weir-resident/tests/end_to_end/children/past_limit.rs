//! No real child of a test runs past its limit: the kit's watch ends its
//! group on the system's clock, and the test fails. A kit's end that
//! passes the test's limit leaves each stop command that it did not start
//! to the kit's drop. A test that blocks the kit's one thread ends at its
//! limit too, with its process, and ends each kit of its process first: a
//! child that such a kit starts as the process ends is killed, and a kit
//! that starts then starts nothing (resident-test-kit).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::Command;
use std::time::Duration;

use nix::sys::signal::{killpg, Signal};
use nix::unistd::Pid;
use weir_resident::children::{Call, Stopped};
use weir_resident::kit::{self, Setup};

use crate::helper::{BESIDE, BLOCKING, BLOCKS, ENDING};
use crate::support::{ends, runs};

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
fn each_stop_command_left_runs_after_one_that_hangs_at_the_limit() {
    let marks = tempfile::TempDir::new().unwrap();
    let mark = marks.path().join("stopped");
    let marked = mark.clone();
    let setup = Setup {
        limit: Duration::from_secs(1),
        ..Setup::default()
    };
    let caught = catch_unwind(AssertUnwindSafe(|| {
        kit::run(setup, |kit| async move {
            let mut hangs = Command::new("sleep");
            hangs.arg("600");
            let mut touch = Command::new("touch");
            touch.arg(&marked);
            for (what, stop) in [("first", hangs), ("second", touch)] {
                let mut started = kit
                    .serve(
                        Call::new(what, Command::new("true")),
                        Call::new(&format!("{what} stop"), stop),
                    )
                    .await
                    .unwrap();
                started.wait().await.unwrap();
            }
        })
    }));
    let payload = caught.expect_err("the kit's end fails at the test's limit");
    let words = payload
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default();
    assert!(words.contains("the kit's end"), "{words}");
    assert!(words.contains("limit of 1s"), "{words}");
    assert!(mark.exists(), "the second stop command did not run");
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

#[test]
fn a_test_that_blocks_its_thread_ends_each_kit_of_its_process() {
    kit::run(Setup::default(), |kit| async move {
        let report = kit.state().join("beside");
        let children = kit.children().await;
        let mut blocked = Command::new(std::env::current_exe().unwrap());
        blocked
            .args(["--exact", BLOCKING, "--ignored", "--test-threads=1"])
            .env(BLOCKS, "1")
            .env(BESIDE, &report);
        let ended = children
            .output(Call::new("a blocked test beside another kit", blocked))
            .await
            .unwrap();
        assert!(
            !ended.status.is_some_and(|status| status.success()),
            "{ended:?}"
        );
        let words = String::from_utf8_lossy(&ended.stderr);
        assert!(words.contains("its limit of 1s"), "{words}");
        let held = std::fs::read_to_string(&report).unwrap();
        let held: Vec<&str> = held.lines().collect();
        let [server, leader, sleep, other, own] = held[..] else {
            panic!("the helper wrote {held:?}");
        };
        let [server, leader, sleep]: [u32; 3] =
            [server, leader, sleep].map(|pid| pid.parse().unwrap());
        assert!(!runs(server), "the other kit's server runs on");
        ends(leader).await;
        ends(sleep).await;
        for folder in [other, own] {
            assert!(
                !std::path::Path::new(folder).exists(),
                "{folder} is still there"
            );
        }
    });
}

#[test]
fn a_test_that_blocks_its_thread_ends_each_kit_that_starts_a_child_as_the_process_ends() {
    kit::run(Setup::default(), |kit| async move {
        let folder = kit.state().join("ending");
        std::fs::create_dir(&folder).unwrap();
        let children = kit.children().await;
        let mut blocked = Command::new(std::env::current_exe().unwrap());
        blocked
            .args(["--exact", BLOCKING, "--ignored", "--test-threads=1"])
            .env(BLOCKS, "1")
            .env(ENDING, &folder);
        let ended = children
            .output(Call::new("a blocked test as kits start", blocked))
            .await
            .unwrap();
        assert!(
            !ended.status.is_some_and(|status| status.success()),
            "{ended:?}"
        );
        let words = String::from_utf8_lossy(&ended.stderr);
        assert!(words.contains("its limit of 1s"), "{words}");
        let read = |name: &str| std::fs::read_to_string(folder.join(name));
        if let Ok(late) = read("late") {
            let started = read("started").unwrap_or_default();
            for pid in late.lines().chain(started.lines()) {
                let _ = killpg(Pid::from_raw(pid.parse().unwrap()), Signal::SIGKILL);
            }
            panic!("a kit that started as the process ended started a child: {late:?}");
        }
        let serving = read("serving").unwrap();
        let [server, served] = serving.lines().collect::<Vec<_>>()[..] else {
            panic!("the kit of the server wrote {serving:?}");
        };
        assert!(!runs(server.parse().unwrap()), "the server runs on");
        let started = read("started").unwrap();
        for pid in started.lines() {
            ends(pid.parse().unwrap()).await;
        }
        let waiting = read("waiting").unwrap();
        for state in [waiting.as_str(), served] {
            assert!(
                !std::path::Path::new(state).exists(),
                "{state} is still there"
            );
        }
    });
}
