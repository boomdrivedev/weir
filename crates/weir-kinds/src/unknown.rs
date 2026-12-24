//! The keys of a kind that the format does not name, each with the table
//! that holds it and the key to write in its place
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
//! Each list is worked out from the `sections` of a kind that was read.

use std::collections::BTreeMap;
use std::fmt;

use toml::{Table, Value};
use weir_engine::{Effect, Region, State};
use weir_policy::closest;

use crate::fields::field;
use crate::kinds::{Kind, KindSettings, KIND_FIELDS, STAGE_FIELDS};
use crate::package::PackageKind;
use crate::statechart::{
    in_name_order, StatechartKind, DECISION_FIELDS, EFFECT_FIELDS,
    KIND_FIELDS as STATECHART_KIND_FIELDS, REGION_FIELDS, STATE_FIELDS, TRANSITION_FIELDS,
};

/// The section of a kind's own table that
/// [`read_elaboration`](crate::read_elaboration) reads, a name of that
/// table beside its constant's.
const ELABORATION: &str = "elaboration";

/// The keys of a kind's own table that took a new name, each with it
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
const RENAMED: [(&str, &str); 2] = [("fix", "landing_fix"), ("max_fixes", "max_landing_fixes")];

/// The keys that hold words for a person, which are close to no name.
const FOR_A_PERSON: [&str; 2] = ["doc", "note"];

/// One key of a kind that the kind format does not name, and where it
/// stands (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
///
/// weir refuses none: the kind reads, and the key's value is returned in
/// the `sections` of the table that holds it
/// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone). The tool
/// that runs the kind refuses the key, unless it is `doc` or `note`, words
/// for a person, or a table with no suggestion, which is another tool's
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused). A
/// key of a state's `params` is never one, since a template's parameters
/// are their reader's
/// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
///
/// Its [`Display`](fmt::Display) is the path of its field, as a refusal
/// names one: `kinds.bump.stages[1].polcy`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownKey {
    /// The path of the table that holds it, such as `kinds.bump.stages[0]`.
    pub table: String,
    /// The key as the file writes it, with no quotes.
    pub key: String,
    /// Whether its value is a table. An array of tables is none.
    pub is_table: bool,
    /// The key to write in its place: the new name of a renamed key, or the
    /// closest name that the format has for its table; `None` where none is
    /// close, and for `doc` and `note`
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub suggestion: Option<&'static str>,
}

impl fmt::Display for UnknownKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&field(&self.table, &self.key))
    }
}

impl Kind {
    /// Every key that the format does not name, `doc` and `note` among
    /// them: those of the kind's own table and then of each stage in the
    /// order written, the keys of one table in name order. weir refuses
    /// none of them, and the tool that runs the kind refuses each but `doc`,
    /// `note` and a table with no suggestion, which is another tool's
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub fn unknown_keys(&self) -> Vec<UnknownKey> {
        let at = field("kinds", &self.name);
        let mut found = of_a_kind(&self.sections, &at, &[&KIND_FIELDS]);
        for (n, stage) in self.stages.iter().enumerate() {
            let at = format!("{}[{n}]", field(&at, "stages"));
            found.extend(of_a_table(&stage.sections, &at, &STAGE_FIELDS));
        }
        found
    }
}

impl KindSettings {
    /// Every key of the settings' table but `agents`, in name order, each
    /// suggesting a name of a kind's own table in either format: a table
    /// with `agents` and a misspelled `stages` or `regions` reads as
    /// settings. A key inside `agents` is its reader's and is never one
    /// (a-kinds-agents-tables-are-returned-as-written). weir refuses none of
    /// them, and the tool that runs the kind refuses each but `doc`, `note`
    /// and a table with no suggestion, which is another tool's
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub fn unknown_keys(&self) -> Vec<UnknownKey> {
        of_a_kind(
            &self.sections,
            &field("kinds", &self.name),
            &[&KIND_FIELDS, STATECHART_KIND_FIELDS],
        )
    }
}

impl StatechartKind {
    /// Every key that the format does not name, `doc` and `note` among
    /// them, at any depth: those of the kind's own table, and then of its
    /// regions and their states in name order. A state gives those of its
    /// own table, its decision, its `entry`, its `exit`, its own regions
    /// and each transition before that transition's effects; the keys of
    /// one table are in name order. weir refuses none of them, and the tool
    /// that runs the kind refuses each but `doc`, `note` and a table with no
    /// suggestion, which is another tool's
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    ///
    /// A key of a state's `params`, of an effect's `args` or of an agent is
    /// never one, since each is its reader's
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole). A guard
    /// holds none, since the read refuses it
    /// (a-guard-holds-the-keys-of-its-form-alone).
    pub fn unknown_keys(&self) -> Vec<UnknownKey> {
        let at = field("kinds", self.name());
        let mut found = of_a_kind(&self.sections, &at, &[STATECHART_KIND_FIELDS]);
        of_regions(&self.statechart.regions, &at, &mut found);
        found
    }
}

impl PackageKind {
    /// Every key of the package's one kind that the format does not name,
    /// as [`Kind::unknown_keys`] or [`StatechartKind::unknown_keys`] gives
    /// them. weir refuses none of them, and the package reads; the tool that
    /// runs the kind refuses each but `doc`, `note` and a table with no
    /// suggestion, which is another tool's
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub fn unknown_keys(&self) -> Vec<UnknownKey> {
        match self {
            PackageKind::Simple(kind) => kind.unknown_keys(),
            PackageKind::Statechart(kind) => kind.unknown_keys(),
        }
    }
}

/// The unknown keys of the regions of the table at `at`, a kind's or a
/// state's, with every table within them.
fn of_regions(regions: &BTreeMap<String, Region>, at: &str, found: &mut Vec<UnknownKey>) {
    for (name, region) in regions {
        let at = field(&field(at, "regions"), name);
        found.extend(of_a_table(&region.sections, &at, &REGION_FIELDS));
        for (name, state) in &region.states {
            of_a_state(state, &field(&field(&at, "states"), name), found);
        }
    }
}

/// The unknown keys of the state at `at`, with every table within it.
fn of_a_state(state: &State, at: &str, found: &mut Vec<UnknownKey>) {
    found.extend(of_a_table(&state.sections, at, &STATE_FIELDS));
    if let Some(decision) = &state.decision {
        let at = field(at, "decision");
        found.extend(of_a_table(&decision.sections, &at, &DECISION_FIELDS));
    }
    of_effects(&state.entry, &field(at, "entry"), found);
    of_effects(&state.exit, &field(at, "exit"), found);
    of_regions(&state.regions, at, found);
    for (n, transition) in state.transitions.iter().enumerate() {
        let at = format!("{}[{n}]", field(at, "transitions"));
        found.extend(of_a_table(&transition.sections, &at, &TRANSITION_FIELDS));
        of_effects(&transition.effects, &field(&at, "effects"), found);
    }
}

/// The unknown keys of each effect of the list at `at`.
fn of_effects(effects: &[Effect], at: &str, found: &mut Vec<UnknownKey>) {
    for (n, effect) in effects.iter().enumerate() {
        found.extend(of_a_table(
            &effect.sections,
            &format!("{at}[{n}]"),
            &EFFECT_FIELDS,
        ));
    }
}

/// The unknown keys of a kind's own table at `at`, from its `sections`:
/// each suggests its new name where it was renamed, and otherwise the
/// closest of `fields`, the names of each format it may be in, and
/// `elaboration`.
fn of_a_kind(sections: &Table, at: &str, fields: &[&[&'static str]]) -> Vec<UnknownKey> {
    let mut names = fields.concat();
    names.push(ELABORATION);
    let mut found = of_a_table(sections, at, &names);
    for unknown in &mut found {
        if let Some((_, new)) = RENAMED.iter().find(|(old, _)| *old == unknown.key) {
            unknown.suggestion = Some(new);
        }
    }
    found
}

/// The unknown keys of the table at `at`, from its `sections`, in name
/// order, each suggesting the closest of `names`.
pub(crate) fn of_a_table(sections: &Table, at: &str, names: &[&'static str]) -> Vec<UnknownKey> {
    in_name_order(sections)
        .into_iter()
        .map(|(key, value)| UnknownKey {
            table: at.to_owned(),
            key: key.clone(),
            is_table: matches!(value, Value::Table(_)),
            suggestion: suggestion(key, names),
        })
        .collect()
}

/// The one of `names` to write in the place of `key`: the closest, and none
/// for a key that is one of them or holds words for a person.
fn suggestion(key: &str, names: &[&'static str]) -> Option<&'static str> {
    if names.contains(&key) || FOR_A_PERSON.contains(&key) {
        return None;
    }
    closest(key, names.iter().copied())
}
