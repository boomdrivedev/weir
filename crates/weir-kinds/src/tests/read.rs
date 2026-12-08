//! A declaration reads into its kinds and their stages, each deliverable
//! reads as its form, and a section the reader does not know never fails
//! the read
//! (a-kind-declaration-is-checked-whole-and-refused-naming-the-field,
//! the-kind-format-is-weirs-and-read-through-weir-kinds-alone).

use std::time::Duration;

use proptest::prelude::*;

use super::common::read;
use crate::toml::{Table, Value};
use crate::{read_kinds, Deliverable, End, Repeat};

fn table(text: &str) -> Table {
    text.parse().unwrap()
}

// A declaration reads into its kinds.

#[test]
fn a_kind_reads_with_every_field() {
    let declaration = read("bump.toml").unwrap();
    assert_eq!(declaration.kinds.keys().collect::<Vec<_>>(), ["bump"]);
    let bump = &declaration.kinds["bump"];
    assert_eq!(bump.name, "bump");
    assert_eq!(bump.version, 2);
    assert_eq!(bump.branch, "bump");
    assert!(!bump.starts_unready);
    assert!(bump.lands);
    let stages: Vec<_> = bump.stages.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(stages, ["code", "review"]);
    assert!(bump.sections.is_empty());
    assert!(declaration.sections.is_empty());
}

#[test]
fn fields_left_out_read_as_the_format_says() {
    let declaration = read("stages-only.toml").unwrap();
    let tidy = &declaration.kinds["tidy"];
    assert_eq!(tidy.version, 1);
    assert_eq!(tidy.branch, "tidy");
    assert!(!tidy.starts_unready);
    assert!(!tidy.lands);
    let code = &tidy.stages[0];
    assert!(code.agents.is_empty());
    assert!(!code.wait);
}

#[test]
fn a_declaration_with_no_kinds() {
    let declaration = read("no-kinds.toml").unwrap();
    assert!(declaration.kinds.is_empty());
    assert!(declaration.sections.is_empty());
}

#[test]
fn a_kind_that_lands_with_no_stages() {
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let declaration = read("lands-with-no-stages.toml").unwrap();
    assert_eq!(declaration.kinds.keys().collect::<Vec<_>>(), ["train"]);
    assert!(declaration.settings.is_empty());
    let train = &declaration.kinds["train"];
    assert_eq!(train.name, "train");
    assert_eq!(train.version, 1);
    assert_eq!(train.branch, "train");
    assert!(train.lands);
    assert!(train.stages.is_empty());
    assert!(train.sections.is_empty());
}

#[test]
fn a_kind_with_no_stages_holds_what_any_kind_holds() {
    // What its version, `starts_unready` and `agents` mean for a kind that
    // runs no agent is its reader's
    // (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    let declaration = read("no-stages-holds-the-rest.toml").unwrap();
    assert!(declaration.settings.is_empty());
    let train = &declaration.kinds["train"];
    assert_eq!(train.version, 2);
    assert_eq!(train.branch, "train");
    assert!(train.starts_unready);
    assert!(train.lands);
    assert!(train.stages.is_empty());
    assert_eq!(train.agents.every_stage, table(r#"model = "opus""#));
    assert!(train.agents.stages.is_empty());
    assert_eq!(train.sections, table(r#"owner = "release""#));
}

// A kind that lands with no stages may name its landing fix and its bound.
// In the test's name, "fix" means the landing fix.

#[test]
fn a_kind_that_lands_with_no_stages_names_its_fix() {
    // (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
    let declaration = read("names-its-fix.toml").unwrap();
    assert_eq!(declaration.kinds.keys().collect::<Vec<_>>(), ["train"]);
    assert!(declaration.settings.is_empty());
    let train = &declaration.kinds["train"];
    assert_eq!(train.version, 1);
    assert!(train.lands);
    assert!(train.stages.is_empty());
    let landing_fix = train.landing_fix.as_ref().unwrap();
    assert_eq!(
        (
            landing_fix.to_string(),
            landing_fix.source(),
            landing_fix.name(),
            landing_fix.version(),
        ),
        ("acme/fix@1".to_owned(), "acme", "fix", 1)
    );
    assert_eq!(train.max_landing_fixes, Some(2));
    assert!(train.sections.is_empty());
}

#[test]
fn a_fix_and_its_bound_left_out_are_returned_left_out() {
    // The format gives neither a default
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let train = &read("lands-with-no-stages.toml").unwrap().kinds["train"];
    assert!(train.stages.is_empty());
    assert_eq!(train.landing_fix, None);
    assert_eq!(train.max_landing_fixes, None);
}

#[test]
fn a_bound_without_a_fix() {
    let train = &read("a-bound-without-a-fix.toml").unwrap().kinds["train"];
    assert_eq!(train.max_landing_fixes, Some(0));
    assert_eq!(train.landing_fix, None);
    assert!(train.sections.is_empty());
}

#[test]
fn the_fields_old_spellings_are_sections() {
    // `fix` and `max_fixes` are no fields the format names, so each is a
    // section, unread and unrefused
    // (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
    let train = &read("the-fields-old-spellings.toml").unwrap().kinds["train"];
    assert!(train.stages.is_empty());
    assert_eq!(train.landing_fix, None);
    assert_eq!(train.max_landing_fixes, None);
    assert_eq!(train.sections, table("fix = \"fix\"\nmax_fixes = 2"));
}

// A stage reads with its name, prompt and end.

#[test]
fn a_stage_reads_with_its_settings() {
    let bump = &read("bump.toml").unwrap().kinds["bump"];
    let review = &bump.stages[1];
    assert_eq!(review.name, "review");
    assert_eq!(review.prompt, "prompts/bump-review.md");
    assert_eq!(review.end, End::Conversation);
    assert!(review.wait);
    assert_eq!(review.agents, [table(r#"beside = "operator""#)]);
    assert_eq!(review.on_fail.as_deref(), Some("code"));
    assert_eq!(review.max_send_backs, Some(3));

    let code = &bump.stages[0];
    assert_eq!(code.prompt, "prompts/bump-code.md");
    assert_eq!(code.end, End::Deliverable(Deliverable::Commits));
    assert_eq!(
        code.agents,
        [table("program = \"claude\"\nmodel = \"opus\"")]
    );
    assert!(code.sections.is_empty());
}

#[test]
fn settings_left_out_are_returned_left_out() {
    let code = &read("stages-only.toml").unwrap().kinds["tidy"].stages[0];
    assert_eq!(code.quiet, None);
    assert_eq!(code.on_fail, None);
    assert_eq!(code.max_send_backs, None);
    assert_eq!(code.repeat, None);
}

// A stage names what it makes besides its deliverable.

#[test]
fn a_stage_reads_what_it_makes() {
    let spike = &read("makes.toml").unwrap().kinds["spike"];
    assert_eq!(spike.stages[0].makes, ["preview", "page"]);
    assert!(spike.stages[0].sections.is_empty());
}

#[test]
fn a_stage_that_names_nothing_it_makes_makes_nothing() {
    let spike = &read("makes.toml").unwrap().kinds["spike"];
    assert!(spike.stages[1].makes.is_empty());
    let code = &read("stages-only.toml").unwrap().kinds["tidy"].stages[0];
    assert!(code.makes.is_empty());
}

// A stage reads its standing instructions' path as written.

#[test]
fn a_stage_reads_its_standing_instructions() {
    let bump = &read("bump.toml").unwrap().kinds["bump"];
    assert_eq!(
        bump.stages[0].standing.as_deref(),
        Some("prompts/bump-code-standing.md")
    );
    assert!(bump.stages[0].sections.is_empty());
    assert_eq!(bump.stages[1].standing, None);
    let code = &read("stages-only.toml").unwrap().kinds["tidy"].stages[0];
    assert_eq!(code.standing, None);
}

// A stage's quiet time is one whole number of s, m or h.

#[test]
fn a_stages_quiet_time_reads_as_a_duration() {
    let wait = &read("quiet-times.toml").unwrap().kinds["wait"];
    let quiet: Vec<_> = wait.stages.iter().map(|s| s.quiet).collect();
    assert_eq!(
        quiet,
        [
            Some(Duration::from_secs(45 * 60)),
            Some(Duration::from_secs(90)),
            Some(Duration::from_secs(2 * 60 * 60)),
        ]
    );
}

// A stage reads whether it hibernates, as written, and left out when left
// out (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).

#[test]
fn a_stage_reads_whether_it_hibernates() {
    let talk = &read("hibernates.toml").unwrap().kinds["talk"];
    let hibernates: Vec<_> = talk
        .stages
        .iter()
        .map(|s| (s.name.as_str(), s.hibernate))
        .collect();
    assert_eq!(
        hibernates,
        [
            ("draft", Some(true)),
            ("code", Some(false)),
            ("review", None)
        ]
    );
    for stage in &talk.stages {
        assert!(stage.sections.is_empty(), "{}", stage.name);
    }
}

#[test]
fn any_stage_may_hibernate() {
    // A conversation that waits and a stage that repeats each hibernate:
    // weir judges `hibernate` against no other field of the stage
    // (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    let talk = &read("hibernate-on-any-stage.toml").unwrap().kinds["talk"];
    let draft = &talk.stages[0];
    assert_eq!(draft.name, "draft");
    assert_eq!(draft.end, End::Conversation);
    assert!(draft.wait);
    assert_eq!(draft.hibernate, Some(true));
    let build = &talk.stages[1];
    assert_eq!(build.name, "build");
    assert_eq!(build.end, End::Deliverable(Deliverable::Tasks));
    assert_eq!(build.repeat, Some(Repeat::PerTaskGroup));
    assert_eq!(build.hibernate, Some(true));
}

#[test]
fn a_hibernate_on_a_kinds_table_is_a_section() {
    // On a kind's table `hibernate` is no field the format names, and is
    // never read as its stages'
    // (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
    let talk = &read("hibernate-on-a-kind.toml").unwrap().kinds["talk"];
    assert_eq!(talk.sections, table("hibernate = true"));
    let draft = &talk.stages[0];
    assert_eq!(draft.name, "draft");
    assert_eq!(draft.hibernate, None);
}

// A stage reads the kinds of claims it proposes, as written, and none when
// left out or declared empty
// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).

#[test]
fn a_stage_reads_the_kinds_it_proposes() {
    let study = &read("proposes.toml").unwrap().kinds["study"];
    let proposes: Vec<_> = study
        .stages
        .iter()
        .map(|s| (s.name.as_str(), s.proposes.clone()))
        .collect();
    assert_eq!(
        proposes,
        [
            (
                "conclude",
                vec!["narrative".to_owned(), "decision".to_owned()]
            ),
            ("review", Vec::new()),
            ("gather", Vec::new()),
        ]
    );
    for stage in &study.stages {
        assert!(stage.sections.is_empty(), "{}", stage.name);
    }
}

#[test]
fn any_stage_may_propose() {
    // A conversation that waits and hibernates, and a stage that repeats,
    // each propose: weir judges `proposes` against no other field of the
    // stage (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    let study = &read("proposes-on-any-stage.toml").unwrap().kinds["study"];
    let conclude = &study.stages[0];
    assert_eq!(conclude.name, "conclude");
    assert_eq!(conclude.end, End::Conversation);
    assert!(conclude.wait);
    assert_eq!(conclude.hibernate, Some(true));
    assert_eq!(conclude.proposes, ["decision"]);
    let build = &study.stages[1];
    assert_eq!(build.name, "build");
    assert_eq!(build.end, End::Deliverable(Deliverable::Tasks));
    assert_eq!(build.repeat, Some(Repeat::PerTaskGroup));
    assert_eq!(build.proposes, ["term"]);
}

#[test]
fn a_proposes_on_a_kinds_table_is_a_section() {
    // On a kind's table `proposes` is no field the format names, and is
    // never read as its stages'
    // (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
    let study = &read("proposes-on-a-kind.toml").unwrap().kinds["study"];
    assert_eq!(study.sections, table("proposes = [\"decision\"]"));
    let conclude = &study.stages[0];
    assert_eq!(conclude.name, "conclude");
    assert!(conclude.proposes.is_empty());
}

// A name is held against no list of kinds of claims, and reads as written,
// its case kept (weir-resolves-no-kind-name-and-checks-no-agent-setting,
// a-rule-over-every-input-is-one-property-test).

/// A declaration of one kind, `study`, with one conversation, `conclude`,
/// whose `proposes` is `names`, each name quoted as TOML needs.
fn proposing(names: &[String]) -> String {
    let proposes = Value::Array(names.iter().cloned().map(Value::String).collect());
    format!(
        "[[kinds.study.stages]]\n\
         name = \"conclude\"\n\
         prompt = \"prompts/study-conclude.md\"\n\
         conversation = true\n\
         proposes = {proposes}\n"
    )
}

#[test]
fn a_kind_of_claim_the_format_does_not_know() {
    let declaration = read_kinds(&proposing(&["ruling".to_owned(), "Decision".to_owned()]))
        .expect("a kind of claim the format does not know is not refused");
    assert_eq!(
        declaration.kinds["study"].stages[0].proposes,
        ["ruling", "Decision"]
    );
}

proptest! {
    #[test]
    fn any_kind_of_claim_named_reads_as_written(
        names in prop::collection::vec("(?s).{1,12}", 0..=6),
    ) {
        let declaration = read_kinds(&proposing(&names)).unwrap();
        prop_assert_eq!(&declaration.kinds["study"].stages[0].proposes, &names);
    }
}

// A deliverable is one of seven spellings.

#[test]
fn each_spelling_reads_as_its_form() {
    let every = &read("seven-deliverables.toml").unwrap().kinds["every"];
    let ends: Vec<_> = every.stages.iter().map(|s| s.end.clone()).collect();
    assert_eq!(
        ends,
        [
            End::Deliverable(Deliverable::Commits),
            End::Deliverable(Deliverable::Change),
            End::Deliverable(Deliverable::Tasks),
            End::Deliverable(Deliverable::Archived),
            End::Deliverable(Deliverable::Report("out/conclusion.md".to_owned())),
            End::Deliverable(Deliverable::Committed("docs/verify.md".to_owned())),
            End::Deliverable(Deliverable::Plan),
        ]
    );
    let spellings: Vec<_> = ends
        .iter()
        .map(|end| match end {
            End::Deliverable(deliverable) => deliverable.to_string(),
            End::Conversation => panic!("no stage here is a conversation"),
        })
        .collect();
    assert_eq!(
        spellings,
        [
            "commits",
            "change",
            "tasks",
            "archived",
            "report:out/conclusion.md",
            "committed:docs/verify.md",
            "plan",
        ]
    );
}

#[test]
fn a_stage_that_delivers_a_plan() {
    let declaration = read_kinds(
        "[[kinds.draft.stages]]\n\
         name = \"plan\"\n\
         prompt = \"prompts/plan.md\"\n\
         deliverables = [\"plan\"]\n",
    )
    .unwrap();
    let plan = &declaration.kinds["draft"].stages[0];
    assert_eq!(plan.name, "plan");
    assert_eq!(plan.end, End::Deliverable(Deliverable::Plan));
    let End::Deliverable(deliverable) = &plan.end else {
        panic!("the stage is no conversation");
    };
    assert_eq!(deliverable.to_string(), "plan");
}

// A section the reader does not know never fails the read.

#[test]
fn a_tools_own_table_beside_the_kinds() {
    let with = read("profiles.toml").unwrap();
    let without = read("stages-only.toml").unwrap();
    assert_eq!(with.kinds, without.kinds);
    assert_eq!(
        with.sections,
        table("[profiles.fast]\nquiet = 45\nstages = \"none\"")
    );
}

#[test]
fn an_unknown_field_on_a_stage() {
    let tidy = &read("unknown-field.toml").unwrap().kinds["tidy"];
    let code = &tidy.stages[0];
    assert_eq!(code.name, "code");
    assert_eq!(code.end, End::Deliverable(Deliverable::Commits));
    assert_eq!(code.sections, table("colour = 3"));
    assert_eq!(tidy.sections, table(r#"owner = "docs""#));
}
