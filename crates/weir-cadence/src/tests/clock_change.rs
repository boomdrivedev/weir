//! The times a schedule names on a day the clock changes, each day listed
//! whole, so that a time named twice or never shows
//! (cadence-reads-a-schedule-the-last-run-and-now-alone).

use super::common::{instant, schedule, zone};
use jiff::{SignedDuration, Timestamp};

const NEW_YORK: &str = "America/New_York";
const NUUK: &str = "America/Nuuk";
const CAIRO: &str = "Africa/Cairo";
const LORD_HOWE: &str = "Australia/Lord_Howe";
const APIA: &str = "Pacific/Apia";

/// The day New York's clock jumps from 02:00 to 03:00, from its midnight
/// to the next.
const JUMP: (&str, &str) = ("2026-03-08T00:00-05:00", "2026-03-09T00:00-04:00");
/// The day New York's clock falls back from 02:00 to 01:00.
const REPEAT: (&str, &str) = ("2026-11-01T00:00-04:00", "2026-11-02T00:00-05:00");

/// Every time `text` names in `zone_name` from the first instant up to and
/// without the second, each found from the one before it.
fn named(text: &str, zone_name: &str, (from, until): (&str, &str)) -> Vec<Timestamp> {
    let (schedule, zone) = (schedule(text), zone(zone_name));
    let until = instant(until);
    let mut after = instant(from) - SignedDuration::from_secs(1);
    let mut found = Vec::new();
    while let Some(next) = schedule.first_after(after, &zone) {
        assert!(next.timestamp() > after, "{text}: {next} is not later");
        assert_eq!(next.time_zone(), &zone, "{text}");
        if next.timestamp() >= until {
            break;
        }
        after = next.timestamp();
        found.push(after);
    }
    found
}

#[track_caller]
fn names(text: &str, zone_name: &str, span: (&str, &str), expected: &[&str]) {
    let expected: Vec<Timestamp> = expected.iter().map(|text| instant(text)).collect();
    assert_eq!(named(text, zone_name, span), expected, "{text}");
}

#[track_caller]
fn first_after(text: &str, zone_name: &str, after: &str, expected: &str) {
    let found = schedule(text).first_after(instant(after), &zone(zone_name));
    let found = found.map(|found| found.timestamp());
    assert_eq!(found, Some(instant(expected)), "{text} after {after}");
}

#[test]
fn a_skipped_time_is_named_once_at_the_jump() {
    let at_the_jump = "2026-03-08T03:00-04:00";
    for text in [
        "30 2 * * *",
        "0,15,30 2 * * *",
        "* 2 * * *",
        "*/7 2-2 * * *",
    ] {
        names(text, NEW_YORK, JUMP, &[at_the_jump]);
    }
    names(
        "*/30 1-2 * * *",
        NEW_YORK,
        JUMP,
        &[
            "2026-03-08T01:00-05:00",
            "2026-03-08T01:30-05:00",
            at_the_jump,
        ],
    );
}

#[test]
fn a_time_beside_the_jump_is_named_at_itself_alone() {
    names("0 1 * * *", NEW_YORK, JUMP, &["2026-03-08T01:00-05:00"]);
    names("59 1 * * *", NEW_YORK, JUMP, &["2026-03-08T01:59-05:00"]);
    names("1 3 * * *", NEW_YORK, JUMP, &["2026-03-08T03:01-04:00"]);
}

#[test]
fn a_time_named_at_the_jump_and_a_skipped_one_are_one() {
    names("0 2,3 * * *", NEW_YORK, JUMP, &["2026-03-08T03:00-04:00"]);
    names(
        "*/30 1-3 * * *",
        NEW_YORK,
        JUMP,
        &[
            "2026-03-08T01:00-05:00",
            "2026-03-08T01:30-05:00",
            "2026-03-08T03:00-04:00",
            "2026-03-08T03:30-04:00",
        ],
    );
}

#[test]
fn a_repeated_time_is_named_at_its_first_pass_alone() {
    names(
        "0,15,30 1 * * *",
        NEW_YORK,
        REPEAT,
        &[
            "2026-11-01T01:00-04:00",
            "2026-11-01T01:15-04:00",
            "2026-11-01T01:30-04:00",
        ],
    );
    names(
        "*/30 1-2 * * *",
        NEW_YORK,
        REPEAT,
        &[
            "2026-11-01T01:00-04:00",
            "2026-11-01T01:30-04:00",
            "2026-11-01T02:00-05:00",
            "2026-11-01T02:30-05:00",
        ],
    );
    names("30 1 * * *", NEW_YORK, REPEAT, &["2026-11-01T01:30-04:00"]);
}

#[test]
fn a_schedule_of_every_hour_goes_on_through_both_days() {
    // Each clock change of New York is of one hour, so a schedule of each
    // half hour goes on at each half hour that passes, in 23 hours and 25.
    for (day, count) in [(JUMP, 46), (REPEAT, 50)] {
        let each: Vec<Timestamp> = (0..count)
            .map(|half| instant(day.0) + SignedDuration::from_mins(30 * half))
            .collect();
        // The hours that the field names decide, not how it is written.
        for hours in ["*", "0-23", "*/1", "0-11,12-23", "*/2,1-23/2"] {
            let text = format!("*/30 {hours} * * *");
            assert_eq!(named(&text, NEW_YORK, day), each, "{text}");
        }
    }
}

#[test]
fn a_schedule_of_every_hour_waits_for_its_next_time_after_the_jump() {
    for hours in ["*", "0-23", "*/1"] {
        names(
            &format!("15 {hours} * * *"),
            NEW_YORK,
            ("2026-03-08T01:00-05:00", "2026-03-08T05:00-04:00"),
            &[
                "2026-03-08T01:15-05:00",
                "2026-03-08T03:15-04:00",
                "2026-03-08T04:15-04:00",
            ],
        );
        names(
            &format!("15 {hours} * * *"),
            NEW_YORK,
            ("2026-11-01T00:30-04:00", "2026-11-01T03:00-05:00"),
            &[
                "2026-11-01T01:15-04:00",
                "2026-11-01T01:15-05:00",
                "2026-11-01T02:15-05:00",
            ],
        );
    }
}

#[test]
fn all_hours_but_one_name_their_hours() {
    names(
        "30 0-22 * * *",
        NEW_YORK,
        ("2026-11-01T01:00-04:00", "2026-11-01T03:00-05:00"),
        &["2026-11-01T01:30-04:00", "2026-11-01T02:30-05:00"],
    );
}

#[test]
fn an_instant_on_the_jump_or_in_the_minute_before_it() {
    let text = "0,15,30 2 * * *";
    let at_the_jump = "2026-03-08T03:00-04:00";
    first_after(text, NEW_YORK, "2026-03-08T01:59:59.999-05:00", at_the_jump);
    first_after(text, NEW_YORK, at_the_jump, "2026-03-09T02:00-04:00");
    first_after(
        text,
        NEW_YORK,
        "2026-03-08T03:00:00.5-04:00",
        "2026-03-09T02:00-04:00",
    );
    // Inside the hour after the jump, whose wall clock follows the skipped
    // hour at once.
    first_after(
        text,
        NEW_YORK,
        "2026-03-08T03:15-04:00",
        "2026-03-09T02:00-04:00",
    );
}

#[test]
fn an_instant_in_either_pass_of_the_repeated_hour() {
    let text = "0,30 1 * * *";
    let next_day = "2026-11-02T01:00-05:00";
    first_after(
        text,
        NEW_YORK,
        "2026-11-01T01:10-04:00",
        "2026-11-01T01:30-04:00",
    );
    first_after(text, NEW_YORK, "2026-11-01T01:45-04:00", next_day);
    first_after(text, NEW_YORK, "2026-11-01T01:00-05:00", next_day);
    first_after(text, NEW_YORK, "2026-11-01T01:10-05:00", next_day);
    // A schedule of every hour is named in the pass that the instant is in.
    first_after(
        "0,30 * * * *",
        NEW_YORK,
        "2026-11-01T01:10-05:00",
        "2026-11-01T01:30-05:00",
    );
}

#[test]
fn a_day_field_is_matched_on_the_date_the_schedule_names() {
    // Nuuk's clock jumps from Saturday 2026-03-28 at 23:00 to Sunday.
    let jump = ("2026-03-28T00:00-02:00", "2026-03-30T00:00-01:00");
    let at_the_jump = "2026-03-29T00:00-01:00";
    for text in ["30 23 * * SAT", "30 23 28 * *", "0,30 23 28 3 *"] {
        names(text, NUUK, jump, &[at_the_jump]);
    }
    // Sunday's own 23:30 is not Saturday's.
    names("30 23 * * SUN", NUUK, jump, &["2026-03-29T23:30-01:00"]);
    // And falls back from Sunday 2026-10-25 at 00:00 to Saturday 23:00.
    let repeat = ("2026-10-24T00:00-01:00", "2026-10-26T00:00-02:00");
    names("30 23 * * SAT", NUUK, repeat, &["2026-10-24T23:30-01:00"]);
}

#[test]
fn a_clock_that_jumps_at_midnight() {
    let jump = ("2026-04-23T00:00+02:00", "2026-04-25T00:00+03:00");
    let at_the_jump = "2026-04-24T01:00+03:00";
    names("0,30 0 * * FRI", CAIRO, jump, &[at_the_jump]);
    names("0 0,1 24 * *", CAIRO, jump, &[at_the_jump]);
    names(
        "0 0 * * *",
        CAIRO,
        jump,
        &["2026-04-23T00:00+02:00", at_the_jump],
    );
    let repeat = ("2026-10-29T00:00+03:00", "2026-10-31T00:00+02:00");
    names(
        "0,30 23 * * THU",
        CAIRO,
        repeat,
        &["2026-10-29T23:00+03:00", "2026-10-29T23:30+03:00"],
    );
}

#[test]
fn a_change_of_half_an_hour() {
    // From 02:00 to 02:30.
    let jump = ("2026-10-04T00:00+10:30", "2026-10-05T00:00+11:00");
    let at_the_jump = "2026-10-04T02:30+11:00";
    names("0,15 2 * * *", LORD_HOWE, jump, &[at_the_jump]);
    names(
        "*/15 2 * * *",
        LORD_HOWE,
        jump,
        &[at_the_jump, "2026-10-04T02:45+11:00"],
    );
    // From 02:00 back to 01:30.
    let repeat = ("2026-04-05T00:00+11:00", "2026-04-06T00:00+10:30");
    names(
        "15,45 1 * * *",
        LORD_HOWE,
        repeat,
        &["2026-04-05T01:15+11:00", "2026-04-05T01:45+11:00"],
    );
    names(
        "45 * * * *",
        LORD_HOWE,
        ("2026-04-05T01:00+11:00", "2026-04-05T03:00+10:30"),
        &[
            "2026-04-05T01:45+11:00",
            "2026-04-05T01:45+10:30",
            "2026-04-05T02:45+10:30",
        ],
    );
}

#[test]
fn times_skipped_on_two_days_stay_two() {
    // New York's jump is on 8 March of 2026 and 14 March of 2027.
    names(
        "0,30 2 8,14 3 *",
        NEW_YORK,
        ("2026-03-01T00:00-05:00", "2027-04-01T00:00-04:00"),
        &[
            "2026-03-08T03:00-04:00",
            "2026-03-14T02:00-04:00",
            "2026-03-14T02:30-04:00",
            "2027-03-08T02:00-05:00",
            "2027-03-08T02:30-05:00",
            "2027-03-14T03:00-04:00",
        ],
    );
}

#[test]
fn a_day_the_clock_skips_whole() {
    // Apia went from the end of 2011-12-29 to 2011-12-31.
    let around = ("2011-12-29T00:00-10:00", "2012-01-01T00:00+14:00");
    names(
        "0 9,15 * * *",
        APIA,
        around,
        &[
            "2011-12-29T09:00-10:00",
            "2011-12-29T15:00-10:00",
            "2011-12-31T00:00+14:00",
            "2011-12-31T09:00+14:00",
            "2011-12-31T15:00+14:00",
        ],
    );
    names("0 9 30 12 *", APIA, around, &["2011-12-31T00:00+14:00"]);
}

#[test]
fn a_zone_whose_clock_does_not_change() {
    names(
        "0,30 1-2 * * *",
        "Asia/Tokyo",
        ("2026-03-08T00:00+09:00", "2026-03-09T00:00+09:00"),
        &[
            "2026-03-08T01:00+09:00",
            "2026-03-08T01:30+09:00",
            "2026-03-08T02:00+09:00",
            "2026-03-08T02:30+09:00",
        ],
    );
}

#[test]
fn a_schedule_that_names_no_later_time_ends_in_a_zone_that_changes() {
    for text in ["0 0 30 2 *", "0 * 30 2 *"] {
        let found = schedule(text).first_after(instant("2026-03-08T01:30-05:00"), &zone(NEW_YORK));
        assert_eq!(found, None, "{text}");
    }
}
