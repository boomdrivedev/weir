//! Who ends a stage: its `policy`, the keys that said it before, and why a
//! policy cannot stand beside the rest of a stage. A simple kind's stage and
//! a statechart state's `params` read all of it here, so both formats refuse
//! the same things in the same words
//! (a-stages-end-takes-the-policy-auto-or-manual).

use std::fmt;

use toml::{Table, Value};

use crate::fields::field;
use crate::refusal::Problems;

/// Who ends a stage (a-stages-end-takes-the-policy-auto-or-manual). Its
/// [`Display`](fmt::Display) is its spelling, and its default is what a
/// stage that leaves `policy` out reads as. How a reader ends a stage is its
/// own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Policy {
    /// The stage ends once its deliverable exists, spelled `auto`.
    #[default]
    Auto,
    /// The stage also waits for a person's word, spelled `manual`.
    Manual,
}

impl Policy {
    /// The policy a spelling names, if it names one.
    fn from_spelling(spelling: &str) -> Option<Self> {
        match spelling {
            "auto" => Some(Self::Auto),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}

impl fmt::Display for Policy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        })
    }
}

/// The `policy` of the table at `at`: `auto` when left out, and `None` with
/// the field refused when it is neither
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn read_policy(table: &Table, at: &str, problems: &mut Problems) -> Option<Policy> {
    let reason = match table.get("policy") {
        None => return Some(Policy::default()),
        Some(Value::String(spelling)) => match Policy::from_spelling(spelling) {
            Some(policy) => return Some(policy),
            None => format!("`{spelling}` is not one of auto and manual"),
        },
        Some(_) => "must be auto or manual, written as a string".to_owned(),
    };
    problems.refuse(&field(at, "policy"), reason);
    None
}

/// Why an `auto` stage with no deliverable is refused at its `deliverables`
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) const AUTO_WITH_NO_DELIVERABLE: &str = "names none, and nothing would end an auto stage with no deliverable; a stage that a person ends gives `policy = \"manual\"`";

/// Why an `auto` stage that delivers claims is refused at its `policy`
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) const AUTO_WITH_CLAIMS: &str = "is auto, as it is when left out, on a stage that delivers claims, and a person answers claims; such a stage gives `policy = \"manual\"`";

/// Why a `manual` stage that repeats is refused at its `repeat`
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) const MANUAL_REPEATS: &str =
    "is on a manual stage, and a manual stage does not repeat, since one word ends it";

/// Why a `manual` stage that lists `count` agents is refused at its `agents`
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn manual_with_agents(count: usize) -> String {
    format!("lists {count} agents on a manual stage, and a manual stage has one agent")
}

/// Why a `manual` stage whose agents a rule gives is refused at its `agents`
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) const MANUAL_WITH_AGENTS_RULE: &str =
    "is a rule, which may give several agents, on a manual stage, and a manual stage has one agent";

/// The keys that said who ends a stage before `policy` did, each with why it
/// is refused, in the order they are named
/// (a-stages-end-takes-the-policy-auto-or-manual).
const RETIRED: [(&str, &str); 4] = [
    (
        "conversation",
        "is no longer a key of a stage; a stage that a person ends gives `policy = \"manual\"`",
    ),
    (
        "proposes",
        "is no longer a key of a stage; a stage that proposes claims gives `deliverables = [\"claims\"]` with `policy = \"manual\"`, and its prompt says which kinds",
    ),
    (
        "wait",
        "is no longer a key of a stage; to wait for a person's word before this stage, the stage before it gives `policy = \"manual\"`",
    ),
    ENDING,
];

/// The one retired key that an elaboration section held too, with the one
/// reason that both have for it.
const ENDING: (&str, &str) = (
    "ending",
    "is no longer a key of the format, since a stage's `policy` says who ends it; a stage that a person ends gives `policy = \"manual\"`",
);

/// Refuses each retired key the table at `at` holds, whatever its value, and
/// says whether it held any: the stage's end is then judged no further
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn refuse_retired(table: &Table, at: &str, problems: &mut Problems) -> bool {
    refuse_held(table, &RETIRED, at, problems)
}

/// Refuses the `ending` of the elaboration section at `at`, whatever its
/// value (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn refuse_ending(section: &Table, at: &str, problems: &mut Problems) {
    refuse_held(section, &[ENDING], at, problems);
}

/// Refuses each of `keys` that the table at `at` holds, with its reason, and
/// says whether it held any.
fn refuse_held(table: &Table, keys: &[(&str, &str)], at: &str, problems: &mut Problems) -> bool {
    let before = problems.len();
    for (name, reason) in keys {
        if table.contains_key(*name) {
            problems.refuse(&field(at, name), *reason);
        }
    }
    problems.len() > before
}
