//! A kind of either format names its change reader by the plugin that gives
//! it, returned as written, left out as none, and refused naming the field
//! where it is no plugin's name
//! (a-kind-names-its-change-reader-by-the-plugin-that-gives-it).

use proptest::prelude::*;

use crate::toml::Value;
use crate::{check_name, read_kinds, Declaration, Problem};

const A_PLUGINS_NAME_IS: &str = "a plugin's name is one or more ASCII letters, digits, `_` and `-`";

const A_STRING: &str = "must be a plugin's name written as a string";

/// The declaration `text` read, which must read.
fn reads(text: &str) -> Declaration {
    read_kinds(text).unwrap_or_else(|refusal| panic!("refused:\n{refusal}\n---\n{text}"))
}

/// The problems the declaration `text` is refused with, which must be
/// refused.
fn refused(text: &str) -> Vec<Problem> {
    match read_kinds(text) {
        Ok(declaration) => panic!("read: {declaration:?}\n---\n{text}"),
        Err(refusal) => refusal.problems,
    }
}

/// The fields the problems name, in their order.
fn fields(problems: &[Problem]) -> Vec<&str> {
    problems.iter().map(|p| p.field.as_str()).collect()
}

/// A declaration of the kind `name` with `fields` and one stage.
fn with_a_stage(name: &str, fields: &str) -> String {
    format!(
        "[kinds.{name}]\n{fields}\n\n[[kinds.{name}.stages]]\nname = \"draft\"\n\
         prompt = \"prompts/draft.md\"\ndeliverables = [\"change\"]\n\n"
    )
}

/// A declaration of the statechart kind `name` with `fields`, its one
/// region starting in `initial` and holding the state `done`.
fn with_a_region(name: &str, fields: &str, initial: &str) -> String {
    format!(
        "[kinds.{name}]\ntitle = \"Persona test\"\n{fields}\n\n\
         [kinds.{name}.regions.stages]\ninitial = \"{initial}\"\n\
         states.done = {{ final = true }}\n\n"
    )
}

proptest! {
    // Any text is read or refused by the one rule of a name, in both
    // formats (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn any_text_is_read_or_refused_by_the_one_rule_of_a_name(
        text in prop_oneof!["(?s).{0,12}", "[A-Za-z0-9_-]{1,12}"],
    ) {
        let field = format!("change_reader = {}", Value::String(text.clone()));
        let simple = read_kinds(&with_a_stage("k", &field))
            .map(|declaration| declaration.kinds["k"].change_reader.clone());
        let statechart = read_kinds(&with_a_region("k", &field, "done"))
            .map(|declaration| declaration.statecharts["k"].change_reader.clone());
        for read in [simple, statechart] {
            match (check_name(&text), read) {
                (Ok(()), read) => prop_assert_eq!(read, Ok(Some(text.clone()))),
                (Err(_), Ok(read)) => prop_assert!(false, "{:?} read as {:?}", text, read),
                (Err(_), Err(refusal)) => {
                    prop_assert_eq!(fields(&refusal.problems), ["kinds.k.change_reader"]);
                }
            }
        }
    }
}

mod simple {
    use super::*;
    use crate::Kind;

    /// The one kind `name` of the declaration `text`.
    fn kind(text: &str, name: &str) -> Kind {
        reads(text).kinds[name].clone()
    }

    /// The problems of one kind for each of `values`, its `change_reader`
    /// that value, which must name each kind's `change_reader` once.
    fn each_refused(values: &[&str]) -> Vec<Problem> {
        let text: String = values
            .iter()
            .enumerate()
            .map(|(n, value)| with_a_stage(&format!("k{n}"), &format!("change_reader = {value}")))
            .collect();
        let problems = refused(&text);
        let expected: Vec<String> = (0..values.len())
            .map(|n| format!("kinds.k{n}.change_reader"))
            .collect();
        assert_eq!(fields(&problems), expected);
        problems
    }

    // A kind may name its change reader.

    #[test]
    fn a_kind_with_stages_names_its_change_reader() {
        let propose = kind(
            &with_a_stage("propose", "change_reader = \"openspec\"\nowner = \"docs\""),
            "propose",
        );
        assert_eq!(propose.change_reader.as_deref(), Some("openspec"));
        assert_eq!(propose.stages.len(), 1);
        assert_eq!(propose.sections.keys().collect::<Vec<_>>(), ["owner"]);
    }

    #[test]
    fn a_kind_that_lands_with_no_stages_names_its_change_reader() {
        let train = kind(
            "[kinds.train]\nlands = true\nstages = []\nchange_reader = \"openspec\"\n",
            "train",
        );
        assert!(train.lands);
        assert!(train.stages.is_empty());
        assert_eq!(train.change_reader.as_deref(), Some("openspec"));
        assert!(train.sections.is_empty());
    }

    #[test]
    fn a_plugin_that_no_host_holds() {
        let propose = kind(
            &with_a_stage("propose", "change_reader = \"no-such_plugin2\""),
            "propose",
        );
        assert_eq!(propose.change_reader.as_deref(), Some("no-such_plugin2"));
    }

    // A change reader left out is returned left out.

    #[test]
    fn a_kind_that_names_no_change_reader() {
        let propose = kind(&with_a_stage("propose", ""), "propose");
        assert_eq!(propose.change_reader, None);
        assert!(propose.sections.is_empty());
    }

    // A change reader is a plugin's name.

    #[test]
    fn a_change_reader_that_is_no_plugins_name() {
        let problems = each_refused(&[
            r#""""#,
            r#""open spec""#,
            r#""openspec@1""#,
            r#""acme/openspec""#,
            r#""../plugin-openspec/change-reader.toml""#,
        ]);
        let faults = [
            "is empty",
            "holds ' '",
            "holds '@'",
            "holds '/'",
            "holds '.'",
        ];
        for (problem, fault) in problems.iter().zip(faults) {
            assert_eq!(problem.reason, format!("{fault}, and {A_PLUGINS_NAME_IS}"));
        }
    }

    #[test]
    fn a_change_reader_that_is_not_a_string() {
        for problem in each_refused(&["3", r#"["openspec"]"#, r#"{ plugin = "openspec" }"#]) {
            assert!(problem.reason.starts_with(A_STRING), "{problem}");
        }
    }

    // It is refused after the kind's other fields, and it declares a kind.

    #[test]
    fn a_change_reader_refused_after_the_kinds_other_fields() {
        let problems = refused(
            "[kinds.train]\nlands = true\nstages = []\nchange_reader = \"\"\n\
             max_landing_fixes = -1\nlanding_fix = \"fix\"\n",
        );
        assert_eq!(
            fields(&problems),
            [
                "kinds.train.landing_fix",
                "kinds.train.max_landing_fixes",
                "kinds.train.change_reader",
            ]
        );
    }

    #[test]
    fn agents_beside_a_change_reader_with_no_stages() {
        // A table that holds `change_reader` is a kind and never settings
        // (a-kinds-agents-tables-are-returned-as-written).
        let problems = refused(
            "[kinds.propose]\nchange_reader = \"openspec\"\n\n[kinds.propose.agents]\n\
             model = \"opus\"\n",
        );
        assert_eq!(fields(&problems), ["kinds.propose.stages"]);
        assert!(
            problems[0].reason.contains("a kind declares its stages"),
            "{problems:?}"
        );
    }
}

mod statechart {
    use super::*;

    // A statechart kind names its change reader by a plugin's name.

    #[test]
    fn a_statechart_kind_that_does_not_land_names_its_change_reader() {
        let declaration = reads(&with_a_region(
            "persona",
            "change_reader = \"openspec\"",
            "done",
        ));
        let persona = &declaration.statecharts["persona"];
        assert!(!persona.lands);
        assert_eq!(persona.change_reader.as_deref(), Some("openspec"));
        assert!(persona.sections.is_empty());
    }

    #[test]
    fn a_statechart_kinds_change_reader_that_is_no_plugins_name() {
        let problems = refused(&format!(
            "{}{}",
            with_a_region("a", "change_reader = \"../change-reader.toml\"", "done"),
            with_a_region("b", "change_reader = 3", "done"),
        ));
        assert_eq!(
            fields(&problems),
            ["kinds.a.change_reader", "kinds.b.change_reader"]
        );
        assert_eq!(
            problems[0].reason,
            format!("holds '.', and {A_PLUGINS_NAME_IS}")
        );
        assert!(problems[1].reason.starts_with(A_STRING), "{problems:?}");
    }

    #[test]
    fn a_statechart_kinds_change_reader_is_refused_last() {
        let problems = refused(&with_a_region(
            "persona",
            "change_reader = \"a b\"\nmax_landing_fixes = -1\nlands = true",
            "nowhere",
        ));
        assert_eq!(
            fields(&problems),
            [
                "kinds.persona.regions.stages.initial",
                "kinds.persona.max_landing_fixes",
                "kinds.persona.change_reader",
            ]
        );
    }
}
