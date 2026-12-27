//! An inbox's gates are read whole and in order, or refused with what to
//! write (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
//! a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

use crate::{Facts, Gated, Gates, Match, People, PromotionPolicy, Soaks, Stated, Test, Value};
use proptest::prelude::*;
use serde_json::json;
use toml::{Table, Value as Toml};

use super::condition::{table, value};

/// The gates that `settings` hold.
fn gates(settings: &str) -> Gates {
    Gates::read(settings).unwrap_or_else(|error| panic!("{settings}: {error}"))
}

#[test]
fn two_gates_read() {
    let gates = gates(
        r#"
[[gates]]
name = "my-own-words"
match = { source = "palette" }
policy = "auto"

[[gates]]
name = "the-rest"
match = { all = [] }
policy = "manual"
"#,
    );
    let read: Vec<_> = gates
        .gates()
        .iter()
        .map(|gate| (gate.name.as_str(), &gate.condition, gate.policy))
        .collect();
    let palette = Match::Fact {
        name: "source".into(),
        test: Test::Is(Value::Text("palette".into())),
    };
    assert_eq!(
        read,
        [
            ("my-own-words", &palette, PromotionPolicy::Auto),
            ("the-rest", &Match::All(vec![]), PromotionPolicy::Manual),
        ]
    );
}

#[test]
fn settings_with_no_gates() {
    assert_eq!(gates(include_str!("../../tests/c9.toml")), Gates::default());
}

/// The line of settings that are not TOML, which goes on with what the
/// parser says.
const NOT_TOML: &str = "the settings are not TOML";

#[test]
fn each_refusal() {
    let table: Table = include_str!("../../tests/gates-refused.toml")
        .parse()
        .expect("a table of cases");
    let cases = table["case"].as_array().expect("cases");
    assert!(!cases.is_empty());
    for case in cases {
        let [name, settings, refusal] =
            ["name", "settings", "refusal"].map(|key| case[key].as_str().expect(key));
        let refused = match Gates::read(settings) {
            Err(error) => error.to_string(),
            Ok(gates) => panic!("{name}: read as {gates:?}"),
        };
        if refusal == NOT_TOML {
            assert!(refused.starts_with(refusal), "{name}: {refused}");
        } else {
            assert_eq!(refused, refusal, "{name}");
        }
    }
}

/// The settings of the one gate `a-gate`, of the condition `spelled`.
fn one(spelled: &str, policy: &str) -> String {
    format!("[[gates]]\nname = \"a-gate\"\nmatch = {spelled}\npolicy = \"{policy}\"\n")
}

/// An `auto` gate names each source that it lets through
/// (a-member-accepts-changes-or-declines-curations-batch-on-the-rail).
#[test]
fn auto_names_its_sources() {
    for named in [
        r#"{ source = "palette" }"#,
        r#"{ source = ["palette", "meeting"] }"#,
        r#"{ source = "meeting", title = { contains = "Daily stand-up" } }"#,
        r#"{ all = [{ source = "meeting" }, { title = { contains = "Daily stand-up" } }] }"#,
    ] {
        assert_eq!(
            gates(&one(named, "auto")).gates()[0].policy,
            PromotionPolicy::Auto,
            "{named}"
        );
    }
    for unnamed in [
        r#"{ title = { contains = "Daily stand-up" } }"#,
        r#"{ all = [] }"#,
        r#"{ source = { contains = "pal" } }"#,
        r#"{ source = { exists = true } }"#,
        r#"{ source = [] }"#,
        r#"{ source = "" }"#,
        r#"{ source = ["palette", ""] }"#,
        r#"{ source = 3 }"#,
        r#"{ not = { source = "form" } }"#,
        r#"{ any = [{ source = "palette" }, { level = "patch" }] }"#,
        r#"{ title = "x", all = [{ source = "palette" }] }"#,
    ] {
        let refused = Gates::read(&one(unnamed, "auto")).expect_err(unnamed);
        assert_eq!(
            refused.field.as_deref(),
            Some("gates[0].match"),
            "{unnamed}"
        );
        assert_eq!(
            gates(&one(unnamed, "manual")).gates()[0].policy,
            PromotionPolicy::Manual,
            "{unnamed}"
        );
    }
}

static NO_SOAKS: Soaks = Soaks::new();

/// A capture of `source` titled `title`, with the facts its offer stated.
fn capture<'a>(facts: &'a Facts, source: &'a str, title: &'a str) -> Stated<'a> {
    Stated {
        facts,
        source,
        title: Some(title),
        event_at: "2026-12-16T09:00:00Z",
        soaks: &NO_SOAKS,
    }
}

/// The name of the gate, none where there is none, with the policy.
fn answer(gated: Gated<'_>) -> (Option<&str>, PromotionPolicy) {
    (gated.gate().map(|gate| gate.name.as_str()), gated.policy())
}

#[test]
fn signal_takes_the_first_gate() {
    let gates = gates(
        r#"
[[gates]]
name = "not-the-retro"
match = { source = "meeting", title = { contains = "retro" } }
policy = "manual"

[[gates]]
name = "meetings"
match = { source = "meeting" }
policy = "auto"
"#,
    );
    let (facts, people) = (Facts::new(), People::default());
    for (title, expected) in [
        ("Web retro", ("not-the-retro", PromotionPolicy::Manual)),
        ("Daily stand-up", ("meetings", PromotionPolicy::Auto)),
    ] {
        let capture = capture(&facts, "meeting", title);
        assert_eq!(
            answer(gates.for_signal(&capture, &Facts::new(), &people)),
            (Some(expected.0), expected.1),
            "{title}"
        );
    }
}

#[test]
fn signal_that_no_gate_fits() {
    let (facts, people) = (Facts::new(), People::default());
    let capture = capture(&facts, "form", "A form");
    for settings in [one(r#"{ source = "palette" }"#, "auto"), String::new()] {
        assert_eq!(
            answer(gates(&settings).for_signal(&capture, &Facts::new(), &people)),
            (None, PromotionPolicy::Manual),
            "{settings}"
        );
    }
}

#[test]
fn signal_with_a_joined_fact() {
    let gates = gates(&one(
        r#"{ source = "meeting", "speaker.role" = "executive" }"#,
        "auto",
    ));
    let people = People::read(
        r#"
[[person]]
name = "Dana Reyes"
names = ["Dana"]
role = "executive"
"#,
    )
    .expect("a people list");
    let facts = Facts::new();
    let capture = capture(&facts, "meeting", "Planning");
    for (speaker, expected) in [
        ("Dana", (Some("a-gate"), PromotionPolicy::Auto)),
        ("Kim", (None, PromotionPolicy::Manual)),
    ] {
        let read = Facts::read(&json!({ "speaker": speaker })).expect("read facts");
        assert_eq!(
            answer(gates.for_signal(&capture, &read, &people)),
            expected,
            "{speaker}"
        );
    }
}

/// The facts that a generated gate tests, its signal's source among them.
const NAMES: [&str; 5] = ["source", "level", "says", "speaker.role", "title"];

/// A gate's condition of any shape. Most name their sources, at the top or
/// as one part of the top `all`, so that most are read under `auto`.
fn condition() -> impl Strategy<Value = Toml> {
    let of = |key: &str, value: Toml| Toml::Table(Table::from_iter([(key.to_string(), value)]));
    let source = || prop::sample::select(vec!["palette", "meeting"]).prop_map(Toml::from);
    let sources = prop_oneof![
        source(),
        prop::collection::vec(source(), 1..3).prop_map(Toml::Array),
    ]
    .boxed();
    prop_oneof![
        2 => (table(&NAMES), sources.clone()).prop_map(|(mut table, sources)| {
            table
                .as_table_mut()
                .expect("a table")
                .insert("source".into(), sources);
            table
        }),
        2 => (prop::collection::vec(table(&NAMES), 0..3), sources).prop_map(
            move |(mut parts, sources)| {
                parts.push(of("source", sources));
                of("all", Toml::Array(parts))
            }
        ),
        1 => table(&NAMES),
    ]
}

proptest! {
    // An `auto` gate of any condition, and a signal of a source that no
    // condition names, with any other facts
    // (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn no_source_passes_unnamed(
        condition in condition(),
        level in value(),
        says in value(),
        role in prop::sample::select(vec!["patch", "minor"]),
        title in prop::sample::select(vec!["patch", "minor"]),
    ) {
        let gate = Table::from_iter([
            ("name".to_string(), Toml::from("a-gate")),
            ("match".to_string(), condition),
            ("policy".to_string(), Toml::from("auto")),
        ]);
        let settings = Table::from_iter([("gates".to_string(), Toml::from(vec![gate]))]);
        let read = Gates::read(&settings.to_string());
        prop_assume!(read.is_ok());
        let gates = read.expect("the gates");
        let people = People::read(&format!(
            "[[person]]\nname = \"Dana Reyes\"\nnames = [\"Dana\"]\nrole = \"{role}\"\n"
        ))
        .expect("a people list");
        let facts = Facts::stated(&json!({ "level": level })).expect("stated facts");
        let read = Facts::read(&json!({ "says": says, "speaker": "Dana" })).expect("read facts");
        prop_assert_eq!(
            answer(gates.for_signal(&capture(&facts, "elsewhere", title), &read, &people)),
            (None, PromotionPolicy::Manual),
            "{}",
            settings
        );
    }
}
