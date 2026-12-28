//! The first gate that fits a signal is its gate, and gives its policy.

use crate::gates::{Gate, Gated, Gates, PromotionPolicy};
use crate::{Facts, Match, People, Reads, Soaks, Stated};
use serde_json::json;
use toml::Table;

/// The gate `name` of the condition `spelled`.
fn gate(name: &str, spelled: &str, policy: PromotionPolicy) -> Gate {
    let table: Table = format!("match = {spelled}")
        .parse()
        .unwrap_or_else(|error| panic!("{spelled}: {error}"));
    Gate {
        name: name.into(),
        condition: Match::read(&table["match"], "match", Reads::Facts)
            .unwrap_or_else(|error| panic!("{spelled}: {error}")),
        policy,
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
    let gates = Gates {
        gates: vec![
            gate(
                "not-the-retro",
                r#"{ source = "meeting", title = { contains = "retro" } }"#,
                PromotionPolicy::Manual,
            ),
            gate(
                "meetings",
                r#"{ source = "meeting" }"#,
                PromotionPolicy::Auto,
            ),
        ],
    };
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
    let palette = gate("a-gate", r#"{ source = "palette" }"#, PromotionPolicy::Auto);
    for gates in [vec![palette], vec![]] {
        let gates = Gates { gates };
        assert_eq!(
            answer(gates.for_signal(&capture, &Facts::new(), &people)),
            (None, PromotionPolicy::Manual),
            "{gates:?}"
        );
    }
}

#[test]
fn signal_with_a_joined_fact() {
    let gates = Gates {
        gates: vec![gate(
            "a-gate",
            r#"{ source = "meeting", "speaker.role" = "executive" }"#,
            PromotionPolicy::Auto,
        )],
    };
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
