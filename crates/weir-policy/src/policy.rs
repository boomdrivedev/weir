//! A policy, its rules and their matches, read and checked whole
//! (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome).
//!
//! A policy is its settings document's `[[rules]]`, in order. A rule whose
//! fields or match are out of their shape, a rule named twice, or a field
//! the profile does not name refuses the whole policy, naming the field by
//! its path counting from 0, as `rules[1].when.all[0].fact`
//! (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).

use std::fmt;

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde_json::Number;
use toml::{Table, Value as Toml};
use weir_cadence::Schedule;

use crate::fact::{is_text, sort, Facts, Value};
use crate::people::{document, path, required_text, tables, text, unnamed, SettingsError};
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
    /// Its match.
    pub when: Match,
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
    /// when     = { fact = "advisories", exists = true }
    /// kind     = "update"
    /// priority = "high"
    ///
    /// [[rules]]
    /// name     = "routine-updates"
    /// when     = { fact = "level", in = ["patch", "minor"] }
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

/// A rule's match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Match {
    /// `{ all = [...] }`: every match of the list holds.
    All(Vec<Match>),
    /// `{ any = [...] }`: some match of the list holds.
    Any(Vec<Match>),
    /// `{ not = ... }`: the match does not hold.
    Not(Box<Match>),
    /// `{ fact = "<name>", ... }`: a fact compared.
    Fact {
        /// The fact's name, one of a known sort.
        name: String,
        /// The comparison.
        test: Test,
    },
    /// `{ older = "<span>" }`: the capture's age past a span.
    Older(Span),
    /// `{ installation = "<name>", soak_time = "<span>" }` holds once the
    /// installation has run the version, or a later one, for the span, with
    /// no failed apply and no move back
    /// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    ///
    /// | key | value | default |
    /// |---|---|---|
    /// | `installation` | the name of one installation of the publisher, as the publisher names it | none: a soak names one |
    /// | `soak_time` | a span: a whole number and `m`, `h` or `d`, as `"30m"`, `"48h"` or `"2d"`; a day is twenty-four hours | none: a soak gives one |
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
    /// when = { all = [
    ///   { fact = "level", in = ["patch", "minor"] },
    ///   { installation = "production", soak_time = "1d" },
    /// ] }
    /// kind = "update"
    /// repository = "acme/web"
    /// priority = "low"
    ///
    /// [[rules]]
    /// name = "majors-after-production"
    /// when = { all = [
    ///   { fact = "level", is = "major" },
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
        /// The span its soak lasts.
        soak_time: Span,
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
    /// `is`: a value of the fact is this one.
    Is(Value),
    /// `in`: a value of the fact is one of the list's.
    In(Vec<Value>),
    /// `exists`: the fact has a value, or has none.
    Exists(bool),
    /// `contains`: a text value of the fact holds this text, its case
    /// evened.
    Contains(String),
}

/// A span a capture's age is compared with: a whole number of `m`, `h` or
/// `d`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    text: String,
    duration: SignedDuration,
}

impl Span {
    /// The span `text` spells, or none.
    pub fn parse(text: &str) -> Option<Span> {
        let unit = text.chars().last()?;
        let count = &text[..text.len() - unit.len_utf8()];
        if count.is_empty() || !count.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let seconds: i64 = match unit {
            'm' => 60,
            'h' => 60 * 60,
            'd' => 24 * 60 * 60,
            _ => return None,
        };
        let duration = count.parse::<i64>().ok()?.checked_mul(seconds)?;
        Some(Span {
            text: text.to_string(),
            duration: SignedDuration::from_secs(duration),
        })
    }

    /// The span as a duration, a day being twenty-four hours.
    pub fn duration(&self) -> SignedDuration {
        self.duration
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Match {
    /// When the match holds over `facts` and `soaks` at `now`: now, at a
    /// later instant, or at no time. A fact's test and the capture's
    /// `older` hold now or at no time. A fact of several values holds a
    /// comparison when any value does, and a fact absent holds no `is`,
    /// `in` or `contains`; `contains` evens the case of both texts
    /// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
    /// `older` reads the `event_at` fact against `now`, and holds when the
    /// age is past its span, strictly. A soak holds at its start plus its
    /// span, that instant included, and at no time where `soaks` holds no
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
            Match::Older(span) => {
                Holds::now_if(age(facts, now).is_some_and(|age| age > span.duration()))
            }
            Match::Soak {
                installation,
                soak_time,
            } => match soaks
                .get(installation)
                .and_then(|start| start.checked_add(soak_time.duration()).ok())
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
    "when",
    "kind",
    "repository",
    "person",
    "drop",
    "priority",
    "window",
];

const NOT_A_MATCH: &str = "is not a match: a table of exactly one of `all`, `any`, `not` and \
                           `older`, of `fact` with exactly one of `is`, `in`, `exists` and \
                           `contains`, or of exactly `installation` and `soak_time` (123)";

impl Policy {
    /// Reads the policy of a settings document
    /// (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome): its
    /// `[[rules]]`, in order, each checked whole; no `rules` is a policy of
    /// none. The document's other tables are not read.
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

/// One rule, its fields checked in the order name, match, outcome,
/// priority and window, after any field the profile does not name
/// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
fn read_rule(table: &Table, at: &str) -> Result<Rule, SettingsError> {
    unnamed(table, &RULE_FIELDS, at)?;
    let name = required_text(table, "name", at)?;
    if !is_rule_name(&name) {
        return Err(SettingsError::new(
            path(at, "name"),
            format!("is `{name}`, not lowercase letters, digits and `-`"),
        ));
    }
    let when = match table.get("when") {
        None => return Err(SettingsError::new(path(at, "when"), "is missing")),
        Some(when) => read_match(when, &path(at, "when"))?,
    };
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
        when,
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

/// The match `value` spells at `at`.
fn read_match(value: &Toml, at: &str) -> Result<Match, SettingsError> {
    let Toml::Table(table) = value else {
        return Err(SettingsError::new(at, NOT_A_MATCH));
    };
    let only = |name: &str| table.len() == 1 && table.contains_key(name);
    if only("all") || only("any") {
        let name = if only("all") { "all" } else { "any" };
        let list = path(at, name);
        let Toml::Array(items) = &table[name] else {
            return Err(SettingsError::new(list, "is not a list of matches"));
        };
        let matches = items
            .iter()
            .enumerate()
            .map(|(n, item)| read_match(item, &format!("{list}[{n}]")))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(if name == "all" {
            Match::All(matches)
        } else {
            Match::Any(matches)
        });
    }
    if only("not") {
        return Ok(Match::Not(Box::new(read_match(
            &table["not"],
            &path(at, "not"),
        )?)));
    }
    if only("older") {
        return read_span(&table["older"], &path(at, "older")).map(Match::Older);
    }
    if table.len() == 2 && table.contains_key("installation") && table.contains_key("soak_time") {
        let field = path(at, "installation");
        let installation = match &table["installation"] {
            Toml::String(name) if name.is_empty() => {
                return Err(SettingsError::new(field, "is empty"));
            }
            Toml::String(name) => name.clone(),
            _ => return Err(SettingsError::new(field, "is not a text")),
        };
        let soak_time = read_span(&table["soak_time"], &path(at, "soak_time"))?;
        return Ok(Match::Soak {
            installation,
            soak_time,
        });
    }
    let test = table.keys().find(|key| *key != "fact").map(String::as_str);
    let (true, 2, Some(test @ ("is" | "in" | "exists" | "contains"))) =
        (table.contains_key("fact"), table.len(), test)
    else {
        return Err(SettingsError::new(at, NOT_A_MATCH));
    };
    let name = match &table["fact"] {
        Toml::String(name) if sort(name).is_some() => name.clone(),
        Toml::String(name) => {
            return Err(SettingsError::new(
                path(at, "fact"),
                format!("is `{name}`, not a fact's name C.9 spells"),
            ));
        }
        _ => return Err(SettingsError::new(path(at, "fact"), "is not a text")),
    };
    let field = path(at, test);
    let text = is_text(&name);
    let test = match (test, &table[test]) {
        ("is", value) => Test::Is(read_value(value, &field, text)?),
        ("in", Toml::Array(items)) => Test::In(
            items
                .iter()
                .enumerate()
                .map(|(n, item)| read_value(item, &format!("{field}[{n}]"), text))
                .collect::<Result<Vec<_>, _>>()?,
        ),
        ("in", _) => return Err(SettingsError::new(field, "is not a list of values")),
        ("exists", Toml::Boolean(flag)) => Test::Exists(*flag),
        ("exists", _) => return Err(SettingsError::new(field, "is not true or false")),
        (_, Toml::String(text)) => Test::Contains(text.clone()),
        _ => return Err(SettingsError::new(field, "is not a text")),
    };
    Ok(Match::Fact { name, test })
}

/// The span `value` spells at `at`, as `older` and `soak_time` give one.
fn read_span(value: &Toml, at: &str) -> Result<Span, SettingsError> {
    match value {
        Toml::String(text) => Span::parse(text).ok_or_else(|| {
            SettingsError::new(
                at,
                format!("is `{text}`, not a whole number of `m`, `h` or `d`"),
            )
        }),
        _ => Err(SettingsError::new(at, "is not a span")),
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
        Toml::Float(number) => Number::from_f64(*number)
            .map(Value::Number)
            .ok_or_else(|| SettingsError::new(at, "is not a number JSON spells")),
        Toml::Boolean(flag) => Ok(Value::Bool(*flag)),
        Toml::Datetime(_) => Err(SettingsError::new(
            at,
            "is a TOML date or time: a date is spelled as an offer spells it, in a string",
        )),
        _ => Err(SettingsError::new(
            at,
            "is not a text, a number, true or false, or a date",
        )),
    }
}
