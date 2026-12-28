//! A policy read for a signal and for a capture as it lands
//! (take-reads-the-policy-in-the-captures-write).
//!
//! A rule reads a capture's stated facts, with its `source`, `title` and
//! `event_at` as facts its source stated under their own names
//! (a-fact-is-a-name-with-values-of-one-of-three-sorts), the read facts a reader
//! gave where there are some, and the facts joined from them both by the
//! people list as it stands; the capture's age, from its `event_at`; and
//! the capture's soaks, which are no facts
//! (a-soak-names-an-installation-and-a-duration-in-timber-and-weir). A
//! reading answers a rule that moves now or waits until a later instant,
//! and a capture that answers a wait is read by its waiting rule alone. No
//! reading reads a clock or changes anything: the time is its caller's
//! (no-crate-keeps-state-or-outlives-its-call,
//! a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome).

use jiff::Timestamp;

use crate::fact::{sort, Facts, Sort, Value};
use crate::people::People;
use crate::policy::{Holds, Match, Policy, Rule};
use crate::soak::Soaks;

/// A capture's stated facts, with the offer's own fields a rule reads as
/// stated facts (a-fact-is-a-name-with-values-of-one-of-three-sorts).
#[derive(Clone, Copy, Debug)]
pub struct Stated<'a> {
    /// The facts its offer stated.
    pub facts: &'a Facts,
    /// Its source.
    pub source: &'a str,
    /// Its title, where the offer gave one.
    pub title: Option<&'a str>,
    /// Its event time, in RFC 3339 with its offset, as offered.
    pub event_at: &'a str,
    /// The soaks its offer stated
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    pub soaks: &'a Soaks,
}

impl Stated<'_> {
    /// The stated facts with `source`, `title` and `event_at` added as
    /// texts (a-fact-is-a-name-with-values-of-one-of-three-sorts).
    fn with_own_fields(&self) -> Facts {
        let mut facts = self.facts.clone();
        facts.push("source", Value::Text(self.source.to_string()));
        if let Some(title) = self.title {
            facts.push("title", Value::Text(title.to_string()));
        }
        facts.push("event_at", Value::Text(self.event_at.to_string()));
        facts
    }

    /// Every fact of a signal of the capture: the stated ones with the
    /// offer's own fields, those `read` for the signal, and those joined
    /// from both by `people`. A rule and a gate read the same facts of a
    /// signal, since both take them from here.
    pub(crate) fn with_read(&self, read: &Facts, people: &People) -> Facts {
        let mut facts = self.with_own_fields();
        facts.extend(read);
        facts.extend(&people.join(self.facts, read));
        facts
    }
}

/// What a reading of a policy gives: the first rule, in the policy's
/// order, whose match holds now, which moves the signal, or whose match
/// holds at a later instant, which waits until then
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir). A
/// rule that waits stops the reading, so no rule after it reads the
/// capture while it waits. weir answers the instant the rule holds at and
/// reads no clock after the take: the capture's host keeps the wait, and
/// offers the capture again once it is due, naming the rule, which alone
/// reads it then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer<'a> {
    /// The rule's match holds now: its move is formed.
    Moves(&'a Rule),
    /// The rule's match holds at `until`, later than the time given: its
    /// host keeps the wait and offers the capture again then.
    Waits {
        /// The rule.
        rule: &'a Rule,
        /// The instant its match holds at.
        until: Timestamp,
    },
}

impl<'a> Answer<'a> {
    /// The rule that moves or waits.
    pub fn rule(&self) -> &'a Rule {
        match self {
            Answer::Moves(rule) | Answer::Waits { rule, .. } => rule,
        }
    }
}

/// The first of `rules` whose match holds over `facts` and `soaks` at
/// `now` or later, as an answer; no rule after it is read.
fn first<'a>(
    rules: impl Iterator<Item = &'a Rule>,
    facts: &Facts,
    soaks: &Soaks,
    now: Timestamp,
) -> Option<Answer<'a>> {
    for rule in rules {
        match rule.condition.holds(facts, soaks, now) {
            Holds::Now => return Some(Answer::Moves(rule)),
            Holds::At(until) => return Some(Answer::Waits { rule, until }),
            Holds::Never => {}
        }
    }
    None
}

impl Policy {
    /// The first rule, in the policy's order, whose match holds over a
    /// signal's stated, joined and read facts and its soaks at `now`, as a
    /// rule that moves, or at a later instant, as a rule that waits until
    /// then, or none
    /// (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome).
    pub fn for_signal(
        &self,
        capture: &Stated,
        read: &Facts,
        people: &People,
        now: Timestamp,
    ) -> Option<Answer<'_>> {
        let facts = capture.with_read(read, people);
        first(self.rules().iter(), &facts, capture.soaks, now)
    }

    /// The first rule, in the policy's order, that names no read fact nor
    /// one joined from one and whose match holds over a capture's stated
    /// facts, those joined from them and its soaks at `now`, as a rule that
    /// moves, or at a later instant, as a rule that waits until then, as
    /// the capture lands, or none (take-reads-the-policy-in-the-captures-write).
    pub fn for_capture(
        &self,
        capture: &Stated,
        people: &People,
        now: Timestamp,
    ) -> Option<Answer<'_>> {
        let mut facts = capture.with_own_fields();
        facts.extend(&people.join(capture.facts, &Facts::new()));
        first(
            self.rules().iter().filter(|rule| !rule.names_a_read_fact()),
            &facts,
            capture.soaks,
            now,
        )
    }

    /// The rule named `rule`, read alone over a capture that answers its
    /// wait: over its stated facts, those joined from them and its soaks,
    /// with no read fact, at `now`, with when its match holds; or none
    /// where the policy holds no rule of that name
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    /// weir answered the instant the rule held at as the capture was taken,
    /// and read no clock after: the capture's host kept the wait, and
    /// offers the capture again once it is due, naming the rule. That rule
    /// alone reads it, and no other rule of the policy, so it moves, waits
    /// again or ends.
    pub fn for_wait(
        &self,
        rule: &str,
        capture: &Stated,
        people: &People,
        now: Timestamp,
    ) -> Option<(&Rule, Holds)> {
        let rule = self.rules().iter().find(|held| held.name == rule)?;
        let mut facts = capture.with_own_fields();
        facts.extend(&people.join(capture.facts, &Facts::new()));
        Some((rule, rule.condition.holds(&facts, capture.soaks, now)))
    }
}

impl Rule {
    /// Whether the rule's match, at any depth, names a read fact or a fact
    /// joined from one, `speaker.*`
    /// (take-reads-the-policy-in-the-captures-write).
    pub fn names_a_read_fact(&self) -> bool {
        names_a_read_fact(&self.condition)
    }
}

fn names_a_read_fact(condition: &Match) -> bool {
    match condition {
        Match::All(matches) | Match::Any(matches) => matches.iter().any(names_a_read_fact),
        Match::Not(one) => names_a_read_fact(one),
        Match::Fact { name, .. } => sort(name) == Some(Sort::Read) || name.starts_with("speaker."),
        Match::Older(_) | Match::Soak { .. } => false,
    }
}
