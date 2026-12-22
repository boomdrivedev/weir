//! A launch runs in the repository its rule names, or, for a rule that
//! names none, in each repository its release is offered to
//! (a-releases-work-runs-in-each-repository-that-takes-it,
//! weir-policy-alone-reads-the-facts-the-people-list-and-the-policy).

use crate::{Facts, Outcome, Policy};
use proptest::prelude::*;
use serde_json::json;

const C9: &str = include_str!("../../tests/c9.toml");

/// The outcome of C.9's rule `name`.
fn c9(name: &str) -> Outcome {
    let policy = Policy::read(C9).expect("C.9's policy");
    let rule = policy
        .rules()
        .iter()
        .find(|rule| rule.name == name)
        .unwrap_or_else(|| panic!("C.9 has no rule `{name}`"));
    rule.outcome.clone()
}

/// A launch of `update` that names no repository.
fn updates() -> Outcome {
    Outcome::Launch {
        kind: "update".into(),
        repository: None,
    }
}

/// The facts a capture states, as its offer gives them.
fn stated(facts: serde_json::Value) -> Facts {
    Facts::stated(&facts).expect("stated facts")
}

proptest! {
    // An `offered_to` of none, of the scenario's, or of any texts and
    // numbers (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn a_rule_that_names_its_repository(
        offered_to in prop_oneof![
            Just(None),
            Just(Some(vec![json!("acme/infra")])),
            prop::option::of(prop::collection::vec(
                prop_oneof![
                    any::<String>().prop_map(serde_json::Value::from),
                    any::<i64>().prop_map(serde_json::Value::from),
                ],
                1..5,
            )),
        ],
    ) {
        let facts = match &offered_to {
            None => Facts::new(),
            Some(values) => stated(json!({ "offered_to": values })),
        };
        prop_assert_eq!(
            c9("point-releases").repositories(&facts),
            vec!["~/Code/acme/web-app".to_string()],
            "{:?}",
            offered_to
        );
    }
}

#[test]
fn a_rule_that_names_no_repository() {
    let facts = stated(json!({ "offered_to": ["acme/web-app", "acme/infra", "acme/web-app"] }));
    assert_eq!(
        updates().repositories(&facts),
        ["acme/web-app", "acme/infra"]
    );
}

#[test]
fn a_release_offered_to_no_repository() {
    for facts in [
        Facts::new(),
        stated(json!({ "offered_to": "" })),
        stated(json!({ "offered_to": 3 })),
    ] {
        assert!(
            updates().repositories(&facts).is_empty(),
            "{}",
            facts.to_json()
        );
    }
}

#[test]
fn a_persons_turn_and_a_drop_run_in_no_repository() {
    let facts = stated(json!({ "offered_to": ["acme/web-app"] }));
    for name in ["a-clients-ask", "stand-ups"] {
        assert!(c9(name).repositories(&facts).is_empty(), "{name}");
    }
}
