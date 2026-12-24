//! A kind that lands, of either format, reads what its merges land as, and a
//! `lands_as` the format does not allow is refused naming it
//! (flume-lands-a-place-under-its-title-and-its-kinds-type,
//! a-kind-declaration-is-checked-whole-and-refused-naming-the-field).

use proptest::prelude::*;

use super::statechart::{fields, kind, refused, statechart};
use crate::read_kinds;
use crate::toml::Value;

/// A simple kind `name` with no stages, its table's own `fields`.
fn simple(name: &str, fields: &str) -> String {
    format!("[kinds.{name}]\nstages = []\n{fields}\n\n")
}

#[test]
fn a_kind_reads_what_its_lands_as_says() {
    let staged = "[kinds.staged]\nlands = true\nlands_as = \"feat\"\n\n\
                  [[kinds.staged.stages]]\nname = \"code\"\nprompt = \"p.md\"\n\
                  deliverables = [\"commits\"]\n\n";
    let declaration = read_kinds(&format!(
        "{staged}{}{}",
        simple("bare", "lands = true\nlands_as = \"docs\""),
        simple("silent", "lands = true"),
    ))
    .unwrap();
    let lands_as = |name: &str| declaration.kinds[name].lands_as.as_deref();
    assert_eq!(lands_as("staged"), Some("feat"));
    assert_eq!(lands_as("bare"), Some("docs"));
    assert_eq!(lands_as("silent"), None);
    for kind in declaration.kinds.values() {
        assert!(kind.sections.is_empty(), "{}", kind.name);
    }

    let persona = statechart(
        &kind(
            "persona",
            "title = \"Persona\"\nlands = true\nlands_as = \"feat\"",
        ),
        "persona",
    );
    assert_eq!(persona.lands_as.as_deref(), Some("feat"));
    assert!(persona.sections.is_empty());
}

#[test]
fn a_lands_as_that_is_no_word() {
    let text: String = ["\"Feat\"", "\"feat!\"", "\"\"", "3"]
        .iter()
        .enumerate()
        .map(|(n, value)| {
            simple(
                &format!("k{n}"),
                &format!("lands = true\nlands_as = {value}"),
            )
        })
        .collect();
    assert_eq!(
        fields(&refused(&text)),
        [
            "kinds.k0.lands_as",
            "kinds.k1.lands_as",
            "kinds.k2.lands_as",
            "kinds.k3.lands_as",
        ]
    );
}

#[test]
fn a_lands_as_on_a_kind_that_does_not_land() {
    let refusal = refused(
        "[kinds.bump]\nlands_as = \"feat\"\n\n[[kinds.bump.stages]]\nname = \"code\"\n\
         prompt = \"p.md\"\ndeliverables = [\"commits\"]\n",
    );
    assert_eq!(fields(&refusal), ["kinds.bump.lands_as"]);
    assert!(
        refusal.problems[0].reason.contains("does not land"),
        "{refusal}"
    );
}

#[test]
fn a_lands_as_of_no_word_on_a_kind_that_does_not_land_is_named_once() {
    let refusal = refused(&kind("persona", "title = \"Persona\"\nlands_as = \"Feat\""));
    assert_eq!(fields(&refusal), ["kinds.persona.lands_as"]);
    assert!(refusal.problems[0].reason.contains("one word"), "{refusal}");
}

#[test]
fn a_lands_as_beside_a_lands_already_refused() {
    let refusal = refused(&format!(
        "{}{}",
        simple("a", "lands = \"yes\"\nlands_as = \"feat\""),
        simple("b", "lands = \"yes\"\nlands_as = \"Feat\""),
    ));
    assert_eq!(
        fields(&refusal),
        ["kinds.a.lands", "kinds.b.lands", "kinds.b.lands_as"]
    );
}

#[test]
fn a_statechart_kinds_lands_as_refused() {
    let refusal = refused(&format!(
        "{}\n{}",
        kind(
            "a",
            "title = \"A\"\nlands = true\nlands_as = \"Feat\"\nlanding_fix = \"fix\""
        ),
        kind("b", "title = \"B\"\nlands_as = \"feat\"")
    ));
    assert_eq!(
        fields(&refusal),
        [
            "kinds.a.lands_as",
            "kinds.a.landing_fix",
            "kinds.b.lands_as"
        ]
    );
    assert!(
        refusal.problems[2].reason.contains("does not land"),
        "{refusal}"
    );
}

#[test]
fn agents_beside_a_lands_as_with_no_stages() {
    // A table that holds `lands_as` declares a kind, and a kind declares its
    // stages (a-kinds-agents-tables-are-returned-as-written).
    let refusal = refused(
        "[kinds.train]\nlands_as = \"feat\"\nlands = true\n\n\
         [kinds.train.agents]\nmodel = \"opus\"\n",
    );
    assert_eq!(fields(&refusal), ["kinds.train.stages"]);
    let refusal =
        refused("[kinds.train]\nlands_as = \"feat\"\n\n[kinds.train.agents]\nmodel = \"opus\"\n");
    assert!(
        fields(&refusal).contains(&"kinds.train.stages"),
        "{refusal}"
    );
}

proptest! {
    // One word of ASCII lowercase letters reads as written, held against no
    // list of types, and any other text is refused
    // (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn any_lands_as_reads_where_it_is_one_lowercase_word(
        text in prop_oneof!["[a-z]{1,12}", "(?s).{0,12}"],
    ) {
        let word = !text.is_empty() && text.chars().all(|c| c.is_ascii_lowercase());
        let value = Value::String(text.clone());
        let read = read_kinds(&simple("k", &format!("lands = true\nlands_as = {value}")));
        prop_assert_eq!(read.is_ok(), word);
        if let Ok(declaration) = read {
            prop_assert_eq!(declaration.kinds["k"].lands_as.as_deref(), Some(text.as_str()));
        }
    }
}
