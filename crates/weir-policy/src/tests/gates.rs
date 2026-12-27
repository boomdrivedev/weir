//! An inbox's gates are read whole and in order, or refused with what to
//! write (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
//! a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

use crate::{Gates, Match, PromotionPolicy, Test, Value};
use toml::Table;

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
