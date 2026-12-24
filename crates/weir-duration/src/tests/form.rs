//! The form of a length of time and the limits of a key
//! (a-length-of-time-is-a-whole-number-and-one-unit).

use std::panic::catch_unwind;
use std::time::Duration;

use proptest::prelude::*;

use super::{limits, read, refused};
use crate::{parse_duration, DurationOptions, LONGEST};

const NONE: DurationOptions = DurationOptions::new();

#[test]
fn each_unit() {
    for (text, seconds) in [
        ("90s", 90),
        ("90m", 5_400),
        ("36h", 129_600),
        ("2d", 172_800),
        ("1w", 604_800),
    ] {
        assert_eq!(read(text, &NONE), seconds, "{text}");
    }
}

#[test]
fn no_time_at_all() {
    for text in ["0s", "0m", "0h", "0d", "0w"] {
        assert_eq!(read(text, &NONE), 0, "{text}");
    }
}

#[test]
fn a_time_out_of_range() {
    let options = limits(Some(60), Some(3_600));
    assert_eq!(
        refused("30s", &options).to_string(),
        "`30s` is under the least time, `1m`: write a time from `1m` to `1h`"
    );
    assert_eq!(
        refused("2h", &options).to_string(),
        "`2h` is over the greatest time, `1h`: write a time from `1m` to `1h`"
    );
}

#[test]
fn one_limit_alone() {
    let least = limits(Some(1), None);
    assert_eq!(
        refused("0s", &least).to_string(),
        "`0s` is under the least time, `1s`: write `1s` or more"
    );
    assert_eq!(read("9999w", &least), 9_999 * 604_800);
    let greatest = limits(None, Some(3_600));
    assert_eq!(
        refused("2h", &greatest).to_string(),
        "`2h` is over the greatest time, `1h`: write `1h` or less"
    );
    assert_eq!(read("0s", &greatest), 0);
}

#[test]
fn a_limit_itself() {
    let options = limits(Some(60), Some(3_600));
    for (text, seconds) in [("60s", 60), ("1m", 60), ("60m", 3_600), ("1h", 3_600)] {
        assert_eq!(read(text, &options), seconds, "{text}");
    }
}

#[test]
fn a_time_longer_than_the_reader_holds() {
    let longest = format!("{LONGEST}s");
    assert_eq!(read(&longest, &NONE), LONGEST);
    // Past the longest, past 64 bits once multiplied, and past 64 bits as
    // written.
    for text in [
        format!("{}s", LONGEST + 1),
        format!("{}w", u64::MAX),
        "99999999999999999999w".to_owned(),
    ] {
        let error = refused(&text, &NONE);
        assert_eq!(
            error.to_string(),
            format!("`{text}` is over the greatest time, `{longest}`: write `{longest}` or less")
        );
        assert_eq!(error.suggestion(), None);
        // A limit past the longest is taken as it.
        let past = NONE.max(Duration::MAX);
        assert_eq!(refused(&text, &past), error);
    }
    assert_eq!(read(&longest, &NONE.min(Duration::MAX)), LONGEST);
}

#[test]
fn a_limit_with_a_part_of_a_second() {
    let options = NONE
        .min(Duration::from_millis(1_001))
        .max(Duration::from_millis(3_999));
    assert_eq!(options, limits(Some(2), Some(3)));
    refused("1s", &options);
    assert_eq!(read("2s", &options), 2);
    assert_eq!(read("3s", &options), 3);
    refused("4s", &options);
}

#[test]
fn a_least_time_above_the_greatest_panics() {
    let (one, two) = (Duration::from_secs(1), Duration::from_secs(2));
    assert!(catch_unwind(|| NONE.max(one).min(two)).is_err());
    assert!(catch_unwind(|| NONE.min(two).max(one)).is_err());
    assert_eq!(read("2s", &NONE.min(two).max(two)), 2);
}

proptest! {
    // Any number of any unit whose time is held, the longest ones among
    // them (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn every_whole_number_of_every_unit(
        (unit, seconds, number) in prop::sample::select(vec![
            ('s', 1_u64),
            ('m', 60),
            ('h', 3_600),
            ('d', 86_400),
            ('w', 604_800),
        ])
        .prop_flat_map(|(unit, seconds)| {
            let most = LONGEST / seconds;
            let number = prop_oneof![0..=1_000_u64, 0..=most, Just(most)];
            (Just(unit), Just(seconds), number)
        }),
    ) {
        prop_assert_eq!(
            parse_duration(&format!("{number}{unit}"), &NONE),
            Ok(Duration::from_secs(number * seconds))
        );
    }
}
