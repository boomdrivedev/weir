//! The test binary run again as a helper of a test: a server that moves
//! into a session of its own, with the variable [`SERVER`], and a kit's
//! test that blocks its one thread, with the variable [`BLOCKS`].

use std::time::Duration;

use nix::unistd::{alarm, fork, pause, setsid, ForkResult};
use weir_resident::kit::{self, Setup};

/// The variable that names the file of the server's pid.
pub const SERVER: &str = "WEIR_RESIDENT_TEST_SERVER";

/// The test that the test binary runs as the server.
pub const SERVE: &str = "helper::a_server_in_a_session_of_its_own";

/// The variable under which the test binary runs [`BLOCKING`].
pub const BLOCKS: &str = "WEIR_RESIDENT_TEST_BLOCKS";

/// The test that the test binary runs as a kit's test that blocks its
/// thread.
pub const BLOCKING: &str = "helper::a_kits_test_that_blocks_its_thread";

/// A server that forks: its child leaves its group for a session of its
/// own, ends by itself at a kit's limit where no one ends it before, and
/// waits for a signal; the server writes the child's pid in the file that
/// the variable [`SERVER`] names, then ends. The child keeps the server's
/// output and errors.
#[test]
#[ignore = "a helper of the children's tests, run by those tests alone"]
fn a_server_in_a_session_of_its_own() {
    let Some(file) = std::env::var_os(SERVER) else {
        return;
    };
    // SAFETY: the child calls only setsid, alarm and pause, each safe
    // after a fork, and never returns.
    match unsafe { fork() }.expect("the server forks") {
        ForkResult::Child => {
            let _ = setsid();
            alarm::set(kit::LIMIT.as_secs() as u32);
            loop {
                pause();
            }
        }
        ForkResult::Parent { child } => {
            std::fs::write(file, child.as_raw().to_string()).expect("the server's pid is written");
        }
    }
}

/// A kit's test with a limit of 1 second that blocks the kit's one thread,
/// so that the runtime never answers its limit.
#[test]
#[ignore = "a helper of the kit's limit's tests, run by those tests alone"]
fn a_kits_test_that_blocks_its_thread() {
    if std::env::var_os(BLOCKS).is_none() {
        return;
    }
    let setup = Setup {
        limit: Duration::from_secs(1),
        ..Setup::default()
    };
    kit::run(setup, |_| async {
        loop {
            std::thread::park();
        }
    });
}
