//! A server that moves into a session of its own, as the test binary run
//! again with the variable [`SERVER`]: it forks, its child leaves its group
//! for a session of its own and waits for a signal, and it writes the
//! child's pid in the file that the variable names, then ends.

use nix::unistd::{fork, pause, setsid, ForkResult};

/// The variable that names the file of the server's pid.
pub const SERVER: &str = "WEIR_RESIDENT_TEST_SERVER";

/// The test that the test binary runs as the server.
pub const SERVE: &str = "helper::a_server_in_a_session_of_its_own";

#[test]
#[ignore = "the server of the teardown's test, run by that test alone"]
fn a_server_in_a_session_of_its_own() {
    let Some(file) = std::env::var_os(SERVER) else {
        return;
    };
    // SAFETY: the child calls only setsid and pause, each safe after a
    // fork, and never returns.
    match unsafe { fork() }.expect("the server forks") {
        ForkResult::Child => {
            let _ = setsid();
            loop {
                pause();
            }
        }
        ForkResult::Parent { child } => {
            std::fs::write(file, child.as_raw().to_string()).expect("the server's pid is written");
        }
    }
}
