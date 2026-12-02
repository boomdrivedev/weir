//! A kit stops each server with the server's own command, and ends its
//! children's groups where its test panics (resident-test-kit).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use nix::unistd::{getsid, Pid};
use weir_resident::children::Call;
use weir_resident::kit::{self, Setup};

use crate::helper::{SERVE, SERVER};
use crate::support::{line, lines, runs, sh};

#[test]
fn a_server_is_stopped_with_its_own_command() {
    let server = kit::run(Setup::default(), |kit| async move {
        let pid_file = kit.state().join("server.pid");
        let mut serve = Command::new(std::env::current_exe().unwrap());
        serve
            .args(["--exact", SERVE, "--ignored", "--test-threads=1", "-q"])
            .env(SERVER, &pid_file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut stop = Command::new("sh");
        stop.args([
            "-c",
            "server=$(cat \"$0\"); kill \"$server\"; while kill -0 \"$server\" 2>/dev/null; do sleep 0.05; done",
            &pid_file.display().to_string(),
        ]);
        let mut started = kit
            .serve(Call::new("server", serve), Call::new("server stop", stop))
            .await
            .unwrap();
        assert_eq!(started.wait().await.unwrap().status.code(), Some(0));
        let server: u32 = std::fs::read_to_string(&pid_file).unwrap().parse().unwrap();
        assert!(runs(server), "the server did not stay");
        assert_ne!(
            getsid(Some(Pid::from_raw(server as i32))).unwrap(),
            getsid(None).unwrap(),
            "the server did not move into a session of its own"
        );
        server
    });
    assert!(!runs(server), "the server runs on after the kit");
}

#[test]
fn a_panic_ends_the_childs_group() {
    let started = Arc::new(Mutex::new(None));
    let kept = started.clone();
    let caught = catch_unwind(AssertUnwindSafe(|| {
        kit::run(Setup::default(), |kit| async move {
            let children = kit.children().await;
            let mut child = children
                .start(sh("sh", "sleep 600 & echo $!; wait"))
                .await
                .unwrap();
            let sleep: u32 = line(&mut lines(&mut child)).await.parse().unwrap();
            *kept.lock().unwrap() = Some((child.pid(), sleep, kit.state().to_path_buf()));
            std::mem::forget(child);
            panic!("the test's own panic");
        })
    }));
    let payload = caught.expect_err("the test panics");
    assert_eq!(
        payload.downcast_ref::<&str>(),
        Some(&"the test's own panic")
    );
    let (leader, sleep, state) = started.lock().unwrap().take().unwrap();
    assert!(!runs(leader), "the leader runs on after the panic");
    assert!(!runs(sleep), "the leader's sleep runs on after the panic");
    assert!(!state.exists(), "the kit's folder is still there");
}
