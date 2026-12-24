//! A rule's match reads facts, the capture's age and its soaks alone, and
//! answers when it holds
//! (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome,
//! weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on,
//! a-soak-names-an-installation-and-a-duration-in-timber-and-weir).

use crate::{Facts, Holds, Match, People, Policy, Soaks, Value};
use jiff::tz::{Offset, TimeZone};
use jiff::{SignedDuration, Timestamp};
use proptest::prelude::*;
use serde_json::json;
use std::time::Duration;
use weir_duration::{parse_duration, DurationOptions};

/// The match a rule's `when` spells.
fn when(when: &str) -> Match {
    let settings = format!("[[rules]]\nname = \"r\"\nwhen = {when}\ndrop = \"a reason\"\n");
    let policy = Policy::read(&settings).unwrap_or_else(|error| panic!("{when}: {error}"));
    policy.rules()[0].when.clone()
}

fn time(text: &str) -> Duration {
    parse_duration(text, &DurationOptions::new()).expect("a length of time")
}

/// A soak of `installation` for `soak_time`.
fn soak(installation: &str, soak_time: &str) -> Match {
    Match::Soak {
        installation: installation.to_string(),
        soak_time: time(soak_time),
    }
}

fn at(text: &str) -> Timestamp {
    text.parse().expect("a time")
}

/// The time given in the scenarios of a soak.
fn now() -> Timestamp {
    at("2026-12-16T09:00:00Z")
}

fn soaks(json: serde_json::Value) -> Soaks {
    Soaks::stated(&json).expect("stated soaks")
}

/// When `when` holds over `facts`, with no soaks, at the scenarios' time.
fn over(when: &Match, facts: &Facts) -> Holds {
    when.holds(facts, &Soaks::new(), now())
}

#[test]
fn any_value_of_a_fact_holds_a_comparison() {
    let people = People::read(
        r#"
[[org]]
name = "Globex"
domains = ["globex.com"]
client = true

[[org]]
name = "Initech"
domains = ["initech.com"]
"#,
    )
    .expect("a people list");
    let stated = Facts::stated(&json!({"attendee": ["lee@initech.com", "kim@globex.com"]}))
        .expect("stated facts");
    let joined = people.join(&stated, &Facts::new());
    assert_eq!(
        joined.get("attendee.client"),
        Some(&[Value::Bool(false), Value::Bool(true)][..])
    );
    for (spelled, holds) in [
        (r#"{ fact = "attendee.client", is = true }"#, Holds::Now),
        (r#"{ fact = "attendee.client", is = false }"#, Holds::Now),
        (
            r#"{ fact = "attendee.org", in = ["Umbrella", "Globex"] }"#,
            Holds::Now,
        ),
        (
            r#"{ fact = "attendee.org", in = ["Umbrella"] }"#,
            Holds::Never,
        ),
    ] {
        assert_eq!(over(&when(spelled), &joined), holds, "{spelled}");
    }
}

#[test]
fn contains_evens_case() {
    let mut facts = Facts::new();
    facts.push("title", Value::Text("Daily Stand-up".into()));
    for (spelled, holds) in [
        (r#"{ fact = "title", contains = "stand-up" }"#, Holds::Now),
        (r#"{ fact = "title", contains = "STAND-UP" }"#, Holds::Now),
        (r#"{ fact = "title", contains = "retro" }"#, Holds::Never),
        // A fact absent holds no comparison.
        (r#"{ fact = "level", contains = "" }"#, Holds::Never),
        (r#"{ fact = "level", is = "patch" }"#, Holds::Never),
    ] {
        assert_eq!(over(&when(spelled), &facts), holds, "{spelled}");
    }
}

#[test]
fn exists_false_on_a_fact_not_stated() {
    let facts = Facts::stated(&json!({"length": 900})).expect("stated facts");
    for (spelled, holds) in [
        (r#"{ fact = "level", exists = false }"#, Holds::Now),
        (r#"{ fact = "level", exists = true }"#, Holds::Never),
        (r#"{ fact = "length", exists = true }"#, Holds::Now),
        // 900 and 900.0 are one number.
        (r#"{ fact = "length", is = 900.0 }"#, Holds::Now),
    ] {
        assert_eq!(over(&when(spelled), &facts), holds, "{spelled}");
    }
}

/// Facts whose event time is `event_at`, as a reading adds it.
fn event_at(event_at: &str) -> Facts {
    let mut facts = Facts::new();
    facts.push("event_at", Value::Text(event_at.to_string()));
    facts
}

#[test]
fn older_than_a_span() {
    // The event time is two hours before the time given.
    let facts = event_at("2026-12-16T07:00:00Z");
    for (spelled, holds) in [
        (r#"{ older = "1h" }"#, Holds::Now),
        (r#"{ older = "2h" }"#, Holds::Never),
        (r#"{ older = "119m" }"#, Holds::Now),
        (r#"{ older = "1d" }"#, Holds::Never),
    ] {
        assert_eq!(over(&when(spelled), &facts), holds, "{spelled}");
    }
    // No event time, or one after the time given, is past no span.
    assert_eq!(
        over(&when(r#"{ older = "0m" }"#), &Facts::new()),
        Holds::Never
    );
    let later = event_at("2026-12-16T10:00:00Z");
    assert_eq!(over(&when(r#"{ older = "0m" }"#), &later), Holds::Never);
    assert_eq!(
        over(&when(r#"{ not = { older = "1h" } }"#), &Facts::new()),
        Holds::Now
    );
}

#[test]
fn an_empty_all_holds_and_an_empty_any_does_not() {
    let some = Facts::stated(&json!({"level": "patch"})).expect("stated facts");
    for facts in [Facts::new(), some] {
        assert_eq!(over(&when("{ all = [] }"), &facts), Holds::Now);
        assert_eq!(over(&when("{ any = [] }"), &facts), Holds::Never);
    }
}

#[test]
fn a_soak_past_its_time() {
    let soaks = soaks(json!({"production": "2026-12-14T09:00:00Z"}));
    let facts = Facts::new();
    assert_eq!(
        soak("production", "1d").holds(&facts, &soaks, now()),
        Holds::Now
    );
    // At its time exactly, it holds.
    assert_eq!(
        soak("production", "2d").holds(&facts, &soaks, now()),
        Holds::Now
    );
}

#[test]
fn a_soak_not_yet_past_its_time() {
    let soaks = soaks(json!({"production": "2026-12-14T09:00:00Z"}));
    assert_eq!(
        soak("production", "49h").holds(&Facts::new(), &soaks, now()),
        Holds::At(at("2026-12-16T10:00:00Z"))
    );
}

#[test]
fn a_start_spelled_with_another_offset() {
    let soaks = soaks(json!({"production": "2026-12-14T04:00:00-05:00"}));
    let facts = Facts::new();
    assert_eq!(
        soak("production", "2d").holds(&facts, &soaks, now()),
        Holds::Now
    );
    assert_eq!(
        soak("production", "49h").holds(&facts, &soaks, now()),
        Holds::At(at("2026-12-16T10:00:00Z"))
    );
}

#[test]
fn an_installation_with_no_soak() {
    let soaks = soaks(json!({"staging": "2026-12-14T09:00:00Z"}));
    let facts = Facts::new();
    assert_eq!(
        soak("production", "0m").holds(&facts, &soaks, now()),
        Holds::Never
    );
    assert_eq!(
        Match::Not(Box::new(soak("production", "0m"))).holds(&facts, &soaks, now()),
        Holds::Now
    );
}

#[test]
fn a_soak_past_every_date_holds_at_no_time() {
    let soaks = soaks(json!({"production": "2026-12-14T09:00:00Z"}));
    let longest = soak("production", &format!("{}s", i64::MAX));
    assert_eq!(longest.holds(&Facts::new(), &soaks, now()), Holds::Never);
}

/// The capture of the scenarios of two soaks.
fn two_soaks() -> Soaks {
    soaks(json!({
        "production-us": "2026-12-14T09:00:00Z",
        "production-eu": "2026-12-15T09:00:00Z",
    }))
}

#[test]
fn two_soaks_under_all_wait_for_the_later() {
    let both = Match::All(vec![
        soak("production-us", "7d"),
        soak("production-eu", "7d"),
    ]);
    assert_eq!(
        both.holds(&Facts::new(), &two_soaks(), now()),
        Holds::At(at("2026-12-22T09:00:00Z"))
    );
}

#[test]
fn two_soaks_under_any_wait_for_the_earlier() {
    let either = Match::Any(vec![
        soak("production-eu", "7d"),
        soak("production-us", "7d"),
    ]);
    assert_eq!(
        either.holds(&Facts::new(), &two_soaks(), now()),
        Holds::At(at("2026-12-21T09:00:00Z"))
    );
}

#[test]
fn a_fact_that_does_not_hold_ends_the_wait_of_an_all() {
    let facts = Facts::stated(&json!({"level": "patch"})).expect("stated facts");
    let soaks = soaks(json!({"production": "2026-12-14T09:00:00Z"}));
    let major = Match::All(vec![
        when(r#"{ fact = "level", is = "major" }"#),
        soak("production", "7d"),
    ]);
    assert_eq!(major.holds(&facts, &soaks, now()), Holds::Never);
}

#[test]
fn the_captures_older_never_waits() {
    let facts = event_at("2026-12-14T09:00:00Z");
    let soaks = soaks(json!({"production": "2026-12-14T09:00:00Z"}));
    let old = Match::All(vec![when(r#"{ older = "30d" }"#), soak("production", "1d")]);
    assert_eq!(old.holds(&facts, &soaks, now()), Holds::Never);
}

#[test]
fn not_around_a_soak_is_read_now() {
    let soaks = soaks(json!({"production": "2026-12-14T09:00:00Z"}));
    let facts = Facts::new();
    assert_eq!(
        Match::Not(Box::new(soak("production", "7d"))).holds(&facts, &soaks, now()),
        Holds::Now
    );
    assert_eq!(
        Match::Not(Box::new(soak("production", "1d"))).holds(&facts, &soaks, now()),
        Holds::Never
    );
}

proptest! {
    // A start spelled with any offset, a span of any unit, and a time given
    // at, just before, just after, long before or long after the start plus
    // the span (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn a_soak_holds_exactly_from_its_start_plus_its_span(
        start in 946_684_800_i64..4_102_444_800,
        offset in -1439_i32..=1439,
        count in 0_i64..=100_000,
        unit in prop::sample::select(vec!['s', 'm', 'h', 'd', 'w']),
        past in prop_oneof![
            Just(0_i64),
            Just(-1_i64),
            Just(1_i64),
            -10_000_000_000_i64..1_000_000_000,
        ],
    ) {
        let start = Timestamp::from_second(start).expect("a start");
        let zone = TimeZone::fixed(Offset::from_seconds(offset * 60).expect("an offset"));
        let spelled = start.to_zoned(zone).strftime("%Y-%m-%dT%H:%M:%S%:z").to_string();
        let soaks = Soaks::stated(&json!({ "production": spelled })).expect("stated soaks");
        let span = time(&format!("{count}{unit}"));
        let due = start.checked_add(span).expect("a due time");
        let now = due
            .checked_add(SignedDuration::from_secs(past))
            .expect("a time given");
        let holds = Match::Soak {
            installation: "production".into(),
            soak_time: span,
        }
        .holds(&Facts::new(), &soaks, now);
        let expected = if now >= due { Holds::Now } else { Holds::At(due) };
        prop_assert_eq!(holds, expected, "{} at {}", spelled, now);
    }
}
