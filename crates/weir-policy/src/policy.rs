//! A policy, its rules and their matches, read and checked whole
//! (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome).
//!
//! A policy is its settings document's `[[rules]]`, in order. A rule whose
//! fields or match are out of their shape, a rule named twice, or a field
//! the profile does not name refuses the whole policy, naming the field by
//! its path counting from 0, as `rules[1].match.all[0].level`
//! (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
//!
//! A rule's condition stands under `match`, and [`Match::read`] is the one
//! reader of a condition, wherever one stands
//! (every-condition-is-a-match-in-one-form).

use std::fmt;
use std::time::Duration;

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde_json::Number;
use toml::{Table, Value as Toml};
use weir_cadence::Schedule;
use weir_duration::{parse_duration, DurationOptions};

use crate::fact::{fixed_names, is_text, is_word, sort, Facts, Sort, Value};
use crate::people::{
    closest, document, key, path, quoted, required_text, tables, text, unnamed, SettingsError,
};
use crate::soak::{instant, Soaks};

/// A keeper's rules for one inbox, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    rules: Vec<Rule>,
}

/// One rule of a policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// Its name: lowercase letters, digits and `-`, no other rule's.
    pub name: String,
    /// Its condition, the rule's `match`.
    pub condition: Match,
    /// Its outcome, one of three.
    pub outcome: Outcome,
    /// Its priority, for a launch or a person's turn, and none for a drop.
    pub priority: Option<Priority>,
    /// Its window, none where it has none, and always none for a
    /// drop.
    pub window: Option<Schedule>,
}

/// A rule's outcome, one of three, each text never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A kind to launch, named as a launch names it, in the repository its
    /// rule names, or, for a release, in each repository the release is
    /// offered to (a-releases-work-runs-in-each-repository-that-takes-it).
    ///
    /// `repository` names the repository where a rule's kind launches. A
    /// rule with `kind` and no `repository` launches, for a release, in each
    /// repository that the release is offered to.
    ///
    /// | key | value | default |
    /// |---|---|---|
    /// | `repository` | the repository the kind launches in, as a launch names it | none: for a release, the kind launches in each repository the release is offered to |
    ///
    /// - A release's capture states `offered_to`: each repository of the
    ///   drive whose own settings take the release and that uses an older
    ///   version of it. A rule with no `repository` launches its kind in
    ///   each of them, once each, in the order the capture states them.
    /// - A rule with a `repository` launches there alone, whatever the
    ///   capture states.
    /// - A capture that states no `offered_to`, such as a release that no
    ///   repository takes, or a capture that is no release, is matched as
    ///   usual, and the rule makes no move of it: it stands in the Inbox
    ///   with no move. A rule that waits for a soak still waits; when it
    ///   holds, it reads `offered_to` again.
    /// - A rule names no person. The teams that read of the drive's work
    ///   are named by the drive's reports. A rule holds no `to` and no
    ///   `repositories`, and a policy that holds one is refused, naming it.
    ///
    /// Example: a release with an advisory updates each repository that
    /// takes it at once, and patches and minors gather each Monday morning.
    ///
    /// ```toml
    /// [[rules]]
    /// name     = "security-updates"
    /// match    = { advisories = { exists = true } }
    /// kind     = "update"
    /// priority = "high"
    ///
    /// [[rules]]
    /// name     = "routine-updates"
    /// match    = { level = ["patch", "minor"] }
    /// kind     = "update"
    /// priority = "low"
    /// window   = "0 9 * * 1"
    /// ```
    Launch {
        /// The kind.
        kind: String,
        /// The repository the kind launches in, or none for a rule that
        /// launches, for a release, in each repository the release is
        /// offered to.
        repository: Option<String>,
    },
    /// A person's turn, and what it waits on them for.
    Person(String),
    /// A drop, with its reason.
    Drop(String),
}

impl Outcome {
    /// The repositories where the outcome runs for a capture's stated
    /// facts (a-releases-work-runs-in-each-repository-that-takes-it): a
    /// launch whose rule names a repository runs there alone, whatever the
    /// facts state; one whose rule names none runs in each text of the
    /// stated fact `offered_to` that is not empty, once each, in the order
    /// stated, a value that is no text naming none; a person's turn and a
    /// drop run in none. The take and each host that sends a rule's item
    /// read a launch's repositories here, so no host reads `offered_to`
    /// itself (weir-policy-alone-reads-the-facts-the-people-list-and-the-policy).
    pub fn repositories(&self, stated: &Facts) -> Vec<String> {
        match self {
            Outcome::Launch {
                repository: Some(repository),
                ..
            } => vec![repository.clone()],
            Outcome::Launch {
                repository: None, ..
            } => {
                let mut repositories: Vec<String> = Vec::new();
                for value in stated.get(OFFERED_TO).unwrap_or_default() {
                    if let Value::Text(repository) = value {
                        if !repository.is_empty() && !repositories.contains(repository) {
                            repositories.push(repository.clone());
                        }
                    }
                }
                repositories
            }
            Outcome::Person(_) | Outcome::Drop(_) => Vec::new(),
        }
    }
}

/// The stated fact that names each repository a release is offered to.
const OFFERED_TO: &str = "offered_to";

/// A rule's priority, one of the five levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    /// `low`.
    Low,
    /// `normal`.
    Normal,
    /// `elevated`.
    Elevated,
    /// `high`.
    High,
    /// `urgent`.
    Urgent,
}

impl Priority {
    /// The five, lowest first.
    pub const ALL: [Priority; 5] = [
        Priority::Low,
        Priority::Normal,
        Priority::Elevated,
        Priority::High,
        Priority::Urgent,
    ];

    /// The level's word.
    pub fn as_str(self) -> &'static str {
        match self {
            Priority::Low => "low",
            Priority::Normal => "normal",
            Priority::Elevated => "elevated",
            Priority::High => "high",
            Priority::Urgent => "urgent",
        }
    }

    /// The level `text` spells, or none.
    pub fn parse(text: &str) -> Option<Priority> {
        Priority::ALL
            .into_iter()
            .find(|priority| priority.as_str() == text)
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What a condition may read besides facts, as the caller of
/// [`Match::read`] says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reads {
    /// Facts alone: `older` and `soak_time` are refused, and `installation`
    /// is a fact.
    Facts,
    /// Facts, a capture's age and its soaks, as an inbox's rule reads them
    /// (a-rule-reads-facts-and-age-alone-and-its-drive-owners-set-its-outcome).
    FactsAgeAndSoaks,
}

/// A condition, as a table under `match` writes it
/// (every-condition-is-a-match-in-one-form). [`Match::read`] reads one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Match {
    /// `{ all = [...] }`: every match of the list holds. A table of several
    /// keys, as `{ source = "meeting", level = "patch" }`, is the same of
    /// each key alone, in the order of the keys' names.
    All(Vec<Match>),
    /// `{ any = [...] }`: some match of the list holds.
    Any(Vec<Match>),
    /// `{ not = ... }`: the match does not hold.
    Not(Box<Match>),
    /// `{ <name> = <test> }`: a fact compared. A name that holds a dot is
    /// quoted, as `{ "speaker.role" = "executive" }`.
    Fact {
        /// The fact's name, one of a known sort.
        name: String,
        /// The comparison.
        test: Test,
    },
    /// `{ older = "<time>" }`: the capture's age past a length of time, a
    /// whole number and one unit, `s`, `m`, `h`, `d` or `w`
    /// (a-length-of-time-is-a-whole-number-and-one-unit).
    Older(Duration),
    /// `{ installation = "<name>", soak_time = "<time>" }` holds once the
    /// installation has run the version, or a later one, for that time, with
    /// no failed apply and no move back
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    ///
    /// | key | value | default |
    /// |---|---|---|
    /// | `installation` | the name of one installation of the publisher, as the publisher names it | none: a soak names one |
    /// | `soak_time` | a length of time: a whole number and one unit, `s`, `m`, `h`, `d` or `w`, as `"30m"`, `"48h"` or `"2d"`; a day is twenty-four hours, and a week seven days | none: a soak gives one |
    ///
    /// - The publisher's follow states when each soak started, for each
    ///   installation that it shows its followers. A soak holds at that
    ///   start plus its `soak_time`, and from then on.
    /// - A rule is read when its capture is taken. Where the soak has not
    ///   passed then, the rule makes no move yet: it waits until the time it
    ///   holds at, and the version is read again then. The rule alone reads
    ///   it again. Where the soak holds then, the rule moves the signal.
    ///   Where the soak ended, by a failed apply or a move back, the rule
    ///   drops the signal and says so. Where a new soak started, the rule
    ///   waits again.
    /// - A rule that waits stops the reading: no rule after it reads the
    ///   capture.
    /// - An installation that runs no version at or after this one when the
    ///   capture is taken has no soak, and the rule does not hold.
    /// - Other facts may stand in the same table, and hold together with the
    ///   soak. An `installation` with no `soak_time` beside it is a fact.
    /// - Several installations are several soaks under `all`, and the rule
    ///   waits for the last of them. Under `any`, it waits for the first.
    /// - Under `not`, a soak is read when the capture is taken, and never
    ///   waits.
    ///
    /// Example: update patches and minors a day after production runs them,
    /// and majors a week after both production installations run them.
    ///
    /// ```toml
    /// [[rules]]
    /// name = "patches-after-production"
    /// match = { level = ["patch", "minor"], installation = "production", soak_time = "1d" }
    /// kind = "update"
    /// repository = "acme/web"
    /// priority = "low"
    ///
    /// [[rules]]
    /// name = "majors-after-production"
    /// match = { level = "major", all = [
    ///   { installation = "production-us", soak_time = "7d" },
    ///   { installation = "production-eu", soak_time = "7d" },
    /// ] }
    /// kind = "update"
    /// repository = "acme/web"
    /// priority = "normal"
    /// ```
    Soak {
        /// The installation, as its publisher names it.
        installation: String,
        /// How long its soak lasts.
        soak_time: Duration,
    },
}

/// When a match holds: now, at a later instant, or at no time
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir). A
/// match is read once, as its capture is taken, and weir answers the
/// instant it holds at and reads no clock after the take. One that holds
/// at a later instant is a rule's wait: the capture's host keeps it, and
/// offers the capture again once it is due, naming the rule, which alone
/// reads it then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// At the time given, or before it.
    Now,
    /// At this instant, later than the time given, and from then on.
    At(Timestamp),
    /// At no time.
    Never,
}

impl Holds {
    /// Now where `holds`, and at no time otherwise.
    fn now_if(holds: bool) -> Holds {
        if holds {
            Holds::Now
        } else {
            Holds::Never
        }
    }
}

/// How a fact is compared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Test {
    /// `level = "patch"`: a value of the fact is this one.
    Is(Value),
    /// `level = ["patch", "minor"]`: a value of the fact is one of the
    /// list's.
    In(Vec<Value>),
    /// `level = { exists = true }`: the fact has a value, or, of `false`,
    /// has none.
    Exists(bool),
    /// `title = { contains = "stand-up" }`: a text value of the fact holds
    /// this text, its case evened.
    Contains(String),
}

impl Match {
    /// When the match holds over `facts` and `soaks` at `now`: now, at a
    /// later instant, or at no time. A fact's test and the capture's
    /// `older` hold now or at no time. A fact of several values holds a
    /// comparison when any value does, and a fact absent holds no value, no
    /// list and no `contains`; `contains` evens the case of both texts
    /// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
    /// `older` reads the `event_at` fact against `now`, and holds when the
    /// age is past its time, strictly. A soak holds at its start plus its
    /// time, that instant included, and at no time where `soaks` holds no
    /// start for its installation
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    /// `all` holds at no time where a part does, and else at the latest
    /// time of its parts, so an `all` of none holds now; `any` holds now
    /// where a part does, and else at the earliest time of its parts, or at
    /// no time, so an `any` of none holds at no time; `not` holds now where
    /// its match does not hold now, and at no time otherwise. It reads
    /// nothing but its arguments: the time is its caller's, so weir answers
    /// the instant the match holds at and reads no clock after the take. A
    /// later instant it answers is a rule's wait, which the capture's host
    /// keeps, offering the capture again once it is due, naming the rule,
    /// which alone reads it then.
    pub fn holds(&self, facts: &Facts, soaks: &Soaks, now: Timestamp) -> Holds {
        match self {
            Match::All(matches) => {
                let mut holds = Holds::Now;
                for one in matches {
                    match (one.holds(facts, soaks, now), holds) {
                        (Holds::Never, _) => return Holds::Never,
                        (Holds::At(at), Holds::At(held)) if held >= at => {}
                        (Holds::At(at), _) => holds = Holds::At(at),
                        (Holds::Now, _) => {}
                    }
                }
                holds
            }
            Match::Any(matches) => {
                let mut holds = Holds::Never;
                for one in matches {
                    match (one.holds(facts, soaks, now), holds) {
                        (Holds::Now, _) => return Holds::Now,
                        (Holds::At(at), Holds::At(held)) if held <= at => {}
                        (Holds::At(at), _) => holds = Holds::At(at),
                        (Holds::Never, _) => {}
                    }
                }
                holds
            }
            Match::Not(one) => Holds::now_if(one.holds(facts, soaks, now) != Holds::Now),
            Match::Fact { name, test } => {
                let values = facts.get(name).unwrap_or_default();
                Holds::now_if(match test {
                    Test::Is(value) => values.contains(value),
                    Test::In(list) => values.iter().any(|value| list.contains(value)),
                    Test::Exists(exists) => !values.is_empty() == *exists,
                    Test::Contains(text) => {
                        let text = text.to_lowercase();
                        values.iter().any(|value| {
                            matches!(value, Value::Text(held) if held.to_lowercase().contains(&text))
                        })
                    }
                })
            }
            // An event after the time given has a negative age, which is
            // no `Duration` and past no time.
            Match::Older(time) => Holds::now_if(
                age(facts, now)
                    .and_then(|age| Duration::try_from(age).ok())
                    .is_some_and(|age| age > *time),
            ),
            Match::Soak {
                installation,
                soak_time,
            } => match soaks
                .get(installation)
                .and_then(|start| start.checked_add(*soak_time).ok())
            {
                None => Holds::Never,
                Some(at) if at <= now => Holds::Now,
                Some(at) => Holds::At(at),
            },
        }
    }
}

/// The capture's age at `now`, read from its `event_at` fact
/// (an-event-time-is-the-time-at-the-source), none where it holds none
/// that reads as a time.
fn age(facts: &Facts, now: Timestamp) -> Option<SignedDuration> {
    let event_at =
        facts
            .get("event_at")
            .unwrap_or_default()
            .iter()
            .find_map(|value| match value {
                Value::Text(text) => instant(text),
                _ => None,
            })?;
    Some(now.duration_since(event_at))
}

impl Rule {
    /// The name of an item the rule makes at `made_at`
    /// (take-reads-the-policy-in-the-captures-write): `<rule>-<time>`, the
    /// time the first its window names after `made_at`, read in `zone`, or
    /// `made_at` itself for a rule with no window or a window that names no
    /// later time, written in UTC as `YYYYMMDDTHHMMSSZ`
    /// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
    pub fn item_name(&self, made_at: Timestamp, zone: &TimeZone) -> String {
        let close = self
            .window
            .as_ref()
            .and_then(|window| window.first_after(made_at, zone))
            .map_or(made_at, |close| close.timestamp());
        format!("{}-{}", self.name, close.strftime("%Y%m%dT%H%M%SZ"))
    }
}

/// Every field a rule may hold.
const RULE_FIELDS: [&str; 8] = [
    "name",
    "match",
    "kind",
    "repository",
    "person",
    "drop",
    "priority",
    "window",
];

impl Policy {
    /// Reads the policy of a settings document
    /// (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome): its
    /// `[[rules]]`, in order, each checked whole; no `rules` is a policy of
    /// none. The document's other tables are not read, but for `gates`, which
    /// is refused.
    pub fn read(settings: &str) -> Result<Policy, SettingsError> {
        let document = document(settings)?;
        let mut rules: Vec<Rule> = Vec::new();
        for (at, table) in tables(&document, "rules")? {
            let rule = read_rule(table, &at)?;
            if let Some(n) = rules.iter().position(|held| held.name == rule.name) {
                return Err(SettingsError::new(
                    path(&at, "name"),
                    format!("is `{}`, which `rules[{n}]` is named too", rule.name),
                ));
            }
            rules.push(rule);
        }
        Ok(Policy { rules })
    }

    /// The rules, in the policy's order.
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }
}

/// Whether `name` is spelled as a rule's name: lowercase letters, digits
/// and `-`, and not empty. A reader of a rule's name from elsewhere, as an
/// offer's wait names it, checks it by this one spelling.
pub fn is_rule_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The condition that a refusal of a rule gives as an example.
const RULE_EXAMPLE: &str = "match = { level = \"patch\" }";

/// Refuses a condition under `when` in `table`, which is a `whose`, such as
/// a rule, with `example` as what to write
/// (every-condition-is-a-match-in-one-form).
pub(crate) fn refuse_when(
    table: &Table,
    at: &str,
    whose: &str,
    example: &str,
) -> Result<(), SettingsError> {
    if table.contains_key("when") {
        return Err(SettingsError::new(
            path(at, "when"),
            format!(
                "is not a key of a {whose}: write the condition under `match`, such as `{example}`"
            ),
        ));
    }
    Ok(())
}

/// The condition under `match` in `table`, which is a `whose`, such as a
/// rule, and may read what `reads` says. A missing one is refused, with
/// `example` as what to write.
pub(crate) fn required_match(
    table: &Table,
    at: &str,
    whose: &str,
    example: &str,
    reads: Reads,
) -> Result<Match, SettingsError> {
    let field = path(at, "match");
    match table.get("match") {
        None => Err(SettingsError::new(
            field,
            format!("is missing: write the {whose}'s condition, such as `{example}`"),
        )),
        Some(condition) => Match::read(condition, &field, reads),
    }
}

/// One rule, its fields checked in the order name, match, outcome,
/// priority and window, after any field the profile does not name
/// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
fn read_rule(table: &Table, at: &str) -> Result<Rule, SettingsError> {
    refuse_when(table, at, "rule", RULE_EXAMPLE)?;
    unnamed(table, &RULE_FIELDS, at)?;
    let name = required_text(table, "name", at)?;
    if !is_rule_name(&name) {
        return Err(SettingsError::new(
            path(at, "name"),
            format!("is `{name}`, not lowercase letters, digits and `-`"),
        ));
    }
    let condition = required_match(table, at, "rule", RULE_EXAMPLE, Reads::FactsAgeAndSoaks)?;
    let outcome = read_outcome(table, at)?;
    let is_drop = matches!(outcome, Outcome::Drop(_));
    let priority = match (text(table, "priority", at)?, is_drop) {
        (Some(_), true) => {
            return Err(SettingsError::new(
                path(at, "priority"),
                "is given with a drop, which has none (122)",
            ));
        }
        (None, true) => None,
        (None, false) => {
            return Err(SettingsError::new(
                path(at, "priority"),
                "is missing: a launch or a person's turn has one (122)",
            ));
        }
        (Some(word), false) => Some(Priority::parse(&word).ok_or_else(|| {
            SettingsError::new(
                path(at, "priority"),
                format!(
                    "is `{word}`, not one of {}",
                    Priority::ALL.map(Priority::as_str).join(", ")
                ),
            )
        })?),
    };
    let window = match text(table, "window", at)? {
        Some(_) if is_drop => {
            return Err(SettingsError::new(
                path(at, "window"),
                "is given with a drop, which has none (122)",
            ));
        }
        Some(window) => Some(Schedule::parse(&window).map_err(|error| {
            SettingsError::new(path(at, "window"), format!("is `{window}`: {error}"))
        })?),
        None => None,
    };
    Ok(Rule {
        name,
        condition,
        outcome,
        priority,
        window,
    })
}

/// Exactly one of `kind`, with a `repository` or none, `person` and
/// `drop`, the second of several refused; an empty `repository`, and one
/// beside `person` or `drop`, refused.
fn read_outcome(table: &Table, at: &str) -> Result<Outcome, SettingsError> {
    let mut given = Vec::new();
    for name in ["kind", "person", "drop"] {
        if let Some(value) = text(table, name, at)? {
            if value.is_empty() {
                return Err(SettingsError::new(path(at, name), "is empty"));
            }
            given.push((name, value));
        }
    }
    let repository = text(table, "repository", at)?;
    let mut given = given.into_iter();
    let (name, value) = given
        .next()
        .ok_or_else(|| SettingsError::new(at, "holds none of `kind`, `person` and `drop` (122)"))?;
    if let Some((second, _)) = given.next() {
        return Err(SettingsError::new(
            path(at, second),
            format!("is a second outcome beside `{name}`: a rule holds exactly one (122)"),
        ));
    }
    match (name, repository) {
        ("kind", Some(repository)) if repository.is_empty() => {
            Err(SettingsError::new(path(at, "repository"), "is empty"))
        }
        ("kind", repository) => Ok(Outcome::Launch {
            kind: value,
            repository,
        }),
        (_, Some(_)) => Err(SettingsError::new(
            path(at, "repository"),
            "goes with `kind` alone (122)",
        )),
        ("person", None) => Ok(Outcome::Person(value)),
        _ => Ok(Outcome::Drop(value)),
    }
}

impl Match {
    /// Reads the condition `value`, which stands at the path `at` of its
    /// file, such as `rules[0].match`
    /// (every-condition-is-a-match-in-one-form). It is the one reader of a
    /// condition, and its caller says by `reads` what the condition may
    /// read.
    ///
    /// A refusal names the path of the wrong key and says what to write in
    /// its place, and it is the same each time: a table's `fact` is refused
    /// first, and then the first wrong key in the order of the keys' names.
    pub fn read(value: &Toml, at: &str, reads: Reads) -> Result<Match, SettingsError> {
        let Toml::Table(table) = value else {
            return Err(SettingsError::new(
                at,
                "is not a condition: write a table, such as `{ level = \"patch\" }`",
            ));
        };
        if table.is_empty() {
            return Err(SettingsError::new(
                at,
                "is empty: name a fact, or write `{ all = [] }` to match everything",
            ));
        }
        if let Some(named) = table.get("fact") {
            return Err(named_by_fact(table, named, at));
        }
        let ages = reads == Reads::FactsAgeAndSoaks;
        let mut parts = Vec::new();
        for name in sorted(table) {
            let (value, field) = (&table[name], path(at, name));
            parts.push(match name {
                "all" => Match::All(read_list(value, name, &field, reads)?),
                "any" => Match::Any(read_list(value, name, &field, reads)?),
                "not" => Match::Not(Box::new(Match::read(value, &field, reads)?)),
                "older" if ages => Match::Older(read_duration(value, &field)?),
                "older" => {
                    return Err(SettingsError::new(
                        field,
                        "tests an age, which only an inbox's rule reads: take it out",
                    ));
                }
                "installation" if ages && table.contains_key("soak_time") => Match::Soak {
                    installation: read_installation(value, &field)?,
                    soak_time: read_duration(&table["soak_time"], &path(at, "soak_time"))?,
                },
                "soak_time" if !ages => {
                    return Err(SettingsError::new(
                        field,
                        "tests a soak, which only an inbox's rule reads: take it out",
                    ));
                }
                // Read with its installation, above.
                "soak_time" if table.contains_key("installation") => continue,
                "soak_time" => {
                    return Err(SettingsError::new(
                        field,
                        "names no installation: write `installation = \"production\"` beside it",
                    ));
                }
                "is" | "in" => {
                    let test = spelled(name, value).unwrap_or_else(|| "\"patch\"".into());
                    return Err(SettingsError::new(
                        field,
                        format!(
                            "is not a word of a condition: write the fact as the key and its \
                             value beside it, such as `level = {test}`"
                        ),
                    ));
                }
                "contains" | "exists" => {
                    let test = spelled(name, value)
                        .unwrap_or_else(|| "{ contains = \"stand-up\" }".into());
                    return Err(SettingsError::new(
                        field,
                        format!(
                            "tests a fact and names none: write it in the fact's value, such as \
                             `title = {test}`"
                        ),
                    ));
                }
                _ if sort(name).is_none() => {
                    return Err(SettingsError::new(field, not_a_name(name, ages)));
                }
                _ => Match::Fact {
                    name: name.to_string(),
                    test: read_test(name, value, &field)?,
                },
            });
        }
        Ok(match parts.len() {
            1 => parts.remove(0),
            _ => Match::All(parts),
        })
    }
}

/// The keys of `table` in the order of their names, whatever order its
/// parser keeps, so that each reading gives the same first refusal.
fn sorted(table: &Table) -> Vec<&str> {
    let mut names: Vec<&str> = table.keys().map(String::as_str).collect();
    names.sort_unstable();
    names
}

/// The list of conditions that `all` or `any`, named `name`, holds.
fn read_list(
    value: &Toml,
    name: &str,
    at: &str,
    reads: Reads,
) -> Result<Vec<Match>, SettingsError> {
    let Toml::Array(items) = value else {
        return Err(SettingsError::new(
            at,
            format!(
                "is not a list: write a list of conditions, such as \
                 `{name} = [{{ level = \"patch\" }}]`"
            ),
        ));
    };
    items
        .iter()
        .enumerate()
        .map(|(n, item)| Match::read(item, &format!("{at}[{n}]"), reads))
        .collect()
}

/// The installation that a soak names.
fn read_installation(value: &Toml, at: &str) -> Result<String, SettingsError> {
    match value {
        Toml::String(name) if !name.is_empty() => Ok(name.clone()),
        Toml::Array(_) => Err(SettingsError::new(
            at,
            "is not one installation's name: write one soak for each under `all`",
        )),
        _ => Err(SettingsError::new(
            at,
            "is not an installation's name: write one, such as `installation = \"production\"`",
        )),
    }
}

/// The test of the fact `name` that `value`, at `at`, spells.
fn read_test(name: &str, value: &Toml, at: &str) -> Result<Test, SettingsError> {
    let text = is_text(name);
    match value {
        Toml::Array(items) => items
            .iter()
            .enumerate()
            .map(|(n, item)| read_value(item, &format!("{at}[{n}]"), text))
            .collect::<Result<_, _>>()
            .map(Test::In),
        Toml::Table(table) => read_test_table(name, table, at),
        value => read_value(value, at, text).map(Test::Is),
    }
}

/// The two tests that a table spells.
const TESTS: [&str; 2] = ["contains", "exists"];

/// The test of the fact `name` that `table`, at `at`, spells.
fn read_test_table(name: &str, table: &Table, at: &str) -> Result<Test, SettingsError> {
    if let Some(test) = sorted(table).into_iter().find(|test| !TESTS.contains(test)) {
        return Err(SettingsError::new(
            path(at, test),
            not_a_test(name, test, &table[test]),
        ));
    }
    match (table.get("contains"), table.get("exists")) {
        (Some(Toml::String(text)), None) => Ok(Test::Contains(text.clone())),
        (Some(_), None) => Err(SettingsError::new(
            path(at, "contains"),
            "is not a text: write one in quotes, such as `contains = \"stand-up\"`",
        )),
        (None, Some(Toml::Boolean(exists))) => Ok(Test::Exists(*exists)),
        (None, Some(_)) => Err(SettingsError::new(
            path(at, "exists"),
            "is not true or false: write `exists = true` or `exists = false`",
        )),
        (Some(_), Some(_)) => Err(SettingsError::new(
            at,
            "holds both `contains` and `exists`: write one of them",
        )),
        (None, None) => Err(SettingsError::new(at, format!("is empty: {A_TEST}"))),
    }
}

/// What to write as a fact's value.
const A_TEST: &str =
    "write a value, a list of values, `{ contains = \"…\" }` or `{ exists = true }`";

/// Why `test`, with its `value`, is no test in the table of the fact `name`:
/// a test of the old form, the rest of a name whose dot has no quotes, a
/// test misspelled, or none of them.
fn not_a_test(name: &str, test: &str, value: &Toml) -> String {
    if matches!(test, "is" | "in") {
        let test = spelled(test, value).unwrap_or_else(|| "\"patch\"".into());
        return format!("is not a test: write `{} = {test}`", key(name));
    }
    let dotted = format!("{name}.{test}");
    if sort(&dotted) == Some(Sort::Joined) {
        let test = match value {
            Toml::Array(_) => spelled("in", value),
            Toml::Table(table) if table.len() == 1 => TESTS
                .iter()
                .find_map(|test| spelled(test, table.get(*test)?)),
            _ => spelled("is", value),
        };
        let whole = match test {
            Some(test) => format!("{} = {test}", key(&dotted)),
            None => key(&dotted),
        };
        return format!("is a fact whose name holds a dot: quote the name, as `{whole}`");
    }
    match closest(test, TESTS) {
        Some(word) => format!("is not a test: write `{word}`"),
        None => format!("is not a test: {A_TEST}"),
    }
}

/// Why `name` is no fact's name, with the name to write where one is close:
/// the same in lowercase, or else a fact whose name is fixed or a word that
/// starts a condition, `older` and `soak_time` where `ages` may be read.
fn not_a_name(name: &str, ages: bool) -> String {
    let lower = name.to_lowercase();
    let word = if sort(&lower).is_some() && !is_word(&lower) {
        Some(lower.as_str())
    } else {
        None
    };
    let fixed = fixed_names();
    let known = fixed
        .iter()
        .map(String::as_str)
        .chain(["all", "any", "not"])
        .chain(["older", "soak_time"].into_iter().filter(|_| ages));
    match word.or_else(|| closest(&lower, known)) {
        Some(word) => format!("is not a fact's name: write `{}`", key(word)),
        None => "is not a fact's name: write lowercase letters, digits, `_` and `-` alone".into(),
    }
}

/// The refusal of a table that names a fact by the key `fact`, whose value
/// is `named`: the same condition in the form of `match` where the table
/// holds a fact's name and one test in its shape, and an example of the form
/// otherwise. It is never read as a condition
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
fn named_by_fact(table: &Table, named: &Toml, at: &str) -> SettingsError {
    let mut tests = ["is", "in", "exists", "contains"]
        .into_iter()
        .filter_map(|test| Some((test, table.get(test)?)));
    let same = match (named, tests.next(), tests.next()) {
        (Toml::String(name), Some((test, value)), None)
            if sort(name).is_some() && !is_word(name) =>
        {
            spelled(test, value).map(|test| format!("{} = {test}", key(name)))
        }
        _ => None,
    };
    SettingsError::new(
        path(at, "fact"),
        format!(
            "is not a word of a condition: the fact is the key and its test is the value. Write \
             `{}`",
            same.as_deref().unwrap_or("level = \"patch\"")
        ),
    )
}

/// The value that a fact's key takes for the test `test` of `value`, as
/// `["patch", "minor"]` for `in`, or none where `value` is out of the shape
/// of that test.
fn spelled(test: &str, value: &Toml) -> Option<String> {
    let scalar = |value: &Toml| {
        read_value(value, "", false).ok().map(|_| match value {
            Toml::String(text) => quoted(text),
            other => other.to_string(),
        })
    };
    match (test, value) {
        ("is", value) => scalar(value),
        ("in", Toml::Array(items)) => {
            let items = items.iter().map(scalar).collect::<Option<Vec<_>>>()?;
            Some(format!("[{}]", items.join(", ")))
        }
        ("contains", Toml::String(text)) => Some(format!("{{ contains = {} }}", quoted(text))),
        ("exists", Toml::Boolean(exists)) => Some(format!("{{ exists = {exists} }}")),
        _ => None,
    }
}

/// The length of time `value` spells at `at`, as `older` and `soak_time`
/// give one (a-length-of-time-is-a-whole-number-and-one-unit). A bare number
/// is refused with the forms to write in quotes.
fn read_duration(value: &Toml, at: &str) -> Result<Duration, SettingsError> {
    let read = |text: &str| parse_duration(text, &DurationOptions::new());
    match value {
        Toml::String(text) => {
            read(text).map_err(|error| SettingsError::new(at, format!("is refused: {error}")))
        }
        Toml::Integer(number) => read(&number.to_string())
            .map_err(|error| SettingsError::new(at, format!("is refused: {error}, in quotes"))),
        _ => Err(SettingsError::new(
            at,
            "is not a length of time written as a string, such as \"90m\"",
        )),
    }
}

/// A value spelled as an offer spells it: a TOML date or time is refused,
/// since an offer's JSON spells none
/// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on). A string is a
/// text where `text` says the fact's every value is one, as `source` and
/// `title` are, and is read by the value rule otherwise
/// (a-policys-value-for-a-title-or-a-source-is-read-as-text).
fn read_value(value: &Toml, at: &str, text: bool) -> Result<Value, SettingsError> {
    match value {
        Toml::String(spelled) if text => Ok(Value::Text(spelled.clone())),
        Toml::String(text) => Ok(Value::from_text(text)),
        Toml::Integer(number) => Ok(Value::Number(Number::from(*number))),
        Toml::Float(number) => Number::from_f64(*number).map(Value::Number).ok_or_else(|| {
            SettingsError::new(at, "is not a number that a fact has: write a finite one")
        }),
        Toml::Boolean(flag) => Ok(Value::Bool(*flag)),
        Toml::Datetime(given) => Err(SettingsError::new(
            at,
            format!(
                "is a TOML {}: write it in quotes, `\"{given}\"`",
                if given.date.is_some() { "date" } else { "time" }
            ),
        )),
        _ => Err(SettingsError::new(
            at,
            "is not a value: write a text, a number, or true or false",
        )),
    }
}
