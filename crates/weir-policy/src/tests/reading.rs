//! Reading a policy gives the first rule whose match holds, and a capture
//! as it lands is read by rules on stated facts alone
//! (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome, take-reads-the-policy-in-the-captures-write).

use crate::{Answer, Facts, Holds, People, Policy, Priority, Soaks, Stated};
use jiff::Timestamp;
use serde_json::json;

const NOW: &str = "2026-11-12T10:05:00Z";

fn now() -> Timestamp {
    NOW.parse().expect("a time")
}

fn policy(settings: &str) -> Policy {
    Policy::read(settings).unwrap_or_else(|error| panic!("{error}"))
}

fn stated(facts: serde_json::Value) -> Facts {
    Facts::stated(&facts).expect("stated facts")
}

fn read(facts: serde_json::Value) -> Facts {
    Facts::read(&facts).expect("read facts")
}

static NO_SOAKS: Soaks = Soaks::new();

fn capture<'a>(facts: &'a Facts, source: &'a str, title: Option<&'a str>) -> Stated<'a> {
    Stated {
        facts,
        source,
        title,
        event_at: "2026-11-12T09:00:00+01:00",
        soaks: &NO_SOAKS,
    }
}

/// The name of the rule that moves, or none where none moves.
fn name<'a>(answer: Option<Answer<'a>>) -> Option<&'a str> {
    match answer {
        Some(Answer::Moves(rule)) => Some(rule.name.as_str()),
        Some(Answer::Waits { rule, .. }) => panic!("`{}` waits", rule.name),
        None => None,
    }
}

const TWO: &str = r#"
[[rules]]
name = "patches"
when = { fact = "level", is = "patch" }
drop = "a patch"

[[rules]]
name = "everything"
when = { all = [] }
person = "a look"
priority = "normal"
"#;

#[test]
fn the_first_rule_in_order() {
    let policy = policy(TWO);
    let facts = stated(json!({"level": "patch"}));
    let capture = capture(&facts, "release", Some("x 1.2.1"));
    let people = People::default();
    assert_eq!(
        name(policy.for_signal(&capture, &Facts::new(), &people, now())),
        Some("patches")
    );
    assert_eq!(
        name(policy.for_capture(&capture, &people, now())),
        Some("patches")
    );
    // The same policy, people list, facts and time give the same rule.
    for _ in 0..3 {
        assert_eq!(
            name(policy.for_signal(&capture, &Facts::new(), &people, now())),
            Some("patches")
        );
    }
    let other = stated(json!({"level": "major"}));
    assert_eq!(
        name(policy.for_capture(&capture_of(&other), &people, now())),
        Some("everything")
    );
}

fn capture_of(facts: &Facts) -> Stated<'_> {
    capture(facts, "release", None)
}

#[test]
fn no_rule_matches() {
    let policy = policy(&TWO.replace("when = { all = [] }", "when = { older = \"1d\" }"));
    let facts = stated(json!({"level": "major"}));
    let capture = capture(&facts, "release", None);
    // Its event time is an hour and five minutes before now.
    assert_eq!(
        policy.for_signal(&capture, &Facts::new(), &People::default(), now()),
        None
    );
    let later: Timestamp = "2026-11-13T09:00:00Z".parse().expect("a time");
    assert_eq!(
        name(policy.for_signal(&capture, &Facts::new(), &People::default(), later)),
        Some("everything")
    );
}

#[test]
fn a_facts_own_priority_is_matched_like_any_other() {
    let policy = policy(
        r#"
[[rules]]
name = "said-urgent"
when = { fact = "priority", is = "urgent" }
person = "a look"
priority = "low"
"#,
    );
    let facts = stated(json!({"priority": "urgent"}));
    let rule = policy
        .for_signal(
            &capture(&facts, "alert", None),
            &Facts::new(),
            &People::default(),
            now(),
        )
        .expect("a rule")
        .rule();
    assert_eq!(rule.name, "said-urgent");
    assert_eq!(rule.priority, Some(Priority::Low));
}

#[test]
fn a_speaker_two_persons_name_matches_no_rule() {
    let policy = policy(
        r#"
[[rules]]
name = "an-executive"
when = { fact = "speaker.role", is = "executive" }
person = "an executive's word"
priority = "high"
"#,
    );
    let people = People::read(
        r#"
[[person]]
name = "Dana Reyes"
names = ["Dana"]
role = "executive"

[[person]]
name = "Dana Kim"
names = ["Dana", "Dana Kim"]
role = "executive"
"#,
    )
    .expect("a people list");
    let facts = Facts::new();
    let capture = capture(&facts, "meeting", Some("Planning"));
    assert_eq!(
        policy.for_signal(&capture, &read(json!({"speaker": "Dana"})), &people, now()),
        None
    );
    assert_eq!(
        name(policy.for_signal(
            &capture,
            &read(json!({"speaker": "Dana Kim"})),
            &people,
            now()
        )),
        Some("an-executive")
    );
}

#[test]
fn a_rule_on_a_read_fact_is_passed_over_as_a_capture_lands() {
    let policy = policy(
        r#"
[[rules]]
name = "nothing-said"
when = { not = { fact = "says", exists = true } }
drop = "nothing said"

[[rules]]
name = "stand-ups"
when = { fact = "title", contains = "stand-up" }
drop = "a stand-up"
"#,
    );
    let facts = stated(json!({"length": 900}));
    let capture = capture(&facts, "meeting", Some("Daily stand-up"));
    let people = People::default();
    assert!(policy.rules()[0].names_a_read_fact());
    assert!(!policy.rules()[1].names_a_read_fact());
    assert_eq!(
        name(policy.for_capture(&capture, &people, now())),
        Some("stand-ups")
    );
    assert_eq!(
        name(policy.for_signal(&capture, &Facts::new(), &people, now())),
        Some("nothing-said")
    );
}

#[test]
fn a_rule_on_a_speakers_joined_fact_is_passed_over() {
    let policy = policy(
        r#"
[[rules]]
name = "a-clients-word"
when = { any = [{ fact = "speaker.client", is = true }, { fact = "source", is = "meeting" }] }
person = "a client's word"
priority = "high"
"#,
    );
    assert!(policy.rules()[0].names_a_read_fact());
    let facts = stated(json!({"attendee": ["dana@acme.com"]}));
    let capture = capture(&facts, "meeting", Some("Planning"));
    let people = People::default();
    assert_eq!(policy.for_capture(&capture, &people, now()), None);
    assert_eq!(
        name(policy.for_signal(&capture, &Facts::new(), &people, now())),
        Some("a-clients-word")
    );
}

#[test]
fn a_title_that_is_a_bare_date() {
    let policy = policy(
        r#"
[[rules]]
name = "is"
when = { all = [{ fact = "title", is = "2026-11-28" }, { fact = "source", is = "meeting" }] }
drop = "the day's notes"

[[rules]]
name = "in"
when = { fact = "source", in = ["2026-11-27", "2026-11-28"] }
drop = "a day's source"

[[rules]]
name = "released"
when = { fact = "released", is = "2026-11-28" }
drop = "a day's release"
"#,
    );
    let people = People::default();
    let none = Facts::new();
    let titled = capture(&none, "meeting", Some("2026-11-28"));
    assert_eq!(
        name(policy.for_capture(&titled, &people, now())),
        Some("is")
    );
    let sourced = capture(&none, "2026-11-28", None);
    assert_eq!(
        name(policy.for_capture(&sourced, &people, now())),
        Some("in")
    );
    // A stated fact other than these still reads a full-date as a date.
    let released = stated(json!({"released": "2026-11-28"}));
    let dated = capture(&released, "release", None);
    assert_eq!(
        name(policy.for_capture(&dated, &people, now())),
        Some("released")
    );
}

fn at(text: &str) -> Timestamp {
    text.parse().expect("a time")
}

/// A release's capture stating `soaks`, with no facts.
fn soaking<'a>(facts: &'a Facts, soaks: &'a Soaks) -> Stated<'a> {
    Stated {
        facts,
        source: "release",
        title: Some("x 1.4.1"),
        event_at: "2026-12-14T09:00:00Z",
        soaks,
    }
}

fn soaks(json: serde_json::Value) -> Soaks {
    Soaks::stated(&json).expect("stated soaks")
}

const AFTER_PRODUCTION: &str = r#"
[[rules]]
name = "after-production"
when = { installation = "production", soak_time = "2d" }
kind = "update"
repository = "acme/web"
priority = "low"
"#;

const THE_REST: &str = r#"
[[rules]]
name = "the-rest"
when = { all = [] }
drop = "not after production"
"#;

#[test]
fn a_rule_that_waits_stops_the_reading() {
    let policy = policy(&format!("{AFTER_PRODUCTION}{THE_REST}"));
    let facts = Facts::new();
    let soaks = soaks(json!({"production": "2026-12-15T09:00:00Z"}));
    let answer = policy
        .for_signal(
            &soaking(&facts, &soaks),
            &Facts::new(),
            &People::default(),
            at("2026-12-16T09:00:00Z"),
        )
        .expect("an answer");
    assert_eq!(
        answer,
        Answer::Waits {
            rule: &policy.rules()[0],
            until: at("2026-12-17T09:00:00Z"),
        }
    );
    assert_eq!(answer.rule().name, "after-production");
}

#[test]
fn a_rule_that_holds_at_no_time_is_passed_over() {
    let policy = policy(&format!("{AFTER_PRODUCTION}{THE_REST}"));
    let facts = Facts::new();
    let soaks = soaks(json!({"staging": "2026-12-15T09:00:00Z"}));
    assert_eq!(
        name(policy.for_signal(
            &soaking(&facts, &soaks),
            &Facts::new(),
            &People::default(),
            at("2026-12-16T09:00:00Z"),
        )),
        Some("the-rest")
    );
}

#[test]
fn a_rule_on_a_soak_waits_as_a_capture_lands() {
    let policy = policy(AFTER_PRODUCTION);
    let facts = Facts::new();
    let soaks = soaks(json!({"production": "2026-12-15T09:00:00Z"}));
    assert_eq!(
        policy.for_capture(
            &soaking(&facts, &soaks),
            &People::default(),
            at("2026-12-16T09:00:00Z"),
        ),
        Some(Answer::Waits {
            rule: &policy.rules()[0],
            until: at("2026-12-17T09:00:00Z"),
        })
    );
}

/// The scenarios' policy of a wait: `the-rest` first, then
/// `after-production`.
fn waiting_policy() -> Policy {
    policy(&format!("{THE_REST}{AFTER_PRODUCTION}"))
}

/// The name and the answer of the rule read for a wait on `rule`.
fn waiting<'a>(policy: &'a Policy, rule: &str, soaks: &Soaks) -> Option<(&'a str, Holds)> {
    let facts = Facts::new();
    policy
        .for_wait(
            rule,
            &soaking(&facts, soaks),
            &People::default(),
            at("2026-12-17T09:00:00Z"),
        )
        .map(|(rule, holds)| (rule.name.as_str(), holds))
}

#[test]
fn the_waiting_rule_holds() {
    let policy = waiting_policy();
    let soaks = soaks(json!({"production": "2026-12-15T09:00:00Z"}));
    assert_eq!(
        waiting(&policy, "after-production", &soaks),
        Some(("after-production", Holds::Now))
    );
}

#[test]
fn the_waiting_rule_holds_at_no_time() {
    let policy = waiting_policy();
    // `the-rest`, first in order, holds over any capture, and is not read.
    assert_eq!(
        waiting(&policy, "after-production", &Soaks::new()),
        Some(("after-production", Holds::Never))
    );
}

#[test]
fn a_rule_the_policy_no_longer_holds() {
    let policy = waiting_policy();
    let soaks = soaks(json!({"production": "2026-12-15T09:00:00Z"}));
    assert_eq!(waiting(&policy, "gone", &soaks), None);
}
