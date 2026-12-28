//! The crate's unit tests, each named for its scenario
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::time::Duration;

use crate::{parse_duration, DurationError, DurationOptions};

mod form;
mod names;
mod refusals;

/// Options from `least` to `greatest`, each in seconds.
fn limits(least: Option<u64>, greatest: Option<u64>) -> DurationOptions {
    let mut options = DurationOptions::new();
    if let Some(least) = least {
        options = options.min(Duration::from_secs(least));
    }
    if let Some(greatest) = greatest {
        options = options.max(Duration::from_secs(greatest));
    }
    options
}

/// The seconds that `text` reads as.
fn read(text: &str, options: &DurationOptions) -> u64 {
    let time = parse_duration(text, options).unwrap_or_else(|error| panic!("{text:?}: {error}"));
    assert_eq!(time.subsec_nanos(), 0);
    time.as_secs()
}

fn refused(text: &str, options: &DurationOptions) -> DurationError {
    match parse_duration(text, options) {
        Ok(time) => panic!("{text:?} reads as {time:?}"),
        Err(error) => error,
    }
}
