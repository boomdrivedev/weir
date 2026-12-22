//! A resident's tasks stop under one token and one tracker; the core's
//! calls run on the bounded blocking pool; a caught core call returns its
//! panic as a message; a stop halts each core call and waits no longer
//! than its bound; and the resident's clock advances with tokio's
//! (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate,
//! a-core-call-can-answer-its-panic-as-words). Every test runs in the kit,
//! on its paused clock and within its time limit, except the test of the
//! multi-threaded runtime, which enforces its own limit on the system
//! clock.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::kit::{self, Setup};
use crate::tasks::{StillRunning, Tasks};

/// The bound of each stop, on the test's clock.
const WITHIN: Duration = Duration::from_secs(15);

/// A task that runs until its stop token is cancelled.
async fn until_stopped(stop: tokio_util::sync::CancellationToken) {
    stop.cancelled().await;
}

mod stop {
    use super::*;

    #[test]
    fn ends_every_task_and_waits_for_each() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let ended = Arc::new(AtomicUsize::new(0));
            for _ in 0..3 {
                let ended = ended.clone();
                tasks.spawn(|stop| async move {
                    stop.cancelled().await;
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    ended.fetch_add(1, Ordering::SeqCst);
                });
            }
            assert_eq!(tasks.stop(WITHIN).await, Ok(()));
            assert_eq!(ended.load(Ordering::SeqCst), 3);
        });
    }

    #[test]
    fn of_one_scope_ends_its_tasks_alone() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let a = tasks.scope();
            let b = tasks.scope();
            let of_a = a.spawn(until_stopped);
            let of_b = b.spawn(until_stopped);
            assert_eq!(a.stop(WITHIN).await, Ok(()));
            assert!(of_a.is_finished(), "the task of `a` runs on");
            assert!(!of_b.is_finished(), "the task of `b` ended");
            assert!(!tasks.token().is_cancelled());
            assert_eq!(tasks.stop(WITHIN).await, Ok(()));
        });
    }

    #[test]
    fn of_the_resident_ends_every_scope() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let of_a = tasks.scope().spawn(until_stopped);
            let of_b = tasks.scope().spawn(until_stopped);
            assert_eq!(tasks.stop(WITHIN).await, Ok(()));
            assert!(of_a.is_finished(), "the task of `a` runs on");
            assert!(of_b.is_finished(), "the task of `b` runs on");
        });
    }

    #[test]
    fn a_core_call_that_ignores_its_halt() {
        kit::run(Setup::default(), |kit| async move {
            let tasks = Tasks::new();
            let (answer, answered) = std::sync::mpsc::channel::<u32>();
            let (started, starts) = tokio::sync::oneshot::channel();
            let call = tokio::spawn({
                let tasks = tasks.clone();
                async move {
                    tasks
                        .core(move |_| {
                            let _ = started.send(());
                            answered.recv().expect("an answer")
                        })
                        .await
                }
            });
            starts.await.expect("the call starts");
            let begun = kit.clock().elapsed();
            let stopping = tokio::spawn({
                let tasks = tasks.clone();
                async move { tasks.stop(WITHIN).await }
            });
            for _ in 0..16 {
                tokio::task::yield_now().await;
            }
            // A core call that runs holds the paused clock still, so the
            // test moves it.
            tokio::time::advance(WITHIN).await;
            let left = stopping.await.expect("the stop").expect_err("a call runs");
            assert_eq!(kit.clock().elapsed() - begun, WITHIN);
            assert_eq!(
                left,
                StillRunning {
                    count: 1,
                    within: WITHIN
                }
            );
            assert!(left.to_string().contains("15s"), "{left}");
            assert!(!call.is_finished(), "the call ended");
            answer.send(7).expect("the call waits");
            assert_eq!(call.await.expect("the call"), 7);
        });
    }

    #[test]
    fn a_task_that_ignores_its_stop() {
        kit::run(Setup::default(), |kit| async move {
            let tasks = Tasks::new();
            let ignores = [0, 1].map(|_| tasks.spawn(|_stop| std::future::pending::<()>()));
            let ends = tasks.spawn(until_stopped);
            let begun = kit.clock().elapsed();
            let left = tasks.stop(WITHIN).await.expect_err("two tasks run");
            assert_eq!(kit.clock().elapsed() - begun, WITHIN);
            assert_eq!(left.count, 2, "{left}");
            assert!(ends.is_finished(), "the task that ends at its stop runs on");
            for task in ignores {
                task.abort();
            }
        });
    }
}

/// A core call's halt follows the stop of its scope.
mod halted {
    use tokio::sync::oneshot;
    use weir_bounded::Halt;

    use super::*;

    /// A core call that says it has started, with its halt, and waits until
    /// the halt is set.
    fn until_halted(started: oneshot::Sender<Halt>) -> impl FnOnce(&Halt) -> u32 {
        move |halt| {
            let _ = started.send(halt.clone());
            while !halt.halted() {
                std::thread::sleep(Duration::from_millis(1));
            }
            7
        }
    }

    #[test]
    fn a_core_call_that_waits_on_its_halt() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let (one, one_starts) = oneshot::channel();
            let (other, other_starts) = oneshot::channel();
            let call = tokio::spawn({
                let tasks = tasks.clone();
                async move { tasks.core(until_halted(one)).await }
            });
            let caught = tokio::spawn({
                let tasks = tasks.clone();
                async move { tasks.core_caught(until_halted(other)).await }
            });
            one_starts.await.expect("the call starts");
            other_starts.await.expect("the caught call starts");
            assert_eq!(tasks.stop(WITHIN).await, Ok(()));
            assert_eq!(call.await.expect("the call"), 7);
            assert_eq!(caught.await.expect("the caught call"), Ok(7));
        });
    }

    #[test]
    fn a_stop_of_one_scope_halts_its_calls_alone() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let (a, b) = (tasks.scope(), tasks.scope());
            let mut halts = Vec::new();
            for scope in [&a, &b] {
                let (started, starts) = oneshot::channel();
                let scope = scope.clone();
                tokio::spawn(async move { scope.core(until_halted(started)).await });
                halts.push(starts.await.expect("the call starts"));
            }
            assert_eq!(a.stop(WITHIN).await, Ok(()));
            assert!(halts[0].halted(), "the halt of the call of `a` is not set");
            assert!(!halts[1].halted(), "the halt of the call of `b` is set");
            assert_eq!(tasks.stop(WITHIN).await, Ok(()));
            assert!(halts[1].halted(), "the resident's stop set no halt");
        });
    }

    #[test]
    fn a_core_call_whose_caller_has_dropped() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let (started, starts) = oneshot::channel();
            let caller = tokio::spawn({
                let tasks = tasks.clone();
                async move { tasks.core(until_halted(started)).await }
            });
            let halt = starts.await.expect("the call starts");
            caller.abort();
            assert!(caller.await.expect_err("the caller drops").is_cancelled());
            assert!(!halt.halted(), "the halt was set before the stop");
            assert_eq!(tasks.stop(WITHIN).await, Ok(()));
            assert!(halt.halted(), "the halt is not set");
        });
    }
}

mod core {
    use super::*;

    #[test]
    fn holds_the_stop_until_it_answers() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let (answer, answered) = std::sync::mpsc::channel::<u32>();
            let (started, starts) = tokio::sync::oneshot::channel();
            let call = tokio::spawn({
                let tasks = tasks.clone();
                async move {
                    tasks
                        .core(move |_| {
                            let _ = started.send(());
                            answered.recv().expect("an answer")
                        })
                        .await
                }
            });
            starts.await.expect("the call starts");
            let stopping = tokio::spawn({
                let tasks = tasks.clone();
                async move { tasks.stop(WITHIN).await }
            });
            for _ in 0..16 {
                tokio::task::yield_now().await;
            }
            assert!(
                !stopping.is_finished(),
                "the stop did not wait for the call"
            );
            answer.send(7).expect("the call waits");
            assert_eq!(stopping.await.expect("the stop"), Ok(()));
            assert_eq!(call.await.expect("the call"), 7);
        });
    }

    #[test]
    fn a_panic_reaches_the_caller() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let caught = tokio::spawn(async move {
                tasks
                    .core(|_| -> u32 { panic!("the core's own words") })
                    .await
            })
            .await
            .expect_err("the caller panics");
            let payload = caught.into_panic();
            assert_eq!(
                payload.downcast_ref::<&str>(),
                Some(&"the core's own words")
            );
        });
    }
}

mod core_caught {
    use super::*;

    #[test]
    fn gives_a_panic_back_as_its_words_and_the_next_call_runs() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let panicked = tasks
                .core_caught(|_| -> u32 { panic!("the core's own words") })
                .await
                .expect_err("the call panics");
            assert_eq!(panicked.words(), Some("the core's own words"));
            assert_eq!(
                panicked.to_string(),
                "the core call panicked: the core's own words"
            );
            let words = String::from("a string's words");
            let panicked = tasks
                .core_caught(move |_| -> u32 { std::panic::panic_any(words) })
                .await
                .expect_err("the call panics");
            assert_eq!(panicked.words(), Some("a string's words"));
            assert_eq!(tasks.core_caught(|_| 7_u32).await, Ok(7));
            assert_eq!(tasks.stop(WITHIN).await, Ok(()));
        });
    }

    #[test]
    fn says_where_a_panic_had_no_words() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let panicked = tasks
                .core_caught(|_| -> u32 { std::panic::panic_any(7_u32) })
                .await
                .expect_err("the call panics");
            assert_eq!(panicked.words(), None);
            assert_eq!(panicked.to_string(), "the core call panicked with no words");
            assert_eq!(tasks.stop(WITHIN).await, Ok(()));
        });
    }

    #[test]
    fn holds_the_stop_until_it_answers() {
        kit::run(Setup::default(), |_| async {
            let tasks = Tasks::new();
            let (answer, answered) = std::sync::mpsc::channel::<u32>();
            let (started, starts) = tokio::sync::oneshot::channel();
            let call = tokio::spawn({
                let tasks = tasks.clone();
                async move {
                    tasks
                        .core_caught(move |_| {
                            let _ = started.send(());
                            answered.recv().expect("an answer")
                        })
                        .await
                }
            });
            starts.await.expect("the call starts");
            let stopping = tokio::spawn({
                let tasks = tasks.clone();
                async move { tasks.stop(WITHIN).await }
            });
            for _ in 0..16 {
                tokio::task::yield_now().await;
            }
            assert!(
                !stopping.is_finished(),
                "the stop did not wait for the call"
            );
            answer.send(7).expect("the call waits");
            assert_eq!(stopping.await.expect("the stop"), Ok(()));
            assert_eq!(call.await.expect("the call"), Ok(7));
        });
    }
}

mod runtime {
    use std::sync::mpsc::RecvTimeoutError;
    use std::sync::{Condvar, Mutex};

    use super::*;

    /// State shared by the calls: how many have started, how many are
    /// running, the most that ran at once, and the releases given to
    /// waiting calls.
    #[derive(Default)]
    struct Calls {
        state: Mutex<Counts>,
        moved: Condvar,
    }

    #[derive(Default)]
    struct Counts {
        started: usize,
        running: usize,
        most: usize,
        releases: usize,
    }

    impl Calls {
        /// One call: it starts, waits for a release, and ends.
        fn call(&self) {
            let mut counts = self.state.lock().unwrap();
            counts.started += 1;
            counts.running += 1;
            counts.most = counts.most.max(counts.running);
            self.moved.notify_all();
            while counts.releases == 0 {
                counts = self.moved.wait(counts).unwrap();
            }
            counts.releases -= 1;
            counts.running -= 1;
        }

        /// Waits until `count` calls have started, then releases one.
        fn release_after(&self, count: usize) {
            let mut counts = self.state.lock().unwrap();
            while counts.started < count {
                counts = self.moved.wait(counts).unwrap();
            }
            counts.releases += 1;
            self.moved.notify_all();
        }
    }

    /// Runs `test` on its own thread, and fails if it is still running
    /// after the kit's [`kit::LIMIT`] on the system clock.
    fn within_the_limit(test: impl FnOnce() + Send + 'static) {
        let (done, ended) = std::sync::mpsc::channel();
        let running = std::thread::spawn(move || {
            test();
            let _ = done.send(());
        });
        match ended.recv_timeout(kit::LIMIT) {
            Ok(()) => running.join().expect("the test"),
            Err(RecvTimeoutError::Disconnected) => {
                if let Err(panic) = running.join() {
                    std::panic::resume_unwind(panic);
                }
            }
            Err(RecvTimeoutError::Timeout) => panic!(
                "the test was still running at its limit of {}",
                weir_bounded::span(kit::LIMIT)
            ),
        }
    }

    #[test]
    fn runs_at_most_its_bound_of_core_calls() {
        within_the_limit(|| {
            let calls = Arc::new(Calls::default());
            let releaser = calls.clone();
            let releasing = std::thread::spawn(move || {
                for count in [2, 3, 4, 4] {
                    releaser.release_after(count);
                }
            });
            let runtime = crate::tasks::runtime(2).unwrap();
            runtime.block_on(async {
                let tasks = Tasks::new();
                let running: Vec<_> = (0..4)
                    .map(|_| {
                        let (tasks, calls) = (tasks.clone(), calls.clone());
                        tokio::spawn(async move { tasks.core(move |_| calls.call()).await })
                    })
                    .collect();
                for call in running {
                    call.await.expect("a call");
                }
                assert_eq!(tasks.stop(WITHIN).await, Ok(()));
            });
            drop(runtime);
            releasing.join().expect("the releases");
            assert_eq!(calls.state.lock().unwrap().most, 2);
        });
    }

    #[test]
    fn a_runtime_dropped_while_a_core_call_is_blocked() {
        within_the_limit(|| {
            let (word, comes) = std::sync::mpsc::channel::<()>();
            let (ended, ends) = std::sync::mpsc::channel::<()>();
            let (started, starts) = std::sync::mpsc::channel::<()>();
            let runtime = crate::tasks::runtime(2).unwrap();
            let tasks = Tasks::new();
            runtime.spawn(async move {
                tasks
                    .core(move |_| {
                        let _ = started.send(());
                        comes.recv().expect("the word comes after the drop");
                        let _ = ended.send(());
                    })
                    .await;
            });
            starts.recv().expect("the call starts");
            drop(runtime);
            assert!(ends.try_recv().is_err(), "the call ended before its word");
            word.send(()).expect("the call still waits");
            ends.recv().expect("the call ends at its word");
        });
    }
}

mod clock {
    use time::OffsetDateTime;

    use super::*;
    use crate::tasks::Clock;

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600;

    #[test]
    fn moves_with_tokios_clock() {
        kit::run(Setup::default(), |_| async {
            let start = OffsetDateTime::from_unix_timestamp(NEW_YEAR).unwrap();
            let clock = Clock::starting(start);
            tokio::time::advance(Duration::from_secs(90)).await;
            assert_eq!(
                clock.now(),
                OffsetDateTime::from_unix_timestamp(NEW_YEAR + 90).unwrap()
            );
        });
    }
}
