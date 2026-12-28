//! A resident whose runtime stands still ends itself, with its line in its
//! log, and one whose store LiveStore shuts by itself goes on (resident-ends).
//! The test binary runs again as the resident.

use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Barrier};
use std::time::Duration;

use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, Table};
use serde::{Deserialize, Serialize};
use weir_resident::check::Spoken;
use weir_resident::children::{Call, Halt};
use weir_resident::kit::{self, Setup};
use weir_resident::run::{Run, Why};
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

/// The variable that names the state folder of the resident whose store
/// closes.
const CLOSES: &str = "WEIR_RESIDENT_TEST_CLOSES";

/// The test that the test binary runs as that resident.
const GOES_ON: &str = "hang::a_resident_whose_store_closes";

/// An event whose materializer fails, for which LiveStore shuts its store.
#[derive(livestore_schema::Event, Serialize, Deserialize, Clone, Debug)]
#[event(name = "v1.Broke")]
struct Broke {
    id: String,
}

#[test]
fn a_resident_whose_store_closes_by_itself_says_so_and_goes_on() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let state = kit.state().join("closes");
        std::fs::create_dir(&state).unwrap();
        let mut resident = Command::new(std::env::current_exe().unwrap());
        resident
            .args(["--exact", GOES_ON, "--ignored", "--test-threads=1"])
            .env(CLOSES, &state);
        let call = Call::new("a resident whose store closes", resident, kit::LIMIT);
        let ended = children.output(call, &Halt::default()).await.unwrap();
        assert_eq!(ended.status.unwrap().code(), Some(0), "{ended:?}");
        let log = std::fs::read_to_string(state.join("log")).unwrap();
        println!("the log: {log}");
        let (closed, ends) = log.split_once('\n').unwrap();
        let (_, closed) = closed.split_once(' ').unwrap();
        assert!(
            closed.starts_with(
                "tool host: the store kit_local is closed, as LiveStore shut it by itself: "
            ),
            "{log}"
        );
        assert!(
            closed.ends_with("the event breaks; it stays closed until the resident starts again"),
            "{log}"
        );
        assert!(ends.ends_with("tool host: ends: idle for 1s\n"), "{log}");
    });
}

#[test]
#[ignore = "a helper of the test above, run by it alone"]
fn a_resident_whose_store_closes() {
    let Some(state) = std::env::var_os(CLOSES).map(std::path::PathBuf::from) else {
        return;
    };
    let log = std::fs::File::create(state.join("log")).unwrap();
    let clock = Clock::system();
    let run = Run::start(&state, "tool host", "0.1.0", clock, Box::new(log)).unwrap();
    kit::run(Setup::default(), |kit| async move {
        let schema = Schema::builder()
            .table(Table::new("broke").column(Column::text("id").primary_key()))
            .materialize::<Broke, _>(|_, _| {
                Err::<SqlStatement, _>(MaterializeError::Other("the event breaks".to_string()))
            });
        let spoken = Spoken {
            names: &["v1.Broke"],
            checker: |name| {
                let version = weir_instance::Version {
                    number: 1,
                    shared: None,
                    files: &[("Broke", "{}")],
                };
                weir_instance::checker(&[version], name)
            },
            makers: &[],
        };
        let store = kit.store(schema, spoken).await;
        let broke = Broke {
            id: "1".to_string(),
        };
        store.commit(vec![broke.into()]).await.unwrap_err();
        while !has_line(&state.join("log")) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(store.closed().is_some());
    });
    run.end(Why::Idle(Duration::from_secs(1))).unwrap();
}

/// Whether the log at `log` has a whole line.
fn has_line(log: &Path) -> bool {
    std::fs::read_to_string(log).is_ok_and(|log| log.ends_with('\n'))
}
