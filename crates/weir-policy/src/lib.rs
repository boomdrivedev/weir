//! The facts a signal carries, the people list they are joined from, the
//! keeper's policy, and an inbox's gates, which say what passes by itself
//! and what waits for a yes, read once for every host
//! (weir-policy-alone-reads-the-facts-the-people-list-and-the-policy).
//!
//! The crate holds a fact's names, values and sorts, in flight as JSON and
//! at rest as `fact` fields
//! (a-fact-is-a-name-with-values-of-one-of-three-sorts); the people list,
//! read from a host's settings, and the join of attendees and speakers
//! from it (weir-policy-alone-reads-the-facts-the-people-list-and-the-policy);
//! a capture's soaks, in flight as JSON and at rest as `soak` fields
//! (a-soak-names-an-installation-and-a-duration-in-timber-and-weir); a
//! policy, read and checked whole
//! (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome);
//! where a rule's launch runs for a capture's stated facts, in the
//! repository the rule names or, for a release, in each repository the
//! release is offered to
//! (a-releases-work-runs-in-each-repository-that-takes-it); a rule's
//! match over facts, a capture's age and its soaks, which answers
//! when it holds; the policy read for a signal and for a capture as it
//! lands, as a rule that moves or waits, and for a capture that answers a
//! wait, by its waiting rule alone
//! (take-reads-the-policy-in-the-captures-write); a rule's item's name; and
//! an inbox's gates, read and checked whole, with the first that fits a
//! signal, `auto` or `manual`
//! (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
//!
//! Every function answers from its arguments alone: the time and the time
//! zone are its caller's, so the crate reads no clock and keeps no state,
//! and reading a policy changes nothing
//! (no-crate-keeps-state-or-outlives-its-call,
//! a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome).
#![deny(missing_docs)]

mod fact;
mod gates;
mod people;
mod policy;
mod reading;
mod soak;

pub use fact::{sort, FactError, Facts, Sort, Value};
pub use gates::{Gate, Gated, Gates, PromotionPolicy};
pub use people::{closest, About, Org, People, Person, SettingsError};
pub use policy::{is_rule_name, Holds, Match, Outcome, Policy, Priority, Reads, Rule, Test};
pub use reading::{Answer, Stated};
pub use soak::{instant, SoakError, Soaks};

#[cfg(test)]
mod tests;
