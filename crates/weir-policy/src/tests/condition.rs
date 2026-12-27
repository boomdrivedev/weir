//! One reader reads each condition, in the one form under `match`
//! (every-condition-is-a-match-in-one-form).

use crate::{Answer, Facts, Holds, Match, People, Policy, Reads, Soaks, Stated, Test, Value};
use jiff::Timestamp;
use proptest::prelude::*;
use serde_json::json;
use std::time::Duration;
use toml::{Table, Value as Toml};

fn at(text: &str) -> Timestamp {
    text.parse().expect("a time")
}

fn now() -> Timestamp {
    at("2026-12-16T09:00:00Z")
}

/// The condition `spelled`, read over facts alone at `gates[0].match`.
fn gate(spelled: &str) -> Match {
    let table: Table = format!("match = {spelled}").parse().expect("TOML");
    Match::read(&table["match"], "gates[0].match", Reads::Facts)
        .unwrap_or_else(|error| panic!("{spelled}: {error}"))
}

fn text(text: &str) -> Value {
    Value::Text(text.to_string())
}

fn fact(name: &str, test: Test) -> Match {
    Match::Fact {
        name: name.to_string(),
        test,
    }
}

/// Facts of any sort, as a caller gives them.
fn facts(given: &[(&str, &str)]) -> Facts {
    let mut facts = Facts::new();
    for (name, value) in given {
        facts.push(name, text(value));
    }
    facts
}

/// Whether `condition` holds over `facts` alone.
fn holds(condition: &Match, facts: &Facts) -> bool {
    condition.holds(facts, &Soaks::new(), now()) == Holds::Now
}

#[test]
fn a_daily_stand_up() {
    let condition = gate(r#"{ source = "wispr", title = { contains = "Daily stand-up" } }"#);
    assert_eq!(
        condition,
        Match::All(vec![
            fact("source", Test::Is(text("wispr"))),
            fact("title", Test::Contains("Daily stand-up".into())),
        ])
    );
    for (source, title, expected) in [
        ("wispr", "Daily stand-up, web", true),
        ("wispr", "Retro", false),
        ("meeting", "Daily stand-up, web", false),
    ] {
        let facts = facts(&[("source", source), ("title", title)]);
        assert_eq!(holds(&condition, &facts), expected, "{source}: {title}");
    }
}

#[test]
fn a_small_version_one_day_after_it_reached_production() {
    let policy = Policy::read(
        r#"
[[rules]] # a small version, one day after it reached production
name     = "acme-patches"
match    = { level = ["patch", "minor"], installation = "production", soak_time = "1d" }
kind     = "update"
priority = "low"
"#,
    )
    .expect("a policy");
    let rule = &policy.rules()[0];
    assert_eq!(
        rule.condition,
        Match::All(vec![
            Match::Soak {
                installation: "production".into(),
                soak_time: Duration::from_secs(24 * 60 * 60),
            },
            fact("level", Test::In(vec![text("patch"), text("minor")])),
        ])
    );
    let soaks = Soaks::stated(&json!({"production": "2026-12-16T08:00:00Z"})).expect("soaks");
    let due = at("2026-12-17T08:00:00Z");
    for (level, now, expected) in [
        ("minor", now(), Some(Answer::Waits { rule, until: due })),
        ("minor", due, Some(Answer::Moves(rule))),
        ("major", now(), None),
        ("major", due, None),
    ] {
        let facts = facts(&[("level", level)]);
        let capture = Stated {
            facts: &facts,
            source: "release",
            title: None,
            event_at: "2026-12-16T08:00:00Z",
            soaks: &soaks,
        };
        assert_eq!(
            policy.for_capture(&capture, &People::default(), now),
            expected,
            "{level} at {now}"
        );
    }
}

#[test]
fn a_clients_ask_or_an_executives() {
    let policy = Policy::read(
        r#"
[[rules]] # a client's ask, or an executive's
name     = "asks"
match    = { says = "request", any = [{ "speaker.role" = "executive" }, { "speaker.client" = true }] }
person   = "an ask that waits on you"
priority = "high"
"#,
    )
    .expect("a policy");
    let condition = &policy.rules()[0].condition;
    assert_eq!(
        *condition,
        Match::All(vec![
            Match::Any(vec![
                fact("speaker.role", Test::Is(text("executive"))),
                fact("speaker.client", Test::Is(Value::Bool(true))),
            ]),
            fact("says", Test::Is(text("request"))),
        ])
    );
    for (says, role, client, expected) in [
        ("request", "executive", false, true),
        ("request", "engineer", true, true),
        ("request", "engineer", false, false),
        ("decision", "executive", false, false),
    ] {
        let mut facts = facts(&[("says", says), ("speaker.role", role)]);
        facts.push("speaker.client", Value::Bool(client));
        assert_eq!(
            holds(condition, &facts),
            expected,
            "{says} of {role}, a client: {client}"
        );
    }
}

#[test]
fn conditions_on_an_event_and_on_words() {
    let deploy = gate(r#"{ event = "deploy.failed", installation = ["staging", "production"] }"#);
    for (installation, expected) in [("staging", true), ("preview", false)] {
        let facts = facts(&[("event", "deploy.failed"), ("installation", installation)]);
        assert_eq!(holds(&deploy, &facts), expected, "{installation}");
    }
    let work = gate(r#"{ from = "work", kind = ["fix", "chore"] }"#);
    assert!(holds(&work, &facts(&[("from", "work"), ("kind", "fix")])));
    let either = gate(r#"{ any = [{ repository = "infra" }, { from = "drive" }] }"#);
    assert!(holds(&either, &facts(&[("from", "drive")])));
}

/// A value of a fact, of few enough that a test often holds.
pub(super) fn value() -> impl Strategy<Value = Toml> {
    prop_oneof![
        prop::sample::select(vec!["patch", "minor"]).prop_map(Toml::from),
        (0_i64..2).prop_map(Toml::from),
        any::<bool>().prop_map(Toml::from),
    ]
}

/// The facts that a generated condition tests, and that it is read over.
const NAMES: [&str; 4] = ["level", "says", "speaker.role", "title"];

/// The name of one of the facts `names` with its test, of each shape.
fn fact_and_test(names: &'static [&'static str]) -> impl Strategy<Value = (String, Toml)> {
    let table = |test: &str, value: Toml| Toml::Table(Table::from_iter([(test.into(), value)]));
    (
        prop::sample::select(names),
        prop_oneof![
            value(),
            prop::collection::vec(value(), 0..3).prop_map(Toml::Array),
            any::<bool>().prop_map(move |exists| table("exists", exists.into())),
            prop::sample::select(vec!["PAT", "min", "else", "x"])
                .prop_map(move |part| table("contains", part.into())),
        ],
    )
        .prop_map(|(name, test)| (name.to_string(), test))
}

/// A table of one to five keys, of the facts `names`, `all`, `any` and
/// `not`.
pub(super) fn table(names: &'static [&'static str]) -> impl Strategy<Value = Toml> {
    let of = |keys: BoxedStrategy<(String, Toml)>| {
        prop::collection::vec(keys, 1..6).prop_map(|keys| Toml::Table(Table::from_iter(keys)))
    };
    of(fact_and_test(names).boxed()).prop_recursive(3, 24, 5, move |inner| {
        let list = prop::collection::vec(inner.clone(), 0..3).prop_map(Toml::Array);
        of(prop_oneof![
            fact_and_test(names),
            list.clone().prop_map(|list| ("all".to_string(), list)),
            list.prop_map(|list| ("any".to_string(), list)),
            inner.prop_map(|one| ("not".to_string(), one)),
        ]
        .boxed())
    })
}

proptest! {
    // A table of any keys, over any facts
    // (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn several_keys_hold_together(
        table in table(&NAMES),
        given in prop::collection::vec(
            (prop::sample::select(&NAMES[..]), value()),
            0..5,
        ),
    ) {
        let mut facts = Facts::new();
        for (name, value) in given {
            let json = serde_json::to_value(value).expect("JSON");
            facts.push(name, Value::from_json(&json).expect("a value"));
        }
        let read = |table: &Toml| {
            Match::read(table, "gates[0].match", Reads::Facts).expect("a condition")
        };
        let each = table.as_table().expect("a table").iter().all(|(key, value)| {
            let alone = Toml::Table(Table::from_iter([(key.clone(), value.clone())]));
            holds(&read(&alone), &facts)
        });
        prop_assert_eq!(holds(&read(&table), &facts), each);
    }
}
