//! The test binary run again as a helper of a test: a server that moves
//! into a session of its own, with the variable [`SERVER`], and a kit's
//! test that blocks its one thread, with the variable [`BLOCKS`], beside
//! another kit's test where the variable [`BESIDE`] is set, beside
//! kits that start as the process ends where the variable [`ENDING`] is
//! set, and beside a kit that starts a child once its children close
//! where the variable [`CLOSING`] is set.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::unistd::{self, alarm, fork, pause, pipe, setsid, ForkResult};
use weir_resident::children::{Call, Child};
use weir_resident::kit::{self, Kit, Setup};

use crate::support::{appears, goes, line, lines, sh, LOOK};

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

/// The variable that names the folder where the kits beside a kit's test
/// that blocks its thread write what each holds as the process ends:
/// `waiting`, the state folder of a kit that waits for `ending`;
/// `serving`, the pid of a server and the state folder of its kit;
/// `ending`, which the server's stop command makes as it runs; `started`,
/// the pids of the child `sh` and its `sleep` that the waiting kit starts
/// then; and `late`, the same of a kit that starts then.
pub const ENDING: &str = "WEIR_RESIDENT_TEST_ENDING";

/// The variable that names the folder where a kit beside a kit's test that
/// blocks its thread writes what it holds as its children close: `state`,
/// its state folder; and `closed`, `refused` and the start's words where
/// its start of `touch` once its children close fails, else `taken` and
/// the child's pid. That `touch` makes `ran` where it runs. The process's
/// exit waits for `closed`.
pub const CLOSING: &str = "WEIR_RESIDENT_TEST_CLOSING";

/// The folder of [`CLOSING`] and the thread of its kit, for which the
/// process's exit waits.
static CLOSE: OnceLock<(PathBuf, JoinHandle<()>)> = OnceLock::new();

/// What the server's stop command runs, with the server's pid file as
/// `$0`: it kills the server and waits for its end.
const STOP: &str =
    "server=$(cat \"$0\"); kill \"$server\"; while kill -0 \"$server\" 2>/dev/null; do sleep 0.05; done";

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
    stop.args(["-c", STOP, &pid_file.display().to_string()]);
    (
        Call::new("server", serve, kit::LIMIT),
        Call::new("server stop", stop, kit::LIMIT),
    )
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
/// own, says so on a pipe, ends by itself at a kit's limit where no one
/// ends it before, and waits for a signal. The server waits until its
/// child has said so, then writes the child's pid in the file that the
/// variable [`SERVER`] names and ends. The child keeps the server's output
/// and errors.
///
/// The server's end kills what is left of its group
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call), so
/// a server that ended before its child had left the group would take the
/// child with it.
#[test]
#[ignore = "a helper of the children's tests, run by those tests alone"]
fn a_server_in_a_session_of_its_own() {
    let Some(file) = std::env::var_os(SERVER) else {
        return;
    };
    let (heard, told) = pipe().expect("the server's pipe");
    // SAFETY: the child calls only setsid, write, alarm and pause, each
    // safe after a fork, and never returns.
    match unsafe { fork() }.expect("the server forks") {
        ForkResult::Child => {
            let _ = setsid();
            let _ = unistd::write(&told, &[1]);
            alarm::set(kit::LIMIT.as_secs() as u32);
            loop {
                pause();
            }
        }
        ForkResult::Parent { child } => {
            drop(told);
            let mut said = [0];
            let read = loop {
                match unistd::read(&heard, &mut said) {
                    Err(Errno::EINTR) => {}
                    read => break read,
                }
            };
            assert_eq!(read, Ok(1), "the server's child left its group");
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
    if let Some(folder) = std::env::var_os(ENDING).map(PathBuf::from) {
        kits_as_the_process_ends(&folder);
    }
    if let Some(folder) = std::env::var_os(CLOSING).map(PathBuf::from) {
        a_kit_whose_children_close(&folder);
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

/// Starts the kits of [`ENDING`] in `folder`, each on a thread of its own:
/// a kit that waits for `ending`, then a kit that holds a server whose
/// stop command makes `ending`, each listed before the kit's test that
/// blocks its thread; and a thread that starts a kit once `ending` is
/// there.
fn kits_as_the_process_ends(folder: &Path) {
    let (ready, readied) = mpsc::channel();
    let (waiting, said) = (folder.to_path_buf(), ready.clone());
    std::thread::spawn(move || a_kit_that_starts_a_child_as_the_process_ends(&waiting, &said));
    readied
        .recv_timeout(kit::LIMIT)
        .expect("the waiting kit is listed");
    let serving = folder.to_path_buf();
    std::thread::spawn(move || a_kit_whose_server_stops_as_the_process_ends(&serving, &ready));
    readied
        .recv_timeout(kit::LIMIT)
        .expect("the kit of the server holds it");
    let late = folder.to_path_buf();
    std::thread::spawn(move || a_kit_that_starts_as_the_process_ends(&late));
}

/// A kit's test that writes its state folder in `waiting`, says so on
/// `ready`, waits for `ending`, then starts a child `sh` that starts
/// `sleep` in its group, writes their pids in `started`, and awaits what
/// nothing sends.
fn a_kit_that_starts_a_child_as_the_process_ends(folder: &Path, ready: &mpsc::Sender<()>) {
    kit::run(Setup::default(), |kit: Kit| async move {
        publish(&folder.join("waiting"), &kit.state().display().to_string());
        ready.send(()).unwrap();
        let ending = folder.join("ending");
        assert!(kit.tasks().core(move |_| appears(&ending)).await);
        let (_child, held) = start_a_child(&kit).await;
        publish(&folder.join("started"), &held);
        std::future::pending::<()>().await;
    });
}

/// A kit's test that starts the server of [`server`] with a stop command
/// that makes `ending`, waits for `started`, waits a second at most for
/// `late`, then stops the server; writes the server's pid and its state
/// folder in `serving`, says so on `ready`, and awaits what nothing
/// sends.
fn a_kit_whose_server_stops_as_the_process_ends(folder: &Path, ready: &mpsc::Sender<()>) {
    kit::run(Setup::default(), |kit: Kit| async move {
        let (serve, _) = server(kit.state());
        let mut stop = Command::new("sh");
        stop.args([
            "-c",
            &format!(
                "touch \"$1\"; until [ -e \"$2\" ]; do sleep 0.05; done; \
                 i=0; while [ ! -e \"$3\" ] && [ $i -lt 20 ]; do sleep 0.05; i=$((i + 1)); done; \
                 {STOP}"
            ),
            &kit.state().join("server.pid").display().to_string(),
            &folder.join("ending").display().to_string(),
            &folder.join("started").display().to_string(),
            &folder.join("late").display().to_string(),
        ]);
        let mut started = kit
            .serve(serve, Call::new("server stop", stop, kit::LIMIT))
            .await
            .unwrap();
        assert_eq!(started.wait().await.unwrap().status.code(), Some(0));
        let serving = format!("{}\n{}", served(kit.state()), kit.state().display());
        publish(&folder.join("serving"), &serving);
        ready.send(()).unwrap();
        std::future::pending::<()>().await;
    });
}

/// Waits for `ending`, then runs a kit's test that starts a child `sh`
/// that starts `sleep` in its group, writes their pids in `late`, and
/// awaits what nothing sends.
fn a_kit_that_starts_as_the_process_ends(folder: &Path) {
    if !appears(&folder.join("ending")) {
        return;
    }
    kit::run(Setup::default(), |kit: Kit| async move {
        let (_child, held) = start_a_child(&kit).await;
        publish(&folder.join("late"), &held);
        std::future::pending::<()>().await;
    });
}

/// Starts the kit of [`CLOSING`] in `folder` on a thread of its own, once
/// it holds its children, and holds the process's exit, which the watch
/// makes once it has ended each kit, until that kit has written `closed`.
fn a_kit_whose_children_close(folder: &Path) {
    let (ready, readied) = mpsc::channel();
    let closing = folder.to_path_buf();
    let thread =
        std::thread::spawn(move || a_kit_that_starts_once_its_children_close(&closing, &ready));
    readied
        .recv_timeout(kit::LIMIT)
        .expect("the kit holds its children");
    if CLOSE.set((folder.to_path_buf(), thread)).is_ok() {
        // SAFETY: atexit keeps the address of `hold`, a function of no
        // arguments that never unwinds, for the process's exit.
        let held = unsafe { nix::libc::atexit(hold) };
        assert_eq!(held, 0, "the process's exit holds for the kit");
    }
}

/// Holds the process's exit until the kit of [`CLOSING`] has written
/// `closed`, its thread has ended, or a kit's [`kit::LIMIT`] has passed on
/// the system's clock.
extern "C" fn hold() {
    let Some((folder, thread)) = CLOSE.get() else {
        return;
    };
    let closed = folder.join("closed");
    let until = Instant::now() + kit::LIMIT;
    while !closed.exists() && !thread.is_finished() && Instant::now() < until {
        std::thread::sleep(LOOK);
    }
}

/// A kit's test that takes its children, writes its state folder in
/// `state`, says so on `ready`, and waits for its state folder to go, as
/// the watch closes its children to new records; then, through the
/// children that it took before, starts a child `touch` that makes `ran`,
/// writes in `closed` how the start went, and awaits what nothing sends.
fn a_kit_that_starts_once_its_children_close(folder: &Path, ready: &mpsc::Sender<()>) {
    kit::run(Setup::default(), |kit: Kit| async move {
        let children = kit.children().await;
        publish(&folder.join("state"), &kit.state().display().to_string());
        ready.send(()).unwrap();
        let state = kit.state().to_path_buf();
        assert!(kit.tasks().core(move |_| goes(&state)).await);
        let mut touch = Command::new("touch");
        touch.arg(folder.join("ran"));
        let (closed, _child) = match children.start(Call::new("touch", touch, kit::LIMIT)).await {
            Ok(child) => (format!("taken\n{}", child.pid()), Some(child)),
            Err(error) => (format!("refused\n{error}"), None),
        };
        publish(&folder.join("closed"), &closed);
        std::future::pending::<()>().await;
    });
}

/// Starts a child `sh` that starts `sleep` in its group through the kit's
/// children, and gives the child and the pids of both, a line each.
async fn start_a_child(kit: &Kit) -> (Child, String) {
    let mut child = kit
        .children()
        .await
        .start(sh("sh", "sleep 600 & echo $!; wait"))
        .await
        .unwrap();
    let sleep = line(&mut lines(&mut child)).await;
    let held = format!("{}\n{sleep}", child.pid());
    (child, held)
}

/// Writes `what` in `file` whole: in a file beside it, then moved to its
/// name, so that a reader finds `file` whole or not at all.
fn publish(file: &Path, what: &str) {
    let written = file.with_extension("written");
    std::fs::write(&written, what).unwrap();
    std::fs::rename(&written, file).unwrap();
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
