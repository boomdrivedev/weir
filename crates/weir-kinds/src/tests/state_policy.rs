//! A state's `params` read who ends its stage as a simple kind's stage does,
//! and refuse what a stage does
//! (a-stages-end-takes-the-policy-auto-or-manual,
//! a-statechart-kind-is-read-by-read-kinds-and-checked-whole).

use super::statechart::{fields, refused, statechart, with_params};
use crate::toml::Table;
use crate::{Deliverable, Policy, Refusal};

/// The fields a refusal of `with_params` names, below its states:
/// `s0.params.policy`.
fn within(refusal: &Refusal) -> Vec<&str> {
    fields(refusal)
        .into_iter()
        .map(|field| field.strip_prefix("kinds.p.regions.main.states.").unwrap())
        .collect()
}

// A state's params read who ends its stage.

#[test]
fn a_states_policy_and_rules_read() {
    let p = statechart(
        &with_params(&[
            r#"{ deliverables = ["change"], policy = "manual", repository_rules = true }"#,
            r#"{ deliverables = ["tasks"] }"#,
            r#"{ deliverables = ["tasks"], policy = "auto", repository_rules = false }"#,
        ]),
        "p",
    );
    let read: Vec<_> = p
        .params
        .values()
        .map(|params| (params.policy, params.repository_rules))
        .collect();
    assert_eq!(
        read,
        [
            (Policy::Manual, true),
            (Policy::Auto, false),
            (Policy::Auto, false),
        ]
    );
}

#[test]
fn a_policy_or_rules_of_the_wrong_shape() {
    let refusal = refused(&with_params(&[
        r#"{ deliverables = ["commits"], policy = "review" }"#,
        r#"{ deliverables = ["commits"], repository_rules = "yes" }"#,
    ]));
    assert_eq!(
        within(&refusal),
        ["s0.params.policy", "s1.params.repository_rules"]
    );
}

// An auto state with an agent delivers what ends it.

#[test]
fn an_auto_state_with_no_deliverable() {
    let refusal = refused(&with_params(&[
        r#"{ policy = "auto" }"#,
        r#"{ agents = [{ model = "opus" }] }"#,
        r#"{ agents = [{ model = "opus" }], deliverables = [] }"#,
        r#"{ repository_rules = false }"#,
    ]));
    assert_eq!(
        within(&refusal),
        [
            "s0.params.deliverables",
            "s1.params.deliverables",
            "s2.params.deliverables",
            "s3.params.deliverables",
        ]
    );
    for problem in &refusal.problems {
        assert!(
            problem.reason.contains("`policy = \"manual\"`"),
            "{problem}"
        );
    }
}

#[test]
fn a_state_that_runs_no_agent() {
    let p = statechart(
        &with_params(&[r#"{ command = ["bin/move"], max_send_backs = 1 }"#]),
        "p",
    );
    assert_eq!(p.params["main.s0"].deliverables, None);
    assert_eq!(p.params["main.s0"].max_send_backs, Some(1));
}

#[test]
fn a_field_already_refused_is_judged_against_nothing() {
    let refusal = refused(&with_params(&[
        r#"{ agents = 3 }"#,
        r#"{ policy = "review", agents = [{}, {}], repeat = "per-task-group" }"#,
        r#"{ policy = "auto", deliverables = ["commit"] }"#,
        r#"{ repository_rules = "yes" }"#,
        r#"{ policy = "manual", agents = 3 }"#,
    ]));
    assert_eq!(
        within(&refusal),
        [
            "s0.params.agents",
            "s1.params.policy",
            "s2.params.deliverables",
            "s3.params.repository_rules",
            "s4.params.agents",
        ]
    );
}

// An auto state delivers no claims.

#[test]
fn an_auto_state_that_delivers_claims() {
    let refusal = refused(&with_params(&[
        r#"{ deliverables = ["claims"] }"#,
        r#"{ deliverables = ["commits", "claims"], policy = "auto" }"#,
    ]));
    assert_eq!(within(&refusal), ["s0.params.policy", "s1.params.policy"]);
    for problem in &refusal.problems {
        assert!(
            problem.reason.contains("`policy = \"manual\"`"),
            "{problem}"
        );
    }
}

#[test]
fn a_manual_state_that_delivers_claims() {
    let p = statechart(
        &with_params(&[r#"{ deliverables = ["claims"], policy = "manual" }"#]),
        "p",
    );
    let params = &p.params["main.s0"];
    assert_eq!(params.policy, Policy::Manual);
    assert_eq!(params.deliverables, Some(vec![Deliverable::Claims]));
}

// A manual state has one agent and does not repeat.

#[test]
fn a_manual_state_with_several_agents() {
    let refusal = refused(&with_params(&[
        r#"{ policy = "manual", agents = [{ model = "opus" }, { model = "sonnet" }] }"#,
        r#"{ policy = "manual", agents = { rule = "every-file" } }"#,
        r#"{ policy = "manual", agents = [{ model = "opus" }] }"#,
    ]));
    assert_eq!(within(&refusal), ["s0.params.agents", "s1.params.agents"]);
    for problem in &refusal.problems {
        assert!(
            problem.reason.contains("a manual stage has one agent"),
            "{problem}"
        );
    }
}

#[test]
fn a_manual_state_that_repeats() {
    let auto = r#"{ deliverables = ["tasks"], repeat = "per-task-group" }"#;
    let refusal = refused(&with_params(&[
        r#"{ deliverables = ["tasks"], policy = "manual", repeat = "per-task-group" }"#,
        auto,
    ]));
    assert_eq!(within(&refusal), ["s0.params.repeat"]);

    let p = statechart(&with_params(&[auto]), "p");
    let state = &p.statechart.regions["main"].states["s0"];
    let written: Table = format!("params = {auto}").parse().unwrap();
    assert_eq!(state.params.as_ref(), written["params"].as_table());
}

// A state's retired keys are refused naming the key that says it.

#[test]
fn a_state_that_holds_each_retired_key() {
    let refusal = refused(&with_params(&[
        r#"{ agents = [{ model = "opus" }], ending = "standing", wait = true, proposes = ["decision"], conversation = true }"#,
    ]));
    assert_eq!(
        within(&refusal),
        [
            "s0.params.conversation",
            "s0.params.proposes",
            "s0.params.wait",
            "s0.params.ending",
        ]
    );
    // Each reason is the one a simple kind's stage has.
    let stage = refused(
        "[[kinds.s.stages]]\nname = \"s\"\nprompt = \"s.md\"\nconversation = true\n\
         proposes = [\"decision\"]\nwait = true\nending = \"standing\"\n",
    );
    let reasons = |refusal: &Refusal| -> Vec<String> {
        refusal.problems.iter().map(|p| p.reason.clone()).collect()
    };
    assert_eq!(reasons(&refusal), reasons(&stage));
}

#[test]
fn a_retired_key_whatever_the_states_machine() {
    let refusal = refused(
        &with_params(&[r#"{ command = ["bin/move"], wait = false }"#]).replace(
            "main.states.s0.params",
            "main.states.s0.machine = \"command\"\nregions.main.states.s0.params",
        ),
    );
    assert_eq!(within(&refusal), ["s0.params.wait"]);
}
