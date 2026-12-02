//! A process with no runtime starts its children the same way: in a
//! group of their own, recorded under the owner that the process names,
//! killed whole where it drops them, and each run with its own limit and
//! grace (resident-children).

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::Duration;

use weir_bounded::GRACE;
use weir_resident::children::{record, Call, Direct, Stopped};
use weir_resident::kit::{self, Setup};

use crate::support::{runs, this};

#[test]
fn a_dropped_child_ends_with_its_group() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let (leader, sleep, held) = kit
            .tasks()
            .core(move || {
                let direct = Direct::new(&state).unwrap();
                let mut sh = Command::new("sh");
                sh.args(["-c", "sleep 600 & echo $!; wait"])
                    .stdout(Stdio::piped());
                let mut child = direct.start(Call::new("sh", sh)).unwrap();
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
            .core(move || {
                let direct = Direct::new(&state).unwrap();
                let mut cat = Command::new("sh");
                cat.args([
                    "-c",
                    "cat; echo \" and $(cat \"$0/$$\" | head -1)\"",
                    &direct.folder().display().to_string(),
                ]);
                let ended = direct
                    .output(Call::new("cat", cat).with_input("milk"))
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
            .core(move || {
                let direct = Direct::new(&state).unwrap();
                let mut sh = Command::new("sh");
                sh.args([
                    "-c",
                    "trap 'sleep 2.5; echo graced; exit 0' TERM; sleep 600 & wait",
                ]);
                direct
                    .output(
                        Call::new("sh", sh)
                            .with_limit(Duration::from_millis(300))
                            .with_grace(GRACE * 5),
                    )
                    .unwrap()
            })
            .await;
        assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
        assert_eq!(String::from_utf8(ended.stdout).unwrap(), "graced\n");
        assert_eq!(ended.status.and_then(|status| status.code()), Some(0));
    });
}
