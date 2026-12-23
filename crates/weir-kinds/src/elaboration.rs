use toml::Value;

use crate::fields::{boolean, field, key, strings, unnamed};
use crate::kinds::Kind;
use crate::policy::refuse_ending;
use crate::refusal::{Problems, Refusal};

/// The fields of an elaboration section the format names; every other key
/// is a section of its own.
const ELABORATION_FIELDS: [&str; 4] = ["inputs", "conclusion", "transcripts", "lands"];

/// An elaboration kind's section, read by whoever runs elaborations.
#[derive(Debug, Clone, PartialEq)]
pub struct Elaboration {
    /// The inputs a round is handed beyond its opener's; none when left
    /// out.
    pub inputs: Vec<String>,
    /// The sections a conclusion adds; none when left out.
    pub conclusion: Vec<String>,
    /// Whether earlier rounds' transcripts are handed; false when left
    /// out.
    pub transcripts: bool,
    /// What lands; nothing when left out.
    pub lands: Vec<String>,
    /// Every key of the section the format does not name, unread and as
    /// written
    /// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
    pub sections: toml::Table,
}

/// The elaboration read of a kind: its `elaboration` section, or `None`
/// when it has none, checked whole and refused naming every field that
/// fails it
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field). A
/// section that holds `ending` is refused naming it, as a stage is, since a
/// stage's policy says who ends it
/// (a-stages-end-takes-the-policy-auto-or-manual).
///
/// [`read_kinds`](crate::read_kinds) returns the section unread among the
/// kind's sections and never fails on it, so whoever runs places reads the
/// kind's stages whatever the section holds
/// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
pub fn read_elaboration(kind: &Kind) -> Result<Option<Elaboration>, Refusal> {
    let Some(section) = kind.sections.get("elaboration") else {
        return Ok(None);
    };
    let at = field(&format!("kinds.{}", key(&kind.name)), "elaboration");
    let mut problems = Problems::default();
    let Value::Table(section) = section else {
        problems.refuse(&at, "must be a table");
        return problems.finish(None);
    };
    let inputs = strings(section, "inputs", &at, &mut problems);
    let conclusion = strings(section, "conclusion", &at, &mut problems);
    refuse_ending(section, &at, &mut problems);
    let transcripts = boolean(section, "transcripts", &at, &mut problems);
    let lands = strings(section, "lands", &at, &mut problems);
    problems.finish(Some(Elaboration {
        inputs,
        conclusion,
        transcripts,
        lands,
        sections: unnamed(section, &ELABORATION_FIELDS),
    }))
}
