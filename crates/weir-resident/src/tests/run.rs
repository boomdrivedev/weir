//! A resident's run, as units in a scratch state folder with no process
//! started: its start against the record of the newest version, its mark,
//! its answer to a client's ask, its end with its one line, and its stop,
//! which writes that line before it stops the resident's tasks. A test
//! that reads a line's time runs the run's clock on a paused
//! current-thread runtime, and each test's log is a shared buffer
//! (resident-versions, resident-ends,
//! an-older-client-never-ends-a-newer-resident,
//! a-resident-writes-why-it-ends,
//! a-rule-over-every-input-is-one-property-test,
//! wrong-input-is-one-table-of-cases-for-each-input).

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use proptest::prelude::*;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::children::sweep::{this, Running};
use crate::kit::{self, Setup};
use crate::run::{ending, files_for, Ask, EndError, Refused, Run, StartError, Why};
use crate::tasks::{Clock, Tasks};
use crate::version::{reach, Newest, Reach, Version};

use super::version::versions;

/// The time at which most tests' runs start.
const FIVE: &str = "2026-12-12T05:00:00Z";

/// The name that the tests' tool gives its resident.
const NAME: &str = "tool host";

/// A log that the test reads back, shared by each run of the test.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Log {
    /// What the log holds.
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    /// The log's lines.
    fn lines(&self) -> Vec<String> {
        self.text().lines().map(str::to_string).collect()
    }

    /// The words of the log's last line, after the time and the name.
    fn last_words(&self) -> String {
        let lines = self.lines();
        let last = lines.last().expect("a line in the log");
        let (_, words) = last
            .split_once(&format!(" {NAME}: "))
            .expect("a line with the name");
        words.to_string()
    }
}

/// Runs `test` on a paused current-thread runtime, with a clock that
/// reads `at` while the test runs.
fn at<T>(at: &str, test: impl FnOnce(Clock) -> T) -> T {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .unwrap();
    let at = OffsetDateTime::parse(at, &Rfc3339).unwrap();
    runtime.block_on(async move { test(Clock::starting(at)) })
}

/// The version that `text` writes, which a test knows is one.
fn v(text: &str) -> Version {
    Version::parse(text).expect("a version")
}

/// A scratch state folder.
fn state() -> tempfile::TempDir {
    tempfile::tempdir().expect("a scratch state folder")
}

/// Writes `text` as the file `name` of `resident/` in `state`.
fn resident_file(state: &Path, name: &str, text: &str) -> PathBuf {
    let folder = state.join("resident");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join(name);
    std::fs::write(&file, text).unwrap();
    file
}

/// Writes the record of `version`, run as `/opt/tool/<version>/bin/tool`.
fn newest(state: &Path, version: &str) -> PathBuf {
    resident_file(
        state,
        "newest",
        &format!(
            "format: weir-newest/1\nversion: {version}\nprogram: /opt/tool/{version}/bin/tool\n"
        ),
    )
}

/// The version that the record in `state` names, or none.
fn recorded(state: &Path) -> Option<Version> {
    Newest::read(state)
        .expect("a record that reads")
        .map(|newest| newest.version)
}

/// Each file of `resident/` in `state`, with what it holds.
fn files(state: &Path) -> BTreeMap<String, String> {
    std::fs::read_dir(state.join("resident"))
        .map(|entries| {
            entries
                .map(|entry| entry.unwrap().path())
                .map(|path| {
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    (name, std::fs::read_to_string(&path).unwrap())
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Starts the run of `version` of the tests' resident in `state`, its
/// log `log`.
fn start(state: &Path, version: &str, clock: Clock, log: &Log) -> Result<Run, StartError> {
    Run::start(state, NAME, version, clock, Box::new(log.clone()))
}

/// A run's end when idle.
fn idle() -> Why {
    Why::Idle(Duration::from_secs(600))
}

#[test]
fn start_a_newer_run_raises_the_record() {
    let state = state();
    let log = Log::default();
    let clock = Clock::system();
    let run = start(state.path(), "0.39.0", clock, &log).unwrap();
    run.end(idle()).unwrap();
    start(state.path(), "0.40.0", clock, &log).unwrap();
    assert_eq!(
        Newest::read(state.path()),
        Ok(Some(Newest {
            version: v("0.40.0"),
            program: Some(std::env::current_exe().unwrap()),
        }))
    );
}

#[test]
fn start_a_prerelease_and_its_release() {
    let state = state();
    let log = Log::default();
    let clock = Clock::system();
    start(state.path(), "0.30.2", clock, &log)
        .unwrap()
        .end(idle())
        .unwrap();
    let bolt = start(state.path(), "0.31.0-bolt.reads-its-store.2", clock, &log).unwrap();
    assert_eq!(
        recorded(state.path()),
        Some(v("0.31.0-bolt.reads-its-store.2")),
        "after the bolt's run starts"
    );
    bolt.end(idle()).unwrap();
    start(state.path(), "0.31.0", clock, &log).unwrap();
    assert_eq!(
        recorded(state.path()),
        Some(v("0.31.0")),
        "after the release's run starts"
    );
}

#[test]
fn start_a_run_of_no_version() {
    let state = state();
    start(state.path(), "dev", Clock::system(), &Log::default()).unwrap();
    assert_eq!(Newest::read(state.path()), Ok(None));
    assert!(
        !Newest::file(state.path()).exists(),
        "a run of no version wrote a record"
    );
}

#[test]
fn start_an_older_run_is_refused() {
    at(FIVE, |clock| {
        let state = state();
        let log = Log::default();
        let file = newest(state.path(), "0.39.0");
        let before = files(state.path());
        let refused = start(state.path(), "0.37.0", clock, &log).unwrap_err();
        let words = format!(
            "0.37.0 is older than 0.39.0, which has run as this resident \
             (/opt/tool/0.39.0/bin/tool): run 0.39.0 or newer, or remove {} \
             to run 0.37.0 on purpose",
            file.display()
        );
        assert!(matches!(refused, StartError::Refused(_)), "{refused:?}");
        assert_eq!(refused.to_string(), format!("starts no resident: {words}"));
        assert_eq!(
            log.lines(),
            [format!(
                "2026-12-12T05:00:00Z {NAME}: starts no resident: {words}"
            )]
        );
        assert_eq!(files(state.path()), before, "a file of the state changed");
    });
}

#[test]
fn start_a_run_of_no_version_is_refused() {
    at(FIVE, |clock| {
        let state = state();
        let log = Log::default();
        let file = newest(state.path(), "0.39.0");
        let before = files(state.path());
        let refused = start(state.path(), "dev", clock, &log).unwrap_err();
        let words = format!(
            "this tool gives no version, so it is older than 0.39.0, which has \
             run as this resident (/opt/tool/0.39.0/bin/tool): run 0.39.0 or \
             newer, or remove {} to run it on purpose",
            file.display()
        );
        assert!(matches!(refused, StartError::Refused(_)), "{refused:?}");
        assert_eq!(refused.to_string(), format!("starts no resident: {words}"));
        assert_eq!(
            log.lines(),
            [format!(
                "2026-12-12T05:00:00Z {NAME}: starts no resident: {words}"
            )]
        );
        assert_eq!(files(state.path()), before, "a file of the state changed");
        assert_eq!(recorded(state.path()), Some(v("0.39.0")));
    });
}

#[test]
fn start_a_prerelease_after_its_release_is_refused() {
    let state = state();
    let file = newest(state.path(), "0.31.0");
    let refused = start(
        state.path(),
        "0.31.0-bolt.reads-its-store.2",
        Clock::system(),
        &Log::default(),
    )
    .unwrap_err();
    assert_eq!(
        refused.to_string(),
        format!(
            "starts no resident: 0.31.0-bolt.reads-its-store.2 is older than \
             0.31.0, which has run as this resident (/opt/tool/0.31.0/bin/tool): \
             run 0.31.0 or newer, or remove {} to run \
             0.31.0-bolt.reads-its-store.2 on purpose",
            file.display()
        )
    );
    assert_eq!(recorded(state.path()), Some(v("0.31.0")));
}

#[test]
fn start_a_person_removes_the_record() {
    let state = state();
    let file = newest(state.path(), "0.39.0");
    std::fs::remove_file(file).unwrap();
    start(state.path(), "0.37.0", Clock::system(), &Log::default()).unwrap();
    assert_eq!(recorded(state.path()), Some(v("0.37.0")));
}

#[test]
fn start_each_record_that_does_not_read() {
    let cases = [
        ("", "it holds no field"),
        (
            "version: 0.39.0\n",
            "its first field is `version`, not `format`",
        ),
        (
            "format: weir-newest/2\nversion: 0.39.0\n",
            "its format is `weir-newest/2`, not `weir-newest/1`",
        ),
        (
            "format: weir-newest/1\nprogram: /opt/tool\n",
            "it names no version",
        ),
        (
            "format: weir-newest/1\nversion: dev\n",
            "its version `dev` is no version",
        ),
    ];
    for (text, why) in cases {
        let state = state();
        let file = resident_file(state.path(), "newest", text);
        let answer = match start(state.path(), "0.39.0", Clock::system(), &Log::default()) {
            Ok(run) => format!("starts {run:?}"),
            Err(error) => error.to_string(),
        };
        assert_eq!(
            answer,
            format!(
                "starts no resident: the record {} does not read: {why}; \
                 remove it to start a resident",
                file.display()
            ),
            "the record {text:?}"
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    }
}

#[test]
fn start_the_mark_of_a_run_that_runs() {
    at(FIVE, |clock| {
        let state = state();
        let _run = start(state.path(), "0.39.0", clock, &Log::default()).unwrap();
        assert_eq!(
            std::fs::read_to_string(state.path().join("resident/run")).unwrap(),
            format!(
                "format: weir-run/1\npid: {}\nversion: 0.39.0\nstarted: 2026-12-12T05:00:00Z\n",
                std::process::id()
            )
        );
    });
}

#[test]
fn start_a_state_folder_that_is_gone() {
    let scratch = state();
    let gone = scratch.path().join("gone");
    match start(&gone, "0.39.0", Clock::system(), &Log::default()) {
        Err(StartError::Io { path, .. }) => assert_eq!(path, gone),
        other => panic!("the start gave {other:?}"),
    }
    assert!(!gone.exists(), "the start made the state folder");
}

proptest! {
    #[test]
    fn start_any_order_of_runs(
        runs in prop::collection::vec(prop::option::of(versions()), 1..10),
    ) {
        let state = state();
        let log = Log::default();
        let mut newest: Option<Version> = None;
        for own in runs {
            let text = own.as_ref().map_or("dev".to_string(), Version::to_string);
            let started = start(state.path(), &text, Clock::system(), &log);
            let refused = match (&own, &newest) {
                (Some(own), Some(newest)) => own < newest,
                (None, Some(_)) => true,
                (_, None) => false,
            };
            prop_assert_eq!(started.is_err(), refused, "the start of {}", text);
            if let Ok(run) = started {
                run.end(idle()).unwrap();
            }
            newest = newest.max(own);
            prop_assert_eq!(recorded(state.path()), newest.clone(), "after the run of {}", text);
        }
    }
}

#[test]
fn end_each_reason_to_end() {
    let cases = [
        (idle(), "ends: idle for 600s"),
        (Why::TakeOver(v("0.40.0")), "ends: 0.40.0 takes over"),
        (
            Why::TakeOver(v("0.31.0-bolt.reads-its-store.2")),
            "ends: 0.31.0-bolt.reads-its-store.2 takes over",
        ),
        (
            Why::Asked {
                version: v("0.39.0"),
                pid: 4242,
            },
            "ends: asked to end by 0.39.0, pid 4242",
        ),
        (
            Why::Signal(nix::sys::signal::Signal::SIGTERM as i32),
            "ends: signal SIGTERM",
        ),
        (
            Why::Error("the store's folder is gone".to_string()),
            "ends: error: the store's folder is gone",
        ),
    ];
    for (why, words) in cases {
        let state = state();
        let log = Log::default();
        let run = start(state.path(), "0.39.0", Clock::system(), &log).unwrap();
        run.end(why.clone()).unwrap();
        assert_eq!(log.last_words(), words, "the end {why:?}");
    }
}

#[test]
fn end_one_line_for_each_run() {
    let state = state();
    let log = Log::default();
    let run = start(state.path(), "0.39.0", Clock::system(), &log).unwrap();
    run.end(idle()).unwrap();
    assert_eq!(log.lines().len(), 1, "{:?}", log.lines());
    assert!(
        !state.path().join("resident/run").exists(),
        "the run's mark is still there"
    );
}

#[test]
fn end_a_lines_form() {
    at("2026-12-12T05:53:31.250Z", |clock| {
        let state = state();
        let log = Log::default();
        let run = start(state.path(), "0.39.0", clock, &log).unwrap();
        run.end(Why::Error("the store's folder\nis gone".to_string()))
            .unwrap();
        assert_eq!(
            log.text(),
            "2026-12-12T05:53:31Z tool host: ends: error: the store's folder is gone\n"
        );
    });
}

/// The bound of each stop, on the test's clock.
const WITHIN: Duration = Duration::from_secs(15);

#[test]
fn start_the_limit_of_open_files_goes_up_and_never_down() {
    assert_eq!(files_for(256, u64::MAX), Some(65_536));
    assert_eq!(files_for(256, 4096), Some(4096));
    assert_eq!(files_for(65_536, u64::MAX), None);
    assert_eq!(files_for(1_048_576, u64::MAX), None);
    assert_eq!(files_for(1024, 1024), None);
}

#[test]
fn end_names_the_process_until_the_next_start() {
    let state = state();
    let log = Log::default();
    at("2026-12-12T05:00:00Z", |clock| {
        let run = start(state.path(), "0.39.0", clock, &log).unwrap();
        assert_eq!(ending(state.path()), None);
        run.end(idle()).unwrap();
        let named = ending(state.path()).expect("the process that ends");
        assert_eq!(named, this(&Running).unwrap());
        // A restart in place keeps the process.
        let _again = start(state.path(), "0.40.0", clock, &log).unwrap();
        assert_eq!(ending(state.path()), None);
    });
}

#[test]
fn end_names_the_process_before_the_resident_drains() {
    let state = state();
    let log = Log::default();
    at("2026-12-12T05:00:00Z", |clock| {
        let run = start(state.path(), "0.39.0", clock, &log).unwrap();
        run.begin_end().unwrap();
        let named = Some(this(&Running).unwrap());
        assert_eq!(ending(state.path()), named);
        // The run goes on until its tool ends it.
        assert_eq!(log.text(), "");
        assert!(files(state.path()).contains_key("run"));
        run.begin_end().unwrap();
        run.end(idle()).unwrap();
        assert_eq!(ending(state.path()), named);
        assert_eq!(log.last_words(), "ends: idle for 600s");
        assert!(!files(state.path()).contains_key("run"));
        // A restart in place keeps the process.
        let _again = start(state.path(), "0.40.0", clock, &log).unwrap();
        assert_eq!(ending(state.path()), None);
    });
}

/// `SIGTERM`, as a run's end names it.
fn sigterm() -> Why {
    Why::Signal(nix::libc::SIGTERM)
}

/// A task of `tasks` that waits, once its stop token is cancelled, for the
/// word that the sender given back sends, and gives what `log` held as the
/// token was cancelled.
fn waits_for_a_word(
    tasks: &Tasks,
    log: &Log,
) -> (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<String>,
) {
    let (word, comes) = tokio::sync::oneshot::channel();
    let log = log.clone();
    let task = tasks.spawn(|stop| async move {
        stop.cancelled().await;
        let held = log.text();
        let _ = comes.await;
        held
    });
    (word, task)
}

/// Stops `run` on `SIGTERM` in a task of its own, once that stop waits.
async fn stopping(run: Run, tasks: &Tasks) -> tokio::task::JoinHandle<crate::run::Stop> {
    let tasks = tasks.clone();
    let stopping = tokio::spawn(async move { run.stop(sigterm(), &tasks, WITHIN).await });
    for _ in 0..16 {
        tokio::task::yield_now().await;
    }
    assert!(!stopping.is_finished(), "the stop did not wait");
    stopping
}

#[test]
fn stop_that_waits_on_a_task() {
    kit::run(Setup::default(), |kit| async move {
        let (log, tasks) = (Log::default(), Tasks::new());
        let run = start(kit.state(), "0.39.0", kit.clock(), &log).unwrap();
        let (word, task) = waits_for_a_word(&tasks, &log);
        let stopping = stopping(run, &tasks).await;
        assert_eq!(log.last_words(), "ends: signal SIGTERM");
        assert!(!files(kit.state()).contains_key("run"), "the mark is there");
        word.send(()).expect("the task waits");
        let stop = stopping.await.unwrap();
        assert!(stop.line.is_ok(), "{stop:?}");
        assert_eq!(stop.tasks, Ok(()));
        let held = task.await.unwrap();
        assert!(
            held.ends_with("ends: signal SIGTERM\n"),
            "the task was stopped before the line: {held:?}"
        );
    });
}

#[test]
fn stop_of_a_resident_killed_meanwhile() {
    kit::run(Setup::default(), |kit| async move {
        let (log, tasks) = (Log::default(), Tasks::new());
        let run = start(kit.state(), "0.39.0", kit.clock(), &log).unwrap();
        let (_word, _task) = waits_for_a_word(&tasks, &log);
        let stopping = stopping(run, &tasks).await;
        // Killed: nothing of the run goes on.
        stopping.abort();
        assert!(stopping.await.unwrap_err().is_cancelled());
        let next = start(kit.state(), "0.39.0", kit.clock(), &log).unwrap();
        assert_eq!(log.lines().len(), 1, "{:?}", log.lines());
        assert_eq!(log.last_words(), "ends: signal SIGTERM");
        next.end(idle()).unwrap();
    });
}

/// A log that takes no write.
struct Full;

impl Write for Full {
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::StorageFull))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn stop_with_a_log_that_does_not_take_the_line() {
    kit::run(Setup::default(), |kit| async move {
        let tasks = Tasks::new();
        let run = Run::start(kit.state(), NAME, "0.39.0", kit.clock(), Box::new(Full)).unwrap();
        let task = tasks.spawn(|stop| async move { stop.cancelled().await });
        let stop = run.stop(sigterm(), &tasks, WITHIN).await;
        assert!(matches!(stop.line, Err(EndError::Log(_))), "{stop:?}");
        assert_eq!(stop.tasks, Ok(()));
        assert!(task.is_finished(), "the task runs on");
    });
}

#[test]
fn last_run_a_run_that_was_killed() {
    at(FIVE, |clock| {
        let state = state();
        let log = Log::default();
        let killed = start(state.path(), "0.39.0", clock, &log).unwrap();
        drop(killed);
        start(state.path(), "0.39.0", clock, &log).unwrap();
        assert_eq!(
            log.lines(),
            [format!(
                "2026-12-12T05:00:00Z {NAME}: the last run, of 0.39.0, pid {}, \
                 started 2026-12-12T05:00:00Z, ended with no line",
                std::process::id()
            )]
        );
    });
}

#[test]
fn last_run_a_run_that_wrote_its_line() {
    let state = state();
    let log = Log::default();
    let run = start(state.path(), "0.39.0", Clock::system(), &log).unwrap();
    run.end(Why::TakeOver(v("0.40.0"))).unwrap();
    start(state.path(), "0.40.0", Clock::system(), &log).unwrap();
    assert_eq!(log.lines().len(), 1, "{:?}", log.lines());
    assert_eq!(log.last_words(), "ends: 0.40.0 takes over");
}

#[test]
fn last_run_a_mark_that_does_not_read() {
    let state = state();
    let log = Log::default();
    resident_file(
        state.path(),
        "run",
        "format: weir-run/2\npid: 4242\nversion: 0.39.0\nstarted: 2026-12-12T05:00:00Z\n",
    );
    start(state.path(), "0.39.0", Clock::system(), &log).unwrap();
    assert_eq!(log.lines().len(), 1, "{:?}", log.lines());
    assert_eq!(
        log.last_words(),
        "the last run ended with no line, and its mark does not read: \
         its format is `weir-run/2`, not `weir-run/1`"
    );
}

#[test]
fn last_run_marks_that_do_not_read() {
    let unread = "the last run ended with no line, and its mark does not read: ";
    let cases = [
        ("", format!("{unread}it holds no field")),
        (
            "pid: 4242\n",
            format!("{unread}its first field is `pid`, not `format`"),
        ),
        (
            "format: weir-run/2\npid: 4242\nstarted: 2026-12-12T05:00:00Z\n",
            format!("{unread}its format is `weir-run/2`, not `weir-run/1`"),
        ),
        (
            "format: weir-run/1\nstarted: 2026-12-12T05:00:00Z\n",
            format!("{unread}it names no pid"),
        ),
        (
            "format: weir-run/1\npid: many\nstarted: 2026-12-12T05:00:00Z\n",
            format!("{unread}its pid `many` is no process id"),
        ),
        (
            "format: weir-run/1\npid: 4242\n",
            format!("{unread}it names no start"),
        ),
        (
            "format: weir-run/1\npid: 4242\nversion: dev\nstarted: 2026-12-12T05:00:00Z\n",
            format!("{unread}its version `dev` is no version"),
        ),
        (
            "format: weir-run/1\npid: 4242\nstarted: 2026-12-12T05:00:00Z\n",
            "the last run, of no version, pid 4242, started 2026-12-12T05:00:00Z, \
             ended with no line"
                .to_string(),
        ),
    ];
    for (text, words) in cases {
        let state = state();
        let log = Log::default();
        resident_file(state.path(), "run", text);
        start(state.path(), "0.39.0", Clock::system(), &log).unwrap();
        assert_eq!(log.last_words(), words, "the mark {text:?}");
    }
}

/// A run of `0.39.0`, which raises the record to `0.39.0`.
fn run_of_0_39(state: &Path) -> Run {
    start(state, "0.39.0", Clock::system(), &Log::default()).unwrap()
}

/// A run of no version, which starts where no record is there and writes
/// none.
fn run_of_no_version(state: &Path) -> Run {
    start(state, "dev", Clock::system(), &Log::default()).unwrap()
}

/// The answer of `run` to `ask`, as text: the refusal's words, or what
/// passes.
fn answered(run: &Run, ask: &Ask) -> String {
    match run.answer(ask) {
        Ok(why) => format!("passes as {why:?}"),
        Err(refused) => refused.to_string(),
    }
}

/// The ask to take over of a client of `version`.
fn take_over(version: &str) -> Ask {
    Ask::TakeOver {
        version: version.to_string(),
    }
}

/// The ask to end of a client of `version`, of the process id `4242`.
fn end(version: &str) -> Ask {
    Ask::End {
        version: version.to_string(),
        pid: 4242,
    }
}

#[test]
fn answer_a_newer_client_takes_over() {
    let state = state();
    let run = run_of_0_39(state.path());
    assert_eq!(recorded(state.path()), Some(v("0.39.0")));
    assert_eq!(
        run.answer(&take_over("0.40.0")),
        Ok(Why::TakeOver(v("0.40.0")))
    );
}

#[test]
fn answer_a_client_of_a_version_takes_over_from_a_resident_of_no_version() {
    let state = state();
    let run = run_of_no_version(state.path());
    assert_eq!(recorded(state.path()), None);
    assert_eq!(
        run.answer(&take_over("0.40.0")),
        Ok(Why::TakeOver(v("0.40.0")))
    );
}

#[test]
fn answer_asks_to_take_over_that_are_refused() {
    let state = state();
    let run = run_of_0_39(state.path());
    let cases = [
        (
            "0.38.0",
            "a take-over by 0.38.0 is refused: it is not newer than 0.39.0",
        ),
        (
            "0.39.0",
            "a take-over by 0.39.0 is refused: it is not newer than 0.39.0",
        ),
    ];
    for (client, words) in cases {
        assert_eq!(
            answered(&run, &take_over(client)),
            words,
            "the client {client}"
        );
    }
}

#[test]
fn answer_a_client_of_no_version_asks_to_take_over() {
    let words = "a take-over by a client of no version is refused: \
                 a client that gives no version takes over from no resident";
    let versioned = state();
    let run = run_of_0_39(versioned.path());
    assert_eq!(answered(&run, &take_over("dev")), words, "of 0.39.0");
    let bare = state();
    let run = run_of_no_version(bare.path());
    assert_eq!(answered(&run, &take_over("dev")), words, "of no version");
}

#[test]
fn answer_an_older_client_asks_a_newer_resident_to_end() {
    let state = state();
    let run = run_of_0_39(state.path());
    assert_eq!(
        answered(&run, &end("0.37.0")),
        "an end asked by 0.37.0, pid 4242, is refused: it is older than 0.39.0"
    );
}

#[test]
fn answer_a_client_of_no_version_asks_to_end() {
    let words = "an end asked by a client of no version, pid 4242, is refused: \
                 a client that gives no version ends no resident";
    let versioned = state();
    let run = run_of_0_39(versioned.path());
    assert_eq!(answered(&run, &end("dev")), words, "of 0.39.0");
    let bare = state();
    let run = run_of_no_version(bare.path());
    assert_eq!(answered(&run, &end("dev")), words, "of no version");
}

#[test]
fn answer_clients_whose_ask_to_end_passes() {
    let state = state();
    let run = run_of_0_39(state.path());
    assert_eq!(recorded(state.path()), Some(v("0.39.0")));
    for client in ["0.39.0", "0.40.0"] {
        assert_eq!(
            run.answer(&end(client)),
            Ok(Why::Asked {
                version: v(client),
                pid: 4242,
            }),
            "the client {client} of 0.39.0"
        );
    }
    let bare = self::state();
    let run = run_of_no_version(bare.path());
    assert_eq!(
        run.answer(&end("0.40.0")),
        Ok(Why::Asked {
            version: v("0.40.0"),
            pid: 4242,
        }),
        "the client 0.40.0 of no version"
    );
}

/// Writes the record of `record` in `state` after a run's start, or
/// removes the record where `record` is none.
fn rerecord(state: &Path, record: Option<&Version>) {
    match record {
        Some(record) => {
            newest(state, &record.to_string());
        }
        None => match std::fs::remove_file(Newest::file(state)) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => panic!("the record was not removed: {error}"),
        },
    }
}

proptest! {
    #[test]
    fn older_every_older_client(
        client in versions(),
        resident in versions(),
        record in prop::option::of(versions()),
    ) {
        prop_assume!(client < resident);
        let state = state();
        if let Some(record) = record.as_ref().filter(|record| **record <= resident) {
            newest(state.path(), &record.to_string());
        }
        let run = start(state.path(), &resident.to_string(), Clock::system(), &Log::default())
            .expect("a run of the newest version");
        rerecord(state.path(), record.as_ref());
        let (client, resident) = (client.to_string(), resident.to_string());
        prop_assert_eq!(reach(state.path(), &client, Some(&resident)), Reach::Use);
        prop_assert!(
            matches!(run.answer(&take_over(&client)), Err(Refused::TakeOver { .. })),
            "{} took over from {}", client, resident
        );
        prop_assert!(
            matches!(run.answer(&end(&client)), Err(Refused::End { .. })),
            "{} ended {}", client, resident
        );
    }

    #[test]
    fn older_every_client_of_no_version(
        resident in prop::option::of(versions()),
        record in prop::option::of(versions()),
    ) {
        let state = state();
        let resident = resident.as_ref().map_or("dev".to_string(), Version::to_string);
        let run = start(state.path(), &resident, Clock::system(), &Log::default())
            .expect("a run where no record is there");
        rerecord(state.path(), record.as_ref());
        prop_assert_eq!(reach(state.path(), "dev", Some(&resident)), Reach::Use);
        prop_assert_eq!(
            run.answer(&take_over("dev")),
            Err(Refused::TakeOverByNoVersion),
            "no version took over from {}", resident
        );
        prop_assert_eq!(
            run.answer(&end("dev")),
            Err(Refused::EndByNoVersion { pid: 4242 }),
            "no version ended {}", resident
        );
    }
}
