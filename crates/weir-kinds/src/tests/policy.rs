//! A stage reads who ends it, and a policy that cannot stand beside the rest
//! of the stage, or a key that said it before, is refused naming the field
//! (a-stages-end-takes-the-policy-auto-or-manual).

use crate::{read_kinds, Deliverable, Kind, Policy, Problem};

/// A declaration of one kind, `study`, with a stage `s<n>` for each of
/// `stages`, its fields beside its name and prompt.
fn study(stages: &[&str]) -> String {
    stages
        .iter()
        .enumerate()
        .map(|(n, fields)| {
            format!(
                "[[kinds.study.stages]]\nname = \"s{n}\"\nprompt = \"prompts/s{n}.md\"\n{fields}\n\n"
            )
        })
        .collect()
}

/// The kind `study` of `stages`, which must read.
fn reads(stages: &[&str]) -> Kind {
    read_kinds(&study(stages))
        .unwrap_or_else(|refusal| panic!("refused:\n{refusal}"))
        .kinds["study"]
        .clone()
}

/// The problems `stages` are refused for.
fn refused(stages: &[&str]) -> Vec<Problem> {
    read_kinds(&study(stages))
        .expect_err("the declaration is refused")
        .problems
}

/// Each field refused, below the kind's stages: `[0].policy`.
fn fields(problems: &[Problem]) -> Vec<&str> {
    problems
        .iter()
        .map(|p| p.field.strip_prefix("kinds.study.stages").unwrap())
        .collect()
}

// A stage reads its policy.

#[test]
fn a_stage_reads_who_ends_it() {
    let study = reads(&[
        "deliverables = [\"change\"]\npolicy = \"manual\"",
        "deliverables = [\"tasks\"]\npolicy = \"auto\"",
        "deliverables = [\"archived\"]",
        "policy = \"manual\"",
    ]);
    let ends: Vec<_> = study
        .stages
        .iter()
        .map(|s| (s.policy, s.deliverable.clone()))
        .collect();
    assert_eq!(
        ends,
        [
            (Policy::Manual, Some(Deliverable::Change)),
            (Policy::Auto, Some(Deliverable::Tasks)),
            (Policy::Auto, Some(Deliverable::Archived)),
            (Policy::Manual, None),
        ]
    );
    let spelled: Vec<_> = study.stages.iter().map(|s| s.policy.to_string()).collect();
    assert_eq!(spelled, ["manual", "auto", "auto", "manual"]);
    for stage in &study.stages {
        assert!(stage.sections.is_empty(), "{}", stage.name);
    }
}

#[test]
fn a_policy_that_is_neither() {
    let problems = refused(&[
        "deliverables = [\"commits\"]\npolicy = \"review\"",
        "deliverables = [\"commits\"]\npolicy = true",
    ]);
    assert_eq!(fields(&problems), ["[0].policy", "[1].policy"]);
    for problem in &problems {
        assert!(problem.reason.contains("auto"), "{problem}");
        assert!(problem.reason.contains("manual"), "{problem}");
    }
}

// An auto stage delivers what ends it.

#[test]
fn an_auto_stage_with_no_deliverable() {
    let problems = refused(&["policy = \"auto\"", ""]);
    assert_eq!(fields(&problems), ["[0].deliverables", "[1].deliverables"]);
    for problem in &problems {
        assert!(
            problem.reason.contains("`policy = \"manual\"`"),
            "{problem}"
        );
    }
}

#[test]
fn deliverables_that_name_none_at_either_policy() {
    let problems = refused(&[
        "policy = \"manual\"\ndeliverables = []",
        "policy = \"auto\"\ndeliverables = []",
        "deliverables = []",
    ]);
    assert_eq!(
        fields(&problems),
        ["[0].deliverables", "[1].deliverables", "[2].deliverables"]
    );
    for problem in &problems {
        assert!(
            problem
                .reason
                .contains("a stage with no deliverable leaves the field out"),
            "{problem}"
        );
    }
}

#[test]
fn an_auto_stage_that_delivers_claims() {
    let problems = refused(&[
        "deliverables = [\"claims\"]\npolicy = \"auto\"",
        "deliverables = [\"claims\"]",
    ]);
    assert_eq!(fields(&problems), ["[0].policy", "[1].policy"]);
    for problem in &problems {
        assert!(
            problem.reason.contains("`policy = \"manual\"`"),
            "{problem}"
        );
    }
}

#[test]
fn a_stage_refused_once_for_its_end() {
    let problems = refused(&["policy = \"review\"", "deliverables = [\"claim\"]"]);
    assert_eq!(fields(&problems), ["[0].policy", "[1].deliverables"]);
}

// A manual stage has one agent, and does not repeat.

#[test]
fn a_manual_stage_that_lists_several_agents() {
    let two = "agents = [{ model = \"opus\" }, { model = \"sonnet\" }]";
    let problems = refused(&[&format!(
        "deliverables = [\"change\"]\npolicy = \"manual\"\n{two}"
    )]);
    assert_eq!(fields(&problems), ["[0].agents"]);
    assert!(
        problems[0].reason.contains("a manual stage has one agent"),
        "{}",
        problems[0]
    );
}

#[test]
fn agents_that_a_stage_may_list() {
    let study = reads(&[
        "policy = \"manual\"\nagents = [{ model = \"opus\" }]",
        "policy = \"manual\"",
        "deliverables = [\"commits\"]\nagents = [{ model = \"opus\" }, { model = \"sonnet\" }]",
    ]);
    let counts: Vec<_> = study.stages.iter().map(|s| s.agents.len()).collect();
    assert_eq!(counts, [1, 0, 2]);
    assert_eq!(study.stages[2].agents[1]["model"].as_str(), Some("sonnet"));
}

#[test]
fn a_stage_whose_end_is_refused_is_judged_no_further() {
    // The first fails by its policy, the second by its deliverable and the
    // third by a retired key; what a manual stage may hold is judged on
    // none of them.
    let rest = "agents = [{ model = \"opus\" }, { model = \"sonnet\" }]\n\
                repeat = \"per-task-group\"";
    let problems = refused(&[
        &format!("policy = \"review\"\ndeliverables = [\"commits\"]\n{rest}"),
        &format!("policy = \"manual\"\ndeliverables = [\"commit\"]\n{rest}"),
        &format!("policy = \"manual\"\nwait = true\n{rest}"),
    ]);
    assert_eq!(
        fields(&problems),
        ["[0].policy", "[1].deliverables", "[2].wait"]
    );
}

// A stage's retired keys are refused naming the key that says it.

#[test]
fn a_stage_that_holds_each_retired_key() {
    let problems = refused(&[
        "ending = \"standing\"\nwait = true\nproposes = [\"decision\"]\nconversation = true",
    ]);
    assert_eq!(
        fields(&problems),
        ["[0].conversation", "[0].proposes", "[0].wait", "[0].ending"]
    );
    for (problem, says) in problems.iter().zip([
        "`policy = \"manual\"`",
        "`deliverables = [\"claims\"]`",
        "the stage before it gives `policy = \"manual\"`",
        "`policy = \"manual\"`",
    ]) {
        assert!(problem.reason.contains(says), "{problem}");
    }
}

#[test]
fn a_retired_key_whatever_its_value() {
    let problems = refused(&[
        "deliverables = [\"commits\"]\nconversation = false",
        "deliverables = [\"commits\"]\nwait = 1",
    ]);
    assert_eq!(fields(&problems), ["[0].conversation", "[1].wait"]);
}

#[test]
fn a_retired_key_beside_a_deliverable_of_no_spelling() {
    // Each field of the wrong shape is named whatever else the stage holds
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let problems = refused(&["conversation = true\ndeliverables = [\"commit\"]"]);
    assert_eq!(fields(&problems), ["[0].conversation", "[0].deliverables"]);
}

// A stage reads whether it asks for its repository's rules
// (a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).

#[test]
fn a_stages_repository_rules_read_and_are_false_when_left_out() {
    let study = reads(&[
        "deliverables = [\"change\"]\nrepository_rules = true",
        "deliverables = [\"tasks\"]\nrepository_rules = false",
        "deliverables = [\"archived\"]",
    ]);
    let asks: Vec<_> = study.stages.iter().map(|s| s.repository_rules).collect();
    assert_eq!(asks, [true, false, false]);
    for stage in &study.stages {
        assert!(stage.sections.is_empty(), "{}", stage.name);
    }
}

#[test]
fn a_repository_rules_that_is_not_a_bool() {
    let problems = refused(&["deliverables = [\"commits\"]\nrepository_rules = \"yes\""]);
    assert_eq!(fields(&problems), ["[0].repository_rules"]);
    assert_eq!(problems[0].reason, "must be true or false");
}
