//! The reading of an ordered list of gates for a signal: the first whose
//! condition fits it, with its policy.
//!
//! No settings hold such a list, so a caller makes one in code.

use std::fmt;

use jiff::Timestamp;

use crate::fact::Facts;
use crate::people::People;
use crate::policy::{Holds, Match};
use crate::reading::Stated;
use crate::soak::Soaks;

/// Gates, in order. The first whose condition holds counts, and no gate
/// after it is read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gates {
    /// The gates, in order.
    pub gates: Vec<Gate>,
}

/// One gate: the news it is for, and whether that news passes by itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    /// Its name.
    pub name: String,
    /// Its condition, which reads facts alone.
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

/// What gates answer for one signal: the first gate that fits it, or none,
/// and whether it passes by itself.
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
    /// The first gate, in order, whose condition holds over a signal's stated,
    /// joined and read facts, or none, with its policy. The same gates,
    /// people list and facts give the same answer, at any time.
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
