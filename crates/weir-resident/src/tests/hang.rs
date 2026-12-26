//! The rule of a resident that stands still, on plain times: what it calls a
//! hang and what it does not (resident-ends). No test reads a clock but for
//! the one time that it counts from.

use std::time::Duration;

use tokio::time::Instant;

use crate::hang::{Looks, Seen, Still};

const LIMIT: Duration = Duration::from_secs(60);

/// A resident, its times in seconds from its start.
struct Resident {
    start: Instant,
    looks: Looks,
    seen: Seen,
}

impl Resident {
    fn new() -> Resident {
        let start = Instant::now();
        Resident {
            start,
            looks: Looks::new(LIMIT, start),
            seen: Seen::new(start),
        }
    }

    fn at(&self, seconds: u64) -> Instant {
        self.start + Duration::from_secs(seconds)
    }

    /// Looks every 5 seconds after `from` until `to`, with a mark before
    /// each look where the runtime `marks`. Gives the first hang and when.
    fn runs(&mut self, from: u64, to: u64, marks: bool) -> Option<(u64, Still)> {
        ((from + 5)..=to).step_by(5).find_map(|seconds| {
            let now = self.at(seconds);
            if marks {
                self.seen.marked = now;
            }
            let still = self.looks.look(now, &self.seen)?;
            Some((seconds, still))
        })
    }

    fn begins(&mut self, thing: &str, at: u64) -> u64 {
        let at = self.at(at);
        self.seen.begins(thing.to_string(), "a request", at)
    }
}

fn turn(thing: &str) -> Still {
    Still::Turn {
        thing: thing.to_string(),
        kind: "a request",
        limit: LIMIT,
    }
}

#[test]
fn a_runtime_that_stands_still() {
    let mut resident = Resident::new();
    assert_eq!(resident.runs(0, 100, true), None);
    let still = Still::Runtime(LIMIT);
    assert_eq!(still.to_string(), "the runtime stood still for 60s");
    assert_eq!(resident.runs(100, 300, false), Some((160, still)));
}

#[test]
fn a_turn_that_runs_on_beside_one_that_ended() {
    let mut resident = Resident::new();
    let ended = resident.begins("a", 0);
    resident.begins("b", 10);
    resident.seen.ends(ended);
    let still = turn("b");
    assert_eq!(
        still.to_string(),
        "the queue of `b` stood still: its turn of a request ran for 60s"
    );
    assert_eq!(resident.runs(0, 300, true), Some((70, still)));
}

#[test]
fn a_look_that_comes_late_begins_the_count_again() {
    // A busy computer, and a sleep of an hour on a clock that runs on in it.
    for late in [11, 60 * 60] {
        let mut resident = Resident::new();
        resident.begins("a", 0);
        assert_eq!(resident.runs(0, 55, false), None);
        let woke = 55 + late;
        assert_eq!(resident.looks.look(resident.at(woke), &resident.seen), None);
        let still = Still::Runtime(LIMIT);
        assert_eq!(
            resident.runs(woke, woke + 300, false),
            Some((woke + 60, still))
        );
    }
}

#[test]
fn a_turn_that_waits_for_a_thread() {
    let mut resident = Resident::new();
    let waits = resident.begins("a", 0);
    resident.seen.waits(waits, resident.at(20));
    assert_eq!(resident.runs(0, 1200, true), None);
    resident.seen.goes_on(waits, resident.at(1200));
    // It ran for 20 seconds before it waited.
    assert_eq!(resident.runs(1200, 1500, true), Some((1240, turn("a"))));
}

#[test]
fn a_thing_whose_name_holds_a_secret() {
    let secret = format!("ghp_{}", "a1B2".repeat(9));
    let words = turn(&secret).to_string();
    assert!(!words.contains(&secret), "{words}");
    assert!(words.contains("a request"), "{words}");
}
