//! A resident whose runtime stands still ends itself, with its line in its
//! log (resident-ends). The test binary runs again as the resident.

use std::process::Command;
use std::sync::{Arc, Barrier};
use std::time::Duration;

use weir_resident::children::{Call, Halt};
use weir_resident::kit::{self, Setup};
use weir_resident::run::Run;
use weir_resident::tasks::{self, Clock};

/// The variable that names the state folder of the resident that hangs.
const HANGS: &str = "WEIR_RESIDENT_TEST_HANGS";

/// The test that the test binary runs as that resident.
const RESIDENT: &str = "hang::a_resident_that_hangs";

#[test]
fn a_resident_that_hangs_writes_its_line_and_ends() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let state = kit.state().join("hangs");
        std::fs::create_dir(&state).unwrap();
        let mut resident = Command::new(std::env::current_exe().unwrap());
        resident
            .args(["--exact", RESIDENT, "--ignored", "--test-threads=1"])
            .env(HANGS, &state);
        let call = Call::new("a resident that hangs", resident, kit::LIMIT);
        let ended = children.output(call, &Halt::default()).await.unwrap();
        assert_eq!(ended.stopped, None);
        assert_eq!(ended.status.unwrap().code(), Some(1), "{ended:?}");
        let log = std::fs::read_to_string(state.join("log")).unwrap();
        println!("the log's line: {log}");
        let (at, words) = log.split_once(' ').unwrap();
        assert!(at.ends_with('Z'), "{log}");
        assert_eq!(
            words,
            "tool host: ends: error: the runtime stood still for 3s\n"
        );
        assert!(
            !state.join("resident/run").exists(),
            "the next start would say that the run left no line"
        );
    });
}

#[test]
#[ignore = "a helper of the test above, run by it alone"]
fn a_resident_that_hangs() {
    let Some(state) = std::env::var_os(HANGS).map(std::path::PathBuf::from) else {
        return;
    };
    kit::hangs_after(Duration::from_secs(3));
    let log = std::fs::File::create(state.join("log")).unwrap();
    let clock = Clock::system();
    let _run = Run::start(&state, "tool host", "0.1.0", clock, Box::new(log)).unwrap();
    let runtime = tasks::runtime(1).unwrap();
    // Each of the runtime's threads waits for one more than there are.
    let threads = runtime.metrics().num_workers();
    let never = Arc::new(Barrier::new(threads + 1));
    for _ in 0..threads {
        let never = never.clone();
        runtime.spawn(async move { never.wait() });
    }
    std::thread::sleep(kit::LIMIT);
}
