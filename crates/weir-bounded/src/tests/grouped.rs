//! A group of calls in its caller's process ends at one limit or its
//! caller's halt, whatever number of calls it holds, on a paused clock
//! (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).

use std::cell::RefCell;
use std::future::Future;
use std::time::Duration;

use tokio::time::{sleep, Instant};

use crate::{grouped, Halt, Stopped, TRY_FOR};

/// What became of each call of a group, in order.
#[derive(Default)]
struct Calls(RefCell<Vec<String>>);

/// A call in flight, which says that it was dropped where it did not end.
struct InFlight<'a> {
    calls: &'a Calls,
    name: &'static str,
    ended: bool,
}

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        let end = if self.ended { "ended" } else { "dropped" };
        self.calls.say(self.name, end);
    }
}

impl Calls {
    fn say(&self, name: &str, what: &str) {
        self.0.borrow_mut().push(format!("{name} {what}"));
    }

    fn said(&self) -> Vec<String> {
        self.0.borrow().clone()
    }

    /// One call, which takes `takes`.
    async fn call(&self, name: &'static str, takes: Duration) {
        self.say(name, "began");
        let mut call = InFlight {
            calls: self,
            name,
            ended: false,
        };
        sleep(takes).await;
        call.ended = true;
    }

    /// Three calls in a row, each of which takes `takes`.
    async fn three(&self, takes: Duration) -> u32 {
        for name in ["first", "second", "third"] {
            self.call(name, takes).await;
        }
        3
    }
}

/// Runs `test` on a runtime of one thread whose clock is paused.
fn paused<T>(test: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("a runtime")
        .block_on(test)
}

#[test]
fn three_calls_that_together_pass_the_limit() {
    paused(async {
        let (calls, begun) = (Calls::default(), Instant::now());
        let three = calls.three(Duration::from_secs(20));
        let ended = grouped(three, sleep(TRY_FOR), &Halt::default()).await;
        assert_eq!(ended, Err(Stopped::AtLimit));
        assert_eq!(begun.elapsed(), TRY_FOR);
        assert_eq!(
            calls.said(),
            [
                "first began",
                "first ended",
                "second began",
                "second dropped"
            ]
        );
    });
}

#[test]
fn a_group_that_ends_within_its_limit() {
    paused(async {
        let (calls, begun) = (Calls::default(), Instant::now());
        let three = calls.three(Duration::from_secs(5));
        let ended = grouped(three, sleep(TRY_FOR), &Halt::default()).await;
        assert_eq!(ended, Ok(3));
        assert_eq!(begun.elapsed(), Duration::from_secs(15));
    });
}

#[test]
fn a_halt_during_a_group() {
    paused(async {
        let (calls, halt) = (Calls::default(), Halt::default());
        let three = calls.three(Duration::from_secs(5));
        let halts = async {
            while !calls.said().contains(&"second began".to_string()) {
                sleep(Duration::from_secs(1)).await;
            }
            halt.halt();
        };
        let (ended, ()) = tokio::join!(grouped(three, sleep(TRY_FOR), &halt), halts);
        assert_eq!(ended, Err(Stopped::Halted));
        assert_eq!(
            calls.said(),
            [
                "first began",
                "first ended",
                "second began",
                "second dropped"
            ]
        );
    });
}

#[test]
fn a_group_begun_with_its_halt_set() {
    paused(async {
        let (calls, halt) = (Calls::default(), Halt::default());
        halt.halt();
        let three = calls.three(Duration::from_secs(5));
        let ended = grouped(three, sleep(TRY_FOR), &halt).await;
        assert_eq!(ended, Err(Stopped::Halted));
        assert!(calls.said().is_empty(), "{:?}", calls.said());
    });
}
