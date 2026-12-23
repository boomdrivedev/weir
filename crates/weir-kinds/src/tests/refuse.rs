//! A declaration is checked whole and refused naming every field that fails
//! it, a deliverable not of the seven spellings among them
//! (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).

use super::common::read;
use crate::{read_kinds, Problem, Refusal};

/// The fields the fixture `name` is refused naming, in the order named.
fn fields(name: &str) -> Vec<String> {
    let refusal = read(name).expect_err("the declaration is refused");
    refusal.problems.into_iter().map(|p| p.field).collect()
}

// A deliverable is one of seven spellings.

#[test]
fn two_deliverables_are_refused() {
    assert_eq!(
        read("two-deliverables.toml"),
        Err(Refusal {
            problems: vec![Problem {
                field: "kinds.bump.stages[0].deliverables".to_owned(),
                reason: "names 2 deliverables, and a stage has exactly one".to_owned(),
            }],
        })
    );
}

#[test]
fn a_spelling_not_of_the_seven_is_refused() {
    for fixture in [
        "unknown-spelling.toml",
        "report-without-path.toml",
        "claims-with-path.toml",
        "plan.toml",
    ] {
        assert_eq!(
            fields(fixture),
            ["kinds.bump.stages[0].deliverables"],
            "{fixture}"
        );
    }
    let reason = &read("unknown-spelling.toml").unwrap_err().problems[0].reason;
    assert_eq!(
        reason,
        "`commit` is not one of commits, change, tasks, archived, \
         report:<path>, committed:<path> and claims"
    );
    let reason = &read("report-without-path.toml").unwrap_err().problems[0].reason;
    assert_eq!(reason, "`report:` names no path");
}

#[test]
fn a_stage_with_neither_a_deliverable_nor_a_conversation() {
    assert_eq!(
        fields("no-deliverable.toml"),
        ["kinds.bump.stages[0].deliverables"]
    );
}

#[test]
fn a_conversation_with_a_deliverable() {
    assert_eq!(
        fields("conversation-with-deliverable.toml"),
        ["kinds.bump.stages[0].deliverables"]
    );
}

// A declaration is checked whole and refused naming the field.

#[test]
fn a_kind_with_no_stage_is_refused() {
    // A kind that does not land, its `lands` left out or false, has at
    // least one stage
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let reason = "is empty, and a kind that does not land has at least one stage";
    assert_eq!(
        read("no-stages.toml"),
        Err(Refusal {
            problems: ["kinds.empty.stages", "kinds.not-landing.stages"]
                .map(|field| Problem {
                    field: field.to_owned(),
                    reason: reason.to_owned(),
                })
                .to_vec(),
        })
    );
}

#[test]
fn a_kinds_stages_left_out_are_refused_whether_it_lands_or_not() {
    // A kind declares its stages, none as `stages = []` where it lands
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let reason = "is missing, and a kind declares its stages: one or more, \
                  or none as `stages = []` where it lands";
    assert_eq!(
        read("stages-left-out.toml"),
        Err(Refusal {
            problems: ["kinds.bare.stages", "kinds.landing.stages"]
                .map(|field| Problem {
                    field: field.to_owned(),
                    reason: reason.to_owned(),
                })
                .to_vec(),
        })
    );
}

#[test]
fn empty_stages_beside_a_lands_of_the_wrong_shape() {
    // The stages are judged against no `lands`, as a repeat is against a
    // refused end
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    assert_eq!(
        fields("no-stages-beside-a-refused-lands.toml"),
        ["kinds.train.lands"]
    );
}

#[test]
fn a_kind_with_stages_that_names_its_fix_is_refused() {
    // Only a kind that lands with no stages names its landing fix and its
    // bound, and a kind with stages is refused naming each, whether it
    // lands or not
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let refusal = read("stages-and-a-fix.toml").unwrap_err();
    let fields: Vec<_> = refusal.problems.iter().map(|p| p.field.as_str()).collect();
    assert_eq!(
        fields,
        [
            "kinds.bump.landing_fix",
            "kinds.bump.max_landing_fixes",
            "kinds.tidy.landing_fix",
            "kinds.tidy.max_landing_fixes",
        ]
    );
    for problem in &refusal.problems {
        assert!(
            problem
                .reason
                .contains("only a kind that lands with no stages names"),
            "{problem}"
        );
    }
}

#[test]
fn a_fix_of_the_wrong_shape_beside_stages() {
    // Named once, by its shape
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    assert_eq!(
        read("a-fix-of-the-wrong-shape-beside-stages.toml"),
        Err(Refusal {
            problems: vec![Problem {
                field: "kinds.bump.landing_fix".to_owned(),
                reason: "must be a kind's identity with its version written as a string, such as \"acme/fix@1\""
                    .to_owned(),
            }],
        })
    );
}

#[test]
fn a_fix_beside_stages_already_refused() {
    // Where the stages are refused, neither field is judged against them
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    assert_eq!(
        fields("a-fix-beside-stages-already-refused.toml"),
        ["kinds.landing.stages", "kinds.not-landing.stages"]
    );
}

#[test]
fn a_stage_with_no_prompt_is_refused() {
    assert_eq!(fields("no-prompt.toml"), ["kinds.bump.stages[1].prompt"]);
}

#[test]
fn a_field_of_the_wrong_shape_is_refused() {
    assert_eq!(
        fields("wrong-shapes.toml"),
        [
            "kinds.lands-yes.lands",
            "kinds.quiet-fraction.stages[0].quiet",
            "kinds.quiet-number.stages[0].quiet",
            "kinds.version-two.version",
            "kinds.version-zero.version",
        ]
    );
}

// A kind's landing fix is an identity with its version and its bound a
// count. In the test's name, "fix" means the landing fix.

#[test]
fn a_fix_in_every_form_of_a_kinds_name() {
    // Only the identity with its version is a landing fix; a bare name, a
    // name with a version and a source with a name are each refused naming
    // the field
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field,
    // a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
    let refusal = read("fix-forms.toml").unwrap_err();
    let named: Vec<_> = refusal
        .problems
        .iter()
        .map(|p| (p.field.as_str(), p.reason.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            (
                "kinds.bare.landing_fix",
                "`fix` is no identity: it names no source, and an identity is `<source>/<name>@<version>`"
            ),
            (
                "kinds.sourced.landing_fix",
                "`acme/fix` is no identity: it names no version, and an identity is `<source>/<name>@<version>`"
            ),
            (
                "kinds.versioned.landing_fix",
                "`fix@2` is no identity: it names no source, and an identity is `<source>/<name>@<version>`"
            ),
        ]
    );
}

#[test]
fn a_fix_or_a_bound_of_the_wrong_shape_is_refused() {
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let refusal = read("fix-shapes.toml").unwrap_err();
    let fields: Vec<_> = refusal.problems.iter().map(|p| p.field.as_str()).collect();
    assert_eq!(
        fields,
        [
            "kinds.bound-fraction.max_landing_fixes",
            "kinds.bound-negative.max_landing_fixes",
            "kinds.bound-string.max_landing_fixes",
            "kinds.fix-empty.landing_fix",
            "kinds.fix-number.landing_fix",
            "kinds.fix-path.landing_fix",
            "kinds.fix-space.landing_fix",
            "kinds.fix-version-zero.landing_fix",
        ]
    );
    for problem in &refusal.problems {
        let expected = match problem.field.as_str() {
            "kinds.fix-number.landing_fix" => {
                "must be a kind's identity with its version written as a string, such as \"acme/fix@1\""
            }
            field if field.ends_with(".max_landing_fixes") => "must be an integer of at least 0",
            _ => "is no identity",
        };
        assert!(problem.reason.contains(expected), "{problem}");
    }
}

#[test]
fn a_quiet_time_of_more_than_one_part_is_refused() {
    assert_eq!(
        read("quiet-parts.toml"),
        Err(Refusal {
            problems: vec![Problem {
                field: "kinds.bump.stages[0].quiet".to_owned(),
                reason: "`1h30m` is not one whole number followed by s, m or h, such as 45m"
                    .to_owned(),
            }],
        })
    );
}

#[test]
fn every_other_shape_the_format_names_is_checked() {
    assert_eq!(
        fields("more-shapes.toml"),
        [
            "kinds.branch-empty.branch",
            "kinds.branch-empty.starts_unready",
            "kinds.loose",
            "kinds.stage-shapes.stages[0].name",
            "kinds.stage-shapes.stages[0].prompt",
            "kinds.stage-shapes.stages[0].deliverables",
            "kinds.stage-shapes.stages[0].agents",
            "kinds.stage-shapes.stages[0].wait",
            "kinds.stage-shapes.stages[0].quiet",
            "kinds.stage-shapes.stages[0].on_fail",
            "kinds.stage-shapes.stages[0].max_send_backs",
            "kinds.stage-shapes.stages[1].conversation",
            "kinds.stage-shapes.stages[2].deliverables",
            "kinds.stages-strings.stages",
        ]
    );
    assert_eq!(fields("kinds-not-a-table.toml"), ["kinds"]);
}

#[test]
fn standing_instructions_of_the_wrong_shape() {
    let refusal = read("standing-shapes.toml").unwrap_err();
    assert_eq!(
        refusal.problems,
        [
            Problem {
                field: "kinds.bump.stages[0].standing".to_owned(),
                reason: "must be a non-empty string".to_owned(),
            },
            Problem {
                field: "kinds.bump.stages[1].standing".to_owned(),
                reason: "must be a non-empty string".to_owned(),
            },
        ]
    );
}

#[test]
fn a_send_back_naming_no_stage_of_its_kind_is_refused() {
    let refusal = read("send-back-to-nowhere.toml").unwrap_err();
    assert_eq!(
        refusal.problems,
        [Problem {
            field: "kinds.bump.stages[0].on_fail".to_owned(),
            reason: "`deploy` names no stage of this kind".to_owned(),
        }]
    );
}

#[test]
fn two_stages_of_one_kind_share_a_name() {
    let refusal = read("duplicate-stage.toml").unwrap_err();
    assert_eq!(
        refusal.problems,
        [Problem {
            field: "kinds.bump.stages[1].name".to_owned(),
            reason: "`code` is the name of stages[0] too".to_owned(),
        }]
    );
}

#[test]
fn every_failing_field_is_named() {
    // A refusal is the Err of the read: no kind comes back beside it.
    assert_eq!(
        fields("two-faults.toml"),
        ["kinds.bare.stages", "kinds.bump.stages[1].prompt"]
    );
}

#[test]
fn a_hibernate_of_the_wrong_shape() {
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let refusal = read("hibernate-shapes.toml").unwrap_err();
    let problems: Vec<_> = (0..3)
        .map(|n| Problem {
            field: format!("kinds.talk.stages[{n}].hibernate"),
            reason: "must be true or false".to_owned(),
        })
        .collect();
    assert_eq!(refusal.problems, problems);
}

#[test]
fn a_proposes_of_the_wrong_shape() {
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let refusal = read("proposes-shapes.toml").unwrap_err();
    let problem = |n: usize, reason: &str| Problem {
        field: format!("kinds.study.stages[{n}].proposes"),
        reason: reason.to_owned(),
    };
    assert_eq!(
        refusal.problems,
        [
            problem(0, "must be an array of strings"),
            problem(1, "must be an array of strings"),
            problem(
                2,
                "names a kind of claim by an empty string, and each kind of claim it proposes has a name",
            ),
        ]
    );
}

#[test]
fn text_that_is_not_toml_is_refused() {
    let refusal = read_kinds("[[kinds.bump.stages]]\nname = \"code\"\nprompt = \n").unwrap_err();
    assert_eq!(refusal.problems.len(), 1);
    let problem = &refusal.problems[0];
    assert_eq!(problem.field, "line 3, column 10");
    assert!(!problem.reason.is_empty());
}

#[test]
fn a_key_a_path_cannot_hold_bare_is_quoted() {
    // A kind's key is a name
    // (a-kinds-identity-is-its-source-name-and-version); a stage's key
    // under its kind's `agents` need not be.
    let refusal = read_kinds("[kinds.bump.agents.stages]\n\"a.b\" = 3\n").unwrap_err();
    let fields: Vec<_> = refusal.problems.iter().map(|p| p.field.as_str()).collect();
    assert_eq!(fields, ["kinds.bump.agents.stages.\"a.b\""]);
}

#[test]
fn a_refusal_reads_one_problem_a_line() {
    let refusal = read("two-faults.toml").unwrap_err();
    assert_eq!(
        refusal.to_string(),
        "kinds.bare.stages: is missing, and a kind declares its stages: \
         one or more, or none as `stages = []` where it lands\n\
         kinds.bump.stages[1].prompt: is missing, and every stage has a prompt"
    );
}
