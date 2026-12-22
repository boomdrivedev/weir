//! A process with no runtime starts its children the same way: in a
//! group of their own, recorded under the owner that the process names,
//! killed whole where it drops them, looked at with no wait, waited on to
//! their call's limit or their caller's halt, ended with their grace, and
//! each run with its own limit and grace
//! (resident-children).

use std::io::{BufRead, BufReader};
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use std::time::Duration;

use weir_bounded::GRACE;
use weir_resident::children::{record, Call, Direct, DirectChild, Halt, Stopped};
use weir_resident::kit::{self, Setup};

use crate::support::{ends, runs, this, LOOK};

/// The first line that `child` prints, trimmed.
fn first_line(child: &mut DirectChild) -> String {
    let mut said = String::new();
    BufReader::new(child.stdout().expect("the child's output is piped"))
        .read_line(&mut said)
        .expect("the child's output reads");
    said.trim().to_string()
}

#[test]
fn a_dropped_child_ends_with_its_group() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let (leader, sleep, held) = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let mut sh = Command::new("sh");
                sh.args(["-c", "sleep 600 & echo $!; wait"])
                    .stdout(Stdio::piped());
                let mut child = direct.start(Call::new("sh", sh, kit::LIMIT)).unwrap();
                let mut said = String::new();
                BufReader::new(child.stdout().unwrap())
                    .read_line(&mut said)
                    .unwrap();
                let held = record::read(&direct.folder().join(child.pid().to_string())).unwrap();
                let leader = child.pid();
                drop(child);
                assert!(!direct.folder().join(leader.to_string()).exists());
                (leader, said.trim().parse::<u32>().unwrap(), held)
            })
            .await;
        assert_eq!(held.owner, this());
        assert!(!runs(leader), "the leader runs on");
        assert!(!runs(sleep), "the leader's sleep runs on");
    });
}

#[test]
fn a_call_runs_with_its_input_through_weir_bounded() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let ended = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let mut cat = Command::new("sh");
                cat.args([
                    "-c",
                    "cat; echo \" and $(cat \"$0/$$\" | head -1)\"",
                    &direct.folder().display().to_string(),
                ]);
                let ended = direct
                    .output(
                        Call::new("cat", cat, kit::LIMIT).with_input("milk"),
                        &Halt::default(),
                    )
                    .unwrap();
                let left: Vec<_> = std::fs::read_dir(direct.folder()).unwrap().collect();
                assert!(left.is_empty(), "{left:?}");
                ended
            })
            .await;
        assert!(ended.status.is_some_and(|status| status.success()));
        assert_eq!(
            String::from_utf8(ended.stdout).unwrap(),
            format!("milk and format: {}\n", record::FORMAT)
        );
    });
}

#[test]
fn a_call_is_given_its_own_grace() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let ended = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let mut sh = Command::new("sh");
                sh.args([
                    "-c",
                    "trap 'sleep 2.5; echo graced; exit 0' TERM; sleep 600 & wait",
                ]);
                direct
                    .output(
                        Call::new("sh", sh, Duration::from_millis(300)).with_grace(GRACE * 5),
                        &Halt::default(),
                    )
                    .unwrap()
            })
            .await;
        assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
        assert_eq!(String::from_utf8(ended.stdout).unwrap(), "graced\n");
        assert_eq!(ended.status.and_then(|status| status.code()), Some(0));
    });
}

#[test]
fn a_look_before_and_after_the_leader_ends() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let (sleep, first, held, looked, gone, waited) = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let mut sh = Command::new("sh");
                sh.args(["-c", "sleep 600 & echo $!; read line; exit 3"])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped());
                let mut child = direct.start(Call::new("sh", sh, kit::LIMIT)).unwrap();
                let sleep: u32 = first_line(&mut child).parse().unwrap();
                let file = direct.folder().join(child.pid().to_string());
                let first = child.try_wait().unwrap();
                let held = file.exists();
                drop(child.stdin());
                let looked = loop {
                    if let Some(exit) = child.try_wait().unwrap() {
                        break exit;
                    }
                    std::thread::sleep(LOOK);
                };
                (
                    sleep,
                    first,
                    held,
                    looked,
                    !file.exists(),
                    child.wait(&Halt::default()).unwrap(),
                )
            })
            .await;
        assert_eq!(first, None, "the first look found the leader ended");
        assert!(held, "the record of a child that runs was gone");
        assert_eq!(looked.status.code(), Some(3), "{looked:?}");
        assert!(gone, "the record is still there");
        assert_eq!(waited, looked);
        ends(sleep).await;
    });
}

#[test]
fn a_child_of_a_process_with_no_runtime_that_ends_on_sigterm() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let (ended, gone) = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let mut sh = Command::new("sh");
                sh.args([
                    "-c",
                    "trap 'sleep 0.5; exit 7' TERM; echo ready; sleep 600 & wait",
                ])
                .stdout(Stdio::piped());
                let mut child = direct
                    .start(Call::new("sh", sh, kit::LIMIT).with_grace(GRACE * 5))
                    .unwrap();
                assert_eq!(first_line(&mut child), "ready");
                let file = direct.folder().join(child.pid().to_string());
                (child.end().unwrap(), !file.exists())
            })
            .await;
        assert_eq!(ended.status.code(), Some(7), "{ended:?}");
        assert!(gone, "the record is still there");
    });
}

#[test]
fn a_child_of_a_process_with_no_runtime_that_ignores_sigterm() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let (sleep, ended, gone) = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let mut sh = Command::new("sh");
                sh.args(["-c", "trap '' TERM; sleep 600 & echo $!; wait"])
                    .stdout(Stdio::piped());
                let mut child = direct
                    .start(Call::new("sh", sh, kit::LIMIT).with_grace(Duration::from_millis(200)))
                    .unwrap();
                let sleep: u32 = first_line(&mut child).parse().unwrap();
                let file = direct.folder().join(child.pid().to_string());
                (sleep, child.end().unwrap(), !file.exists())
            })
            .await;
        assert_eq!(ended.status.signal(), Some(nix::libc::SIGKILL), "{ended:?}");
        assert_eq!(ended.stopped, None, "{ended:?}");
        assert!(gone, "the record is still there");
        ends(sleep).await;
    });
}

/// The call of `sleep 600` with the limit `limit`.
fn sleeper(limit: Duration) -> Call {
    let mut sleep = Command::new("sleep");
    sleep.arg("600");
    Call::new("sleeper", sleep, limit)
}

#[test]
fn a_wait_that_reaches_the_calls_limit() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let (exit, gone) = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let mut child = direct.start(sleeper(Duration::from_millis(300))).unwrap();
                let file = direct.folder().join(child.pid().to_string());
                (child.wait(&Halt::default()).unwrap(), !file.exists())
            })
            .await;
        assert_eq!(exit.stopped, Some(Stopped::AtLimit), "{exit:?}");
        assert_eq!(exit.status.signal(), Some(nix::libc::SIGTERM), "{exit:?}");
        assert!(gone, "the record is still there");
    });
}

#[test]
fn a_wait_that_is_halted() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let (exit, again, gone) = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let mut child = direct.start(sleeper(kit::LIMIT)).unwrap();
                let file = direct.folder().join(child.pid().to_string());
                let halt = Halt::default();
                let exit = std::thread::scope(|threads| {
                    threads.spawn(|| {
                        std::thread::sleep(LOOK * 5);
                        halt.halt();
                    });
                    child.wait(&halt).unwrap()
                });
                (exit, child.wait(&halt).unwrap(), !file.exists())
            })
            .await;
        assert_eq!(exit.stopped, Some(Stopped::Halted), "{exit:?}");
        assert_eq!(again, exit);
        assert!(gone, "the record is still there");
    });
}

#[test]
fn looks_past_the_calls_limit() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let (exit, gone) = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let mut sh = Command::new("sh");
                sh.args(["-c", "trap '' TERM; echo ready; while :; do sleep 1; done"])
                    .stdout(Stdio::piped());
                let call = Call::new("sh", sh, Duration::from_millis(300))
                    .with_grace(Duration::from_millis(200));
                let mut child = direct.start(call).unwrap();
                let file = direct.folder().join(child.pid().to_string());
                assert_eq!(first_line(&mut child), "ready");
                let exit = loop {
                    if let Some(exit) = child.try_wait().unwrap() {
                        break exit;
                    }
                    std::thread::sleep(LOOK);
                };
                (exit, !file.exists())
            })
            .await;
        assert_eq!(exit.stopped, Some(Stopped::AtLimit), "{exit:?}");
        assert_eq!(exit.status.signal(), Some(nix::libc::SIGKILL), "{exit:?}");
        assert!(gone, "the record is still there");
    });
}
