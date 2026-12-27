//! An inbox's gates are read whole and in order, or refused with what to
//! write (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
//! a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

use crate::{Gates, Match, PromotionPolicy, Test, Value};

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
