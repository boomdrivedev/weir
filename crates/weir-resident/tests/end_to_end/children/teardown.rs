//! A kit stops each server with the server's own command, and ends its
//! children's groups where its test panics (resident-test-kit).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};

use nix::unistd::{getsid, Pid};
use weir_resident::kit::{self, Setup};

use crate::helper::{served, server};
use crate::support::{line, lines, runs, sh};

#[test]
fn a_server_is_stopped_with_its_own_command() {
    let server = kit::run(Setup::default(), |kit| async move {
        let (serve, stop) = server(kit.state());
        let mut started = kit.serve(serve, stop).await.unwrap();
        assert_eq!(started.wait().await.unwrap().status.code(), Some(0));
        let server = served(kit.state());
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
