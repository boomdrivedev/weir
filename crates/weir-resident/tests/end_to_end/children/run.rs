//! A synchronous call of the core runs its child on the resident's edge,
//! through the seam `Run`, though it holds the whole blocking pool, and a
//! call to its end answers though a process that left the child's group
//! keeps its output (resident-children).

use std::process::Command;

use nix::sys::signal::{kill, Signal};
use nix::unistd::Pid;
use weir_resident::children::{record, Call, Halt, Run};
use weir_resident::kit::{self, Setup};

use crate::helper::{SERVE, SERVER};
use crate::support::this;

#[test]
fn a_core_call_runs_its_child_on_the_edge() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let folder = children.folder().to_path_buf();
        let (version, held) = kit
            .tasks()
            .core(move |_| {
                let mut git = Command::new("git");
                git.arg("--version");
                let version = Run::output(
                    &children,
                    Call::new("git", git, kit::LIMIT),
                    &Halt::default(),
                )
                .unwrap();
                let mut own = Command::new("sh");
                own.args(["-c", "cat \"$0/$$\"", &folder.display().to_string()]);
                let held = Run::output(
                    &children,
                    Call::new("git", own, kit::LIMIT),
                    &Halt::default(),
                )
                .unwrap();
                (version, held)
            })
            .await;
        assert!(
            version.status.is_some_and(|status| status.success()),
            "{version:?}"
        );
        let said = String::from_utf8(version.stdout).unwrap();
        assert!(said.starts_with("git version"), "{said}");
        let held = String::from_utf8(held.stdout).unwrap();
        assert_eq!(held.into_bytes(), record::bytes(this(), "git"));
    });
}

#[test]
fn a_core_call_that_holds_the_whole_blocking_pool_gets_its_answer() {
    let setup = Setup {
        blocking: 1,
        ..Setup::default()
    };
    kit::run(setup, |kit| async move {
        let children = kit.children().await;
        let ended = kit
            .tasks()
            .core(move |_| {
                let mut sh = Command::new("sh");
                sh.args(["-c", "echo answered"]);
                Run::output(&children, Call::new("sh", sh, kit::LIMIT), &Halt::default()).unwrap()
            })
            .await;
        assert!(
            ended.status.is_some_and(|status| status.success()),
            "{ended:?}"
        );
        assert_eq!(ended.stdout, b"answered\n");
    });
}

#[test]
fn a_call_answers_though_a_process_that_left_its_group_keeps_its_output() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let pid_file = kit.state().join("server.pid");
        let mut serve = Command::new(std::env::current_exe().unwrap());
        serve
            .args(["--exact", SERVE, "--ignored", "--test-threads=1", "-q"])
            .env(SERVER, &pid_file);
        let ended = children
            .output(Call::new("server", serve, kit::LIMIT), &Halt::default())
            .await
            .unwrap();
        let server: i32 = std::fs::read_to_string(&pid_file).unwrap().parse().unwrap();
        let _ = kill(Pid::from_raw(server), Signal::SIGKILL);
        assert!(
            ended.status.is_some_and(|status| status.success()),
            "{ended:?}"
        );
        assert_eq!(ended.stopped, None);
    });
}
