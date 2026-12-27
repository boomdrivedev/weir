//! An inbox's gates, read and checked whole: which news passes by itself,
//! and which waits for a yes
//! (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
//! a-member-accepts-changes-or-declines-curations-batch-on-the-rail).
//!
//! The gates are the settings document's `[[gates]]`, in order. A gate out
//! of its form refuses them all, naming the field by its path counting from
//! 0, as `gates[1].policy`.

use std::fmt;

use jiff::Timestamp;
use toml::Table;

use crate::fact::{Facts, Value};
use crate::people::{document, path, required_text, tables, text, unnamed, People, SettingsError};
use crate::policy::{is_rule_name, refuse_when, required_match, Holds, Match, Reads, Test};
use crate::reading::Stated;
use crate::soak::Soaks;

/// An inbox's gates, in order. [`Gates::read`] alone makes gates from
/// settings, so each `auto` gate of them names its sources.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gates {
    gates: Vec<Gate>,
}

/// One gate of an inbox: the news it is for, and whether that news passes
/// by itself.
///
/// | key | value | default |
/// |---|---|---|
/// | `name` | lowercase letters, digits and `-`, no other gate's name | none: a gate has a name |
/// | `match` | a condition over a signal's facts, in the form of a rule's `match`, with no `older` and no `soak_time` | none: a gate has a condition |
/// | `policy` | `auto`, which lets the news pass with no question, or `manual`, where it waits for a yes | none: a gate says which |
///
/// - The first gate whose `match` holds counts, and no gate after it is
///   read.
/// - News that no gate fits waits for a yes, as under `manual`.
/// - An `auto` gate names each source that it lets through, as
///   `source = "meeting"` or a list of sources, in `match` itself or as one
///   part of its `all`. One that does not is refused.
///
/// Example: a stand-up's news passes with no question.
///
/// ```toml
/// [[gates]]
/// name   = "stand-ups"
/// match  = { source = "meeting", title = { contains = "stand-up" } }
/// policy = "auto"
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    /// Its name, no other gate's.
    pub name: String,
    /// Its condition, the gate's `match`, which reads facts alone.
    pub condition: Match,
    /// Whether the news it is for passes by itself.
    pub policy: PromotionPolicy,
}

/// Whether news passes by itself or waits for a yes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromotionPolicy {
    /// `auto`: it passes with no question.
    Auto,
    /// `manual`: it waits for a yes.
    Manual,
}

impl PromotionPolicy {
    /// The policy's word.
    pub fn as_str(self) -> &'static str {
        match self {
            PromotionPolicy::Auto => "auto",
            PromotionPolicy::Manual => "manual",
        }
    }
}

impl fmt::Display for PromotionPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What an inbox's gates answer for one signal: the first gate that fits
/// it, or none, and whether it passes by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gated<'a> {
    gate: Option<&'a Gate>,
}

impl<'a> Gated<'a> {
    /// The gate, none where no gate's condition holds.
    pub fn gate(&self) -> Option<&'a Gate> {
        self.gate
    }

    /// The gate's policy, and `manual` where there is no gate, so news that
    /// no gate names waits for a yes.
    pub fn policy(&self) -> PromotionPolicy {
        self.gate
            .map_or(PromotionPolicy::Manual, |gate| gate.policy)
    }
}

impl Gates {
    /// Reads the gates of a settings document: its `[[gates]]`, in order,
    /// each checked whole; no `gates` is none. The document's other tables
    /// are not read.
    pub fn read(settings: &str) -> Result<Gates, SettingsError> {
        let document = document(settings)?;
        let mut gates: Vec<Gate> = Vec::new();
        for (at, table) in tables(&document, "gates")? {
            let gate = read_gate(table, &at)?;
            if let Some(n) = gates.iter().position(|held| held.name == gate.name) {
                return Err(SettingsError::new(
                    path(&at, "name"),
                    format!("is `{}`, which `gates[{n}]` is named too", gate.name),
                ));
            }
            gates.push(gate);
        }
        Ok(Gates { gates })
    }

    /// The gates, in the settings' order.
    pub fn gates(&self) -> &[Gate] {
        &self.gates
    }

    /// The first gate, in the settings' order, whose condition holds over a
    /// signal's stated, joined and read facts, or none, with its policy.
    /// The same gates, people list and facts give the same answer, at any
    /// time.
    pub fn for_signal(&self, capture: &Stated, read: &Facts, people: &People) -> Gated<'_> {
        let facts = capture.with_read(read, people);
        // A gate's condition reads facts alone, so it holds now or never,
        // whatever soaks and time it is given.
        let (soaks, now) = (Soaks::new(), Timestamp::UNIX_EPOCH);
        Gated {
            gate: self
                .gates
                .iter()
                .find(|gate| gate.condition.holds(&facts, &soaks, now) == Holds::Now),
        }
    }
}

/// Every key a gate may hold.
const GATE_FIELDS: [&str; 3] = ["name", "match", "policy"];

/// The condition that a refusal of a gate gives as an example.
const GATE_EXAMPLE: &str = "match = { source = \"meeting\" }";

/// One gate, its keys checked in the order name, match and policy, after a
/// `when` and any key that no gate has, and an `auto` gate's sources last.
fn read_gate(table: &Table, at: &str) -> Result<Gate, SettingsError> {
    refuse_when(table, at, "gate", GATE_EXAMPLE)?;
    unnamed(table, &GATE_FIELDS, at)?;
    let name = required_text(table, "name", at)?;
    if !is_rule_name(&name) {
        return Err(SettingsError::new(
            path(at, "name"),
            format!("is `{name}`, not lowercase letters, digits and `-`"),
        ));
    }
    let condition = required_match(table, at, "gate", GATE_EXAMPLE, Reads::Facts)?;
    let policy = match text(table, "policy", at)?.as_deref() {
        Some("auto") => PromotionPolicy::Auto,
        Some("manual") => PromotionPolicy::Manual,
        Some(word) => {
            return Err(SettingsError::new(
                path(at, "policy"),
                format!("is `{word}`, not `auto` or `manual`"),
            ));
        }
        None => {
            return Err(SettingsError::new(
                path(at, "policy"),
                "is missing: write `auto` or `manual`",
            ));
        }
    };
    if policy == PromotionPolicy::Auto && !names_its_sources(&condition) {
        return Err(SettingsError::new(
            path(at, "match"),
            "does not name its sources, and an `auto` gate lets news pass with no question: \
             write each source in `match` itself, such as `source = \"meeting\"` or \
             `source = [\"meeting\", \"release\"]`, or write `policy = \"manual\"`",
        ));
    }
    Ok(Gate {
        name,
        condition,
        policy,
    })
}

/// Whether `condition` names each source that it can hold for: as the whole
/// of it, or as one part of its top `all`, which a table of several keys is
/// too (a-member-accepts-changes-or-declines-curations-batch-on-the-rail).
/// A source deeper in it is not looked for, so a person finds each `auto`
/// gate's sources in one place.
fn names_its_sources(condition: &Match) -> bool {
    match condition {
        Match::All(parts) => parts.iter().any(is_sources),
        one => is_sources(one),
    }
}

/// Whether `condition` is the fact `source` held to one source or to a list
/// of them, none of them empty and the list neither.
fn is_sources(condition: &Match) -> bool {
    let is_named = |value: &Value| matches!(value, Value::Text(source) if !source.is_empty());
    match condition {
        Match::Fact { name, test } if name == "source" => match test {
            Test::Is(value) => is_named(value),
            Test::In(values) => !values.is_empty() && values.iter().all(is_named),
            Test::Exists(_) | Test::Contains(_) => false,
        },
        _ => false,
    }
}
