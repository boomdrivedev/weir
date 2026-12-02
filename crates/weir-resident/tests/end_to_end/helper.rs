//! The test binary run again as a helper of a test: a server that moves
//! into a session of its own, with the variable [`SERVER`], and a kit's
//! test that blocks its one thread, with the variable [`BLOCKS`], beside
//! another kit's test where the variable [`BESIDE`] is set.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use nix::unistd::{alarm, fork, pause, setsid, ForkResult};
use weir_resident::children::Call;
use weir_resident::kit::{self, Kit, Setup};

use crate::support::{line, lines, sh};

/// The variable that names the file of the server's pid.
pub const SERVER: &str = "WEIR_RESIDENT_TEST_SERVER";

/// The test that the test binary runs as the server.
pub const SERVE: &str = "helper::a_server_in_a_session_of_its_own";

/// The variable under which the test binary runs [`BLOCKING`].
pub const BLOCKS: &str = "WEIR_RESIDENT_TEST_BLOCKS";

/// The test that the test binary runs as a kit's test that blocks its
/// thread.
pub const BLOCKING: &str = "helper::a_kits_test_that_blocks_its_thread";

/// The variable that names the file where a kit's test that blocks its
/// thread, and another kit's test beside it, write what each holds: the
/// other kit's server, its child `sh` and that child's `sleep`, and the
/// state folder of each kit.
pub const BESIDE: &str = "WEIR_RESIDENT_TEST_BESIDE";

/// The server of [`SERVE`], in a kit whose state folder is `state`, and
/// its stop command, which kills the server and waits for its end. The
/// server writes its pid in `state`'s `server.pid`.
pub fn server(state: &Path) -> (Call, Call) {
    let pid_file = state.join("server.pid");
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
    (Call::new("server", serve), Call::new("server stop", stop))
}

/// The pid of the server of [`server`] in the kit whose state folder is
/// `state`.
pub fn served(state: &Path) -> u32 {
    std::fs::read_to_string(state.join("server.pid"))
        .unwrap()
        .parse()
        .unwrap()
}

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
/// so that the runtime never answers its limit. Where the variable
/// [`BESIDE`] is set, another kit's test runs beside it on a thread of its
/// own, and the test starts once the other kit holds its server and its
/// child.
#[test]
#[ignore = "a helper of the kit's limit's tests, run by those tests alone"]
fn a_kits_test_that_blocks_its_thread() {
    if std::env::var_os(BLOCKS).is_none() {
        return;
    }
    let beside = std::env::var_os(BESIDE).map(PathBuf::from);
    if let Some(report) = beside.clone() {
        let (ready, readied) = mpsc::channel();
        std::thread::spawn(move || another_kit(&report, &ready));
        readied
            .recv_timeout(kit::LIMIT)
            .expect("the other kit holds its server and its child");
    }
    let setup = Setup {
        limit: Duration::from_secs(1),
        ..Setup::default()
    };
    kit::run(setup, |kit| async move {
        if let Some(report) = &beside {
            write(report, &kit.state().display());
        }
        loop {
            std::thread::park();
        }
    });
}

/// Another kit's test, which starts the server of [`server`] and a child
/// `sh` that starts `sleep` in its group, writes the server's pid, `sh`'s,
/// `sleep`'s and the kit's state folder in `report`, says so on `ready`,
/// and awaits what nothing sends.
fn another_kit(report: &Path, ready: &mpsc::Sender<()>) {
    kit::run(Setup::default(), |kit: Kit| async move {
        let (serve, stop) = server(kit.state());
        let mut started = kit.serve(serve, stop).await.unwrap();
        assert_eq!(started.wait().await.unwrap().status.code(), Some(0));
        let mut child = kit
            .children()
            .await
            .start(sh("sh", "sleep 600 & echo $!; wait"))
            .await
            .unwrap();
        let sleep = line(&mut lines(&mut child)).await;
        write(report, &served(kit.state()));
        write(report, &child.pid());
        write(report, &sleep);
        write(report, &kit.state().display());
        ready.send(()).unwrap();
        std::future::pending::<()>().await;
    });
}

/// Writes `what` on a line of its own at the end of `report`.
fn write(report: &Path, what: &dyn std::fmt::Display) {
    let mut file = std::fs::File::options()
        .create(true)
        .append(true)
        .open(report)
        .unwrap();
    writeln!(file, "{what}").unwrap();
}
