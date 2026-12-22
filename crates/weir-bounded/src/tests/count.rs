//! When a try's limit starts to count, read at given moments: from the
//! try's start, or from when a held count began, kept between the start
//! and the family's limit after it
//! (a-test-halts-a-call-only-once-the-call-has-begun,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).

use std::time::{Duration, Instant};

use crate::{Count, TRY_FOR};

#[test]
fn a_count_by_default_is_from_the_tries_start() {
    let start = Instant::now();
    assert_eq!(Count::default().from(start, start), Some(start));
    Count::default().begin();
    assert_eq!(Count::default(), Count::default());
}

#[test]
fn a_held_count_is_from_when_it_began() {
    let count = Count::held();
    let start = Instant::now();
    assert_eq!(count.from(start, start), None, "a held count counted");
    let clone = count.clone();
    clone.begin();
    let begun = count.from(start, Instant::now()).expect("begun");
    assert!(begun >= start, "{begun:?} before {start:?}");
    clone.begin();
    assert_eq!(count.from(start, Instant::now()), Some(begun), "moved");
    assert_eq!(count, clone);
    assert_ne!(count, Count::held());
    assert_ne!(count, Count::default());
}

#[test]
fn a_count_begun_before_its_try_counts_from_the_tries_start() {
    let count = Count::held();
    count.begin();
    let start = Instant::now() + Duration::from_secs(1);
    assert_eq!(count.from(start, start), Some(start));
}

#[test]
fn a_held_count_never_begun_counts_from_the_familys_limit() {
    let count = Count::held();
    let start = Instant::now();
    let latest = start + TRY_FOR;
    assert_eq!(count.from(start, latest - Duration::from_millis(1)), None);
    assert_eq!(count.from(start, latest), Some(latest));
}
