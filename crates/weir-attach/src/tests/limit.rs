//! Each request stops at its timeout, a halted call sends nothing, a halt
//! ends a try in flight, and no call is sent twice
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
//! an-in-process-call-to-a-remote-reads-its-halt-before-its-try,
//! a-halt-can-be-awaited-on-tokios-notify). A halt set mid-call is set
//! from a thread of the test's own.

use std::net::TcpListener;
use std::time::{Duration, Instant};

use weir_bounded::Halt;

use super::calls::TIME;
use super::key::rfc_8032_key;
use super::statement::example;
use super::worker::{Answer, Worker};
use crate::calls::ask_sync_token;
use crate::policy::Policy;
use crate::{CallError, Failure, Origin};

/// Asks for a sync token at `origin`, with each try's timeout set to
/// `limit`, under `policy`.
async fn ask(origin: &str, halt: &Halt, limit: Duration, policy: &Policy) -> CallError {
    let origin = Origin::read(origin).unwrap();
    ask_sync_token(
        &example(),
        &origin,
        &rfc_8032_key(),
        "test_atlas",
        TIME,
        halt,
        limit,
        policy,
    )
    .await
    .unwrap_err()
}

#[tokio::test]
async fn a_worker_that_never_answers() {
    let worker = Worker::start(vec![Answer::Silent]);
    let limit = Duration::from_millis(300);
    let began = Instant::now();
    let error = ask(
        &worker.origin,
        &Halt::default(),
        limit,
        &Policy::fixed(1, Duration::ZERO),
    )
    .await;
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "{:?}",
        began.elapsed()
    );
    assert_eq!(error.failure(), Some(&Failure::Stopped { limit }));
    assert_eq!(
        error.to_string(),
        weir_bounded::stopped("the sync token call", &worker.origin, limit)
    );
    assert!(error.to_string().contains("300ms"), "{error}");
    assert_eq!(worker.connections(), 1, "the call was tried again");
}

#[tokio::test]
async fn a_halted_call() {
    let worker = Worker::start(vec![Answer::Silent]);
    let halt = Halt::default();
    halt.halt();
    let error = ask(
        &worker.origin,
        &halt,
        Duration::from_secs(5),
        &Policy::default(),
    )
    .await;
    assert_eq!(error.failure(), Some(&Failure::Halted));
    assert_eq!(
        error.to_string(),
        weir_bounded::halted("the sync token call", &worker.origin)
    );
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

#[tokio::test]
async fn a_halt_during_a_try() {
    let worker = Worker::start(vec![Answer::Silent]);
    let halt = Halt::default();
    let setter = halt.clone();
    let thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        setter.halt();
        Instant::now()
    });
    let error = ask(
        &worker.origin,
        &halt,
        Duration::from_secs(30),
        &Policy::default(),
    )
    .await;
    let ended = Instant::now();
    let set = thread.join().unwrap();
    assert!(
        ended.saturating_duration_since(set) < Duration::from_secs(1),
        "the call ended {:?} after the halt",
        ended.saturating_duration_since(set)
    );
    assert_eq!(error.failure(), Some(&Failure::Halted), "{error:?}");
    assert_eq!(
        error.to_string(),
        weir_bounded::halted("the sync token call", &worker.origin)
    );
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(worker.connections(), 1, "a second connection was made");
}

#[tokio::test]
async fn no_worker_at_the_origin() {
    let origin = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", listener.local_addr().unwrap())
    };
    let error = ask(
        &origin,
        &Halt::default(),
        Duration::from_secs(5),
        &Policy::fixed(1, Duration::ZERO),
    )
    .await;
    assert!(
        matches!(error.failure(), Some(Failure::Unreached(_))),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(words.contains("the sync token call"), "{words}");
    assert!(words.contains(&origin), "{words}");
    assert!(words.contains("did not reach the Worker"), "{words}");
}
