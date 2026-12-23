//! An elaboration kind's section is read only by whoever runs elaborations:
//! a read of the kinds returns it unread and never fails on it, and a read
//! of the elaboration checks it whole
//! (the-kind-format-is-weirs-and-read-through-weir-kinds-alone,
//! a-kind-declaration-is-checked-whole-and-refused-naming-the-field).

use super::common::read;
use crate::toml::{Table, Value};
use crate::{read_elaboration, read_kinds, Elaboration};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn both_readers_read_one_elaboration_kind() {
    let declaration = read("elaboration.toml").unwrap();
    let writeback = &declaration.kinds["writeback"];
    let stages: Vec<_> = writeback.stages.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(stages, ["write"]);
    assert!(writeback.lands);

    let section: Table = "inputs = [\"books/outline.md\"]\n\
                          conclusion = [\"what changes\"]\n\
                          transcripts = false\n\
                          lands = [\"books/\", \"design/\"]"
        .parse()
        .unwrap();
    assert_eq!(
        writeback.sections,
        [("elaboration".to_owned(), Value::Table(section))]
            .into_iter()
            .collect::<Table>()
    );

    assert_eq!(
        read_elaboration(writeback),
        Ok(Some(Elaboration {
            inputs: strings(&["books/outline.md"]),
            conclusion: strings(&["what changes"]),
            transcripts: false,
            lands: strings(&["books/", "design/"]),
            sections: Table::new(),
        }))
    );
}

#[test]
fn a_malformed_elaboration_section() {
    let declaration = read_kinds(
        "[[kinds.writeback.stages]]\nname = \"write\"\nprompt = \"prompts/writeback.md\"\n\
         deliverables = [\"commits\"]\n\n\
         [kinds.writeback.elaboration]\ntranscripts = \"no\"\n",
    )
    .expect("a malformed section never refuses its kind's stages");
    let refusal = read_elaboration(&declaration.kinds["writeback"]).unwrap_err();
    let fields: Vec<_> = refusal.problems.iter().map(|p| p.field.as_str()).collect();
    assert_eq!(fields, ["kinds.writeback.elaboration.transcripts"]);
}

#[test]
fn an_elaboration_section_that_names_its_ending() {
    let declaration = read("elaboration-ending.toml").unwrap();
    let refusal = read_elaboration(&declaration.kinds["writeback"]).unwrap_err();
    let fields: Vec<_> = refusal.problems.iter().map(|p| p.field.as_str()).collect();
    assert_eq!(fields, ["kinds.writeback.elaboration.ending"]);
    let reason = &refusal.problems[0].reason;
    assert!(reason.contains("a stage's `policy`"), "{reason}");

    // The reason is the one a stage that holds `ending` has.
    let stage = read_kinds(
        "[[kinds.talk.stages]]\nname = \"talk\"\nprompt = \"p.md\"\nending = \"standing\"\n",
    )
    .unwrap_err();
    assert_eq!(&stage.problems[0].reason, reason);
}

#[test]
fn an_elaboration_section_with_no_ending() {
    let declaration = read("no-ending.toml").unwrap();
    assert_eq!(
        read_elaboration(&declaration.kinds["notes"]),
        Ok(Some(Elaboration {
            inputs: strings(&["books/outline.md"]),
            conclusion: Vec::new(),
            transcripts: false,
            lands: Vec::new(),
            sections: Table::new(),
        }))
    );
}

#[test]
fn a_kind_with_no_elaboration_section() {
    let declaration = read("stages-only.toml").unwrap();
    assert_eq!(read_elaboration(&declaration.kinds["tidy"]), Ok(None));
}

#[test]
fn every_field_of_the_section_is_checked() {
    let declaration = read("elaboration-shapes.toml").unwrap();
    let fields = |kind: &str| -> Vec<String> {
        let refusal = read_elaboration(&declaration.kinds[kind]).unwrap_err();
        refusal.problems.into_iter().map(|p| p.field).collect()
    };
    assert_eq!(fields("scalar"), ["kinds.scalar.elaboration"]);
    assert_eq!(
        fields("shapes"),
        [
            "kinds.shapes.elaboration.inputs",
            "kinds.shapes.elaboration.conclusion",
            "kinds.shapes.elaboration.ending",
            "kinds.shapes.elaboration.transcripts",
            "kinds.shapes.elaboration.lands",
        ]
    );
}

#[test]
fn an_elaboration_section_the_format_names_nothing_of() {
    let declaration = read("elaboration-open.toml").unwrap();
    let open = read_elaboration(&declaration.kinds["open"])
        .unwrap()
        .unwrap();
    assert!(open.inputs.is_empty() && open.conclusion.is_empty() && open.lands.is_empty());
    assert!(!open.transcripts);
    assert_eq!(open.sections, "rounds = 4".parse::<Table>().unwrap());
}
