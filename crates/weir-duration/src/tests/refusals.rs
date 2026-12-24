//! What a refusal says is wrong and gives to write
//! (a-length-of-time-is-a-whole-number-and-one-unit).

use std::time::Duration;

use proptest::prelude::*;

use super::{limits, read, refused};
use crate::{parse_duration, DurationOptions, LONGEST};

const NONE: DurationOptions = DurationOptions::new();
const COUNTED_SECONDS: DurationOptions = NONE.suggest_seconds();
const TO_AN_HOUR: DurationOptions = NONE.max(Duration::from_secs(3_600));

#[test]
fn each_row() {
    let from_a_minute = limits(Some(60), Some(3_600));
    let from_a_second = limits(Some(1), None);
    for (text, options, words, suggestion) in [
        (
            "1h30m",
            NONE,
            "`1h30m` has more than one part: write `90m`",
            Some("90m"),
        ),
        (
            "30",
            COUNTED_SECONDS,
            "`30` has no unit: write `30s`",
            Some("30s"),
        ),
        ("0", NONE, "`0` has no unit: write `0s`", Some("0s")),
        (
            "30",
            NONE,
            "`30` has no unit: write `30s`, `30m`, `30h`, `30d` or `30w`",
            None,
        ),
        (
            "30",
            TO_AN_HOUR,
            "`30` has no unit: write `30s` or `30m`",
            None,
        ),
        (
            "048h",
            NONE,
            "`048h` starts with a needless zero: write `48h`",
            Some("48h"),
        ),
        (
            "5s",
            from_a_minute,
            "`5s` is under the least time, `1m`: write a time from `1m` to `1h`",
            None,
        ),
        (
            "2h",
            TO_AN_HOUR,
            "`2h` is over the greatest time, `1h`: write `1h` or less",
            None,
        ),
        (
            "0s",
            from_a_second,
            "`0s` is under the least time, `1s`: write `1s` or more",
            None,
        ),
        (
            "1h30m",
            TO_AN_HOUR,
            "`1h30m` is `90m`, which is over the greatest time, `1h`: write `1h` or less",
            None,
        ),
        (
            "1.5h",
            NONE,
            "`1.5h` is not a whole number and one unit, `s`, `m`, `h`, `d` or `w`: write one \
             such as `90m`",
            None,
        ),
        (
            "1.5h",
            TO_AN_HOUR,
            "`1.5h` is not a whole number and one unit, `s`, `m`, `h`, `d` or `w`: write one \
             such as `1h`",
            None,
        ),
    ] {
        let error = refused(text, &options);
        assert_eq!(error.to_string(), words);
        assert_eq!(error.suggestion(), suggestion, "{text}");
    }
}

#[test]
fn a_text_of_no_known_form() {
    for text in [
        "", "s", "soon", "1.5h", "-5m", "+5m", "45 m", " 45m", "45m ", "45M", "500ms", "2 days",
        "１m", "5é", "h30m", "1h30",
    ] {
        let error = refused(text, &NONE);
        assert_eq!(
            error.to_string(),
            format!(
                "`{text}` is not a whole number and one unit, `s`, `m`, `h`, `d` or `w`: write \
                 one such as `90m`"
            )
        );
        assert_eq!(error.suggestion(), None, "{text:?}");
    }
    // The example is the least time where the least alone rules out `90m`.
    assert!(refused("soon", &limits(Some(86_400), None))
        .to_string()
        .ends_with("write one such as `1d`"));
}

#[test]
fn a_text_over_two_lines() {
    for (text, shown) in [
        ("45m\n", "`45m\\n` "),
        ("1h\r\n30m", "`1h\\r\\n30m` "),
        ("\u{1b}[31m", "`\\u{1b}[31m` "),
        ("1h\u{2028}30m", "`1h\\u{2028}30m` "),
    ] {
        let words = refused(text, &NONE).to_string();
        assert!(words.starts_with(shown), "{words}");
        assert!(!words.chars().any(char::is_control), "{words:?}");
    }
}

#[test]
fn a_time_of_several_parts() {
    for (text, form) in [
        ("1h30m", "90m"),
        ("1d12h", "36h"),
        ("1m30s", "90s"),
        ("1h60m", "2h"),
        ("30m1h", "90m"),
        ("4d3d", "1w"),
        ("01h00m", "1h"),
        ("0h0m", "0s"),
    ] {
        let error = refused(text, &NONE);
        assert_eq!(
            error.to_string(),
            format!("`{text}` has more than one part: write `{form}`")
        );
        assert_eq!(error.suggestion(), Some(form));
    }
    // A sum past the longest time held has no form to write.
    let text = format!("{LONGEST}s1s");
    let error = refused(&text, &TO_AN_HOUR);
    assert_eq!(
        error.to_string(),
        format!("`{text}` is over the greatest time, `1h`: write `1h` or less")
    );
    assert_eq!(error.suggestion(), None);
}

#[test]
fn a_needless_zero() {
    for (text, form) in [("007s", "7s"), ("00m", "0m"), ("048h", "48h")] {
        let error = refused(text, &NONE);
        assert_eq!(
            error.to_string(),
            format!("`{text}` starts with a needless zero: write `{form}`")
        );
        assert_eq!(error.suggestion(), Some(form));
    }
}

#[test]
fn a_key_that_counted_seconds() {
    for (text, form) in [("30", "30s"), ("3600", "3600s"), ("007", "7s")] {
        let error = refused(text, &COUNTED_SECONDS);
        assert_eq!(
            error.to_string(),
            format!("`{text}` has no unit: write `{form}`")
        );
        assert_eq!(error.suggestion(), Some(form));
    }
    // It changes the words of a bare number's refusal alone.
    assert_eq!(read("30m", &COUNTED_SECONDS), 1_800);
    assert_eq!(refused("1h30m", &COUNTED_SECONDS), refused("1h30m", &NONE));
}

#[test]
fn a_key_that_counted_nothing_before() {
    assert_eq!(
        refused("30", &NONE).to_string(),
        "`30` has no unit: write `30s`, `30m`, `30h`, `30d` or `30w`"
    );
    assert_eq!(
        refused("30", &TO_AN_HOUR).to_string(),
        "`30` has no unit: write `30s` or `30m`"
    );
    // One unit in range is the one form, and with none the number is no
    // time that the key takes.
    let one = refused("90", &TO_AN_HOUR);
    assert_eq!(one.to_string(), "`90` has no unit: write `90s`");
    assert_eq!(one.suggestion(), Some("90s"));
    let none = refused("5000", &TO_AN_HOUR);
    assert_eq!(
        none.to_string(),
        "`5000` is not a whole number and one unit, `s`, `m`, `h`, `d` or `w`: write one such \
         as `1h`"
    );
    assert_eq!(none.suggestion(), None);
}

#[test]
fn a_bare_nought() {
    for text in ["0", "00"] {
        let error = refused(text, &NONE);
        assert_eq!(
            error.to_string(),
            format!("`{text}` has no unit: write `0s`")
        );
        assert_eq!(error.suggestion(), Some("0s"));
    }
}

#[test]
fn a_wrong_form_whose_time_is_out_of_range() {
    let from_a_minute = limits(Some(60), Some(3_600));
    let over = "over the greatest time, `1h`: write a time from `1m` to `1h`";
    let under = "under the least time, `1m`: write a time from `1m` to `1h`";
    for (text, form, range) in [
        ("1h30m", "90m", over),
        ("10s20s", "30s", under),
        ("048h", "48h", over),
        ("0", "0s", under),
        ("30", "30s", under),
        ("99999999999999999999", "99999999999999999999s", over),
    ] {
        let error = refused(text, &from_a_minute.suggest_seconds());
        assert_eq!(
            error.to_string(),
            format!("`{text}` is `{form}`, which is {range}")
        );
        assert_eq!(error.suggestion(), None, "{text}");
    }
}

/// A limit's seconds, short ones and any at all.
fn limit() -> impl Strategy<Value = Option<u64>> {
    prop::option::of(prop_oneof![0..=100_000_u64, any::<u64>(), Just(LONGEST)])
}

proptest! {
    // Texts of digits and units, any text at all among them, over any
    // limits (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn a_form_given_reads(
        text in prop_oneof![
            "0{0,2}[0-9]{1,4}[smhdw]?",
            "([0-9]{1,3}[smhdw]){2,4}",
            "[0-9smhdw]{0,30}",
            ".*",
        ],
        (one, other) in (limit(), limit()),
        counted_seconds in any::<bool>(),
    ) {
        let (least, greatest) = match (one, other) {
            (Some(one), Some(other)) => (Some(one.min(other)), Some(one.max(other))),
            either => either,
        };
        let mut options = limits(least, greatest);
        if counted_seconds {
            options = options.suggest_seconds();
        }
        if let Err(error) = parse_duration(&text, &options) {
            let words = error.to_string();
            prop_assert!(!words.chars().any(char::is_control), "{:?}", words);
            if let Some(form) = error.suggestion() {
                prop_assert!(parse_duration(form, &options).is_ok(), "{}", words);
                prop_assert!(words.ends_with(&format!("write `{form}`")), "{}", words);
            }
        }
    }
}
