//! The family's limit and grace, and a stopped or halted call's words
//! (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).

use std::time::Duration;

use crate::{halted, span, stopped, GRACE, TRY_FOR};

#[test]
fn a_stopped_calls_words_name_its_call_remote_and_limit() {
    assert_eq!(
        stopped("git fetch", "origin", TRY_FOR),
        "git fetch with origin was still going after 30s, the most a try may take, and was stopped"
    );
}

#[test]
fn a_halted_calls_words_name_its_call_and_remote() {
    assert_eq!(
        halted("git fetch", "origin"),
        "git fetch with origin was stopped as its caller asked"
    );
}

#[test]
fn a_limit_is_said_in_seconds_or_milliseconds() {
    assert_eq!(span(Duration::from_secs(30)), "30s");
    assert_eq!(span(Duration::from_millis(300)), "300ms");
}

#[test]
fn the_limit_and_grace_are_the_familys() {
    assert_eq!(TRY_FOR, Duration::from_secs(30));
    assert_eq!(GRACE, Duration::from_secs(2));
}
