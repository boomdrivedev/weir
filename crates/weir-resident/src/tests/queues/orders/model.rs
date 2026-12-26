//! What must hold once every queue is at rest, read from what was noted, with
//! no task and no clock. It knows the rule of the tests' tables and nothing of
//! how the queues work.

use std::collections::{BTreeMap, BTreeSet};

use super::super::{here, Stepped};

/// What was noted, in the order that it happened.
#[derive(Clone, Debug)]
pub(super) enum Noted {
    /// The queues opened on a store that held steps of these things.
    Opened(Vec<String>),
    /// The function ran.
    Ran(Run),
    /// News of the thing was sent, as the tables held these of its steps.
    News { thing: String, held: Vec<String> },
    /// Another host wrote the step.
    Theirs { thing: String, id: String },
}

/// One run of the function.
#[derive(Clone, Debug)]
pub(super) struct Run {
    pub(super) thing: String,
    pub(super) of: Of,
    /// The steps of the state that it was given.
    pub(super) state: Vec<String>,
    /// The step that it gave, but for one that begins the act `begun`.
    pub(super) wrote: Option<String>,
    /// The act that it asked to begin though its state holds that act begun
    /// with no end. weir refuses that, so the run writes nothing.
    pub(super) begun: Option<String>,
    /// The steps that it was told still wait for the order.
    pub(super) waiting: Vec<String>,
}

/// The message of a run. All but the last two name one message.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Of {
    Request(String),
    Ended(String),
    Unfinished(String),
    Stored(String),
    News,
    /// Events of this host got their place.
    Confirmed,
}

impl Of {
    /// Whether it only wakes its queue, so that a later one stands for it.
    fn wakes(&self) -> bool {
        matches!(self, Of::News | Of::Confirmed)
    }
}

/// What the caller of a request got.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Got {
    /// The ids of the steps that it wrote.
    Yes(Vec<String>),
    Refused,
    Stopped,
    Failed(String),
    /// Nothing at all.
    Silence,
}

/// All that a run of a plan left.
pub(super) struct Left {
    pub(super) noted: Vec<Noted>,
    /// Each request's id, the opening that it was made in, and its answer.
    pub(super) answers: Vec<(String, usize, Got)>,
    /// The object's log.
    pub(super) log: Vec<Stepped>,
    /// The steps of each thing in the host's tables, in order.
    pub(super) tables: BTreeMap<String, Vec<String>>,
    /// Each act that took effect, once for each time.
    pub(super) effects: Vec<String>,
    /// What the outside holds of each thing.
    pub(super) outside: BTreeMap<String, u64>,
}

/// The steps of `thing` that the tables apply, by the tables' rule: each step
/// of a thing that stands on commit, and else each that names the last one.
pub(super) fn standing(log: &[Stepped], thing: &str) -> Vec<String> {
    let mut steps: Vec<String> = Vec::new();
    for step in log.iter().filter(|step| step.thing == thing) {
        if here(thing) || step.after == steps.last().cloned().unwrap_or_default() {
            steps.push(step.id.clone());
        }
    }
    steps
}

/// One opening of the queues, and what was noted until the next, each with its
/// place in the whole.
struct Opening<'a> {
    things: &'a [String],
    noted: Vec<(usize, &'a Noted)>,
}

impl Opening<'_> {
    fn runs<'a>(&'a self, thing: &'a str) -> impl Iterator<Item = (usize, &'a Run)> {
        self.noted
            .iter()
            .filter_map(move |(at, noted)| match noted {
                Noted::Ran(run) if run.thing == thing => Some((*at, run)),
                _ => None,
            })
    }
}

fn openings(noted: &[Noted]) -> Vec<Opening<'_>> {
    let mut openings: Vec<Opening<'_>> = Vec::new();
    for (at, noted) in noted.iter().enumerate() {
        match (noted, openings.last_mut()) {
            (Noted::Opened(things), _) => openings.push(Opening {
                things,
                noted: Vec::new(),
            }),
            (_, Some(opening)) => opening.noted.push((at, noted)),
            (_, None) => {}
        }
    }
    openings
}

/// The steps that must stand for `run` to count: its own, which names the one
/// before it, or, where it wrote none, those that it was decided on.
fn rests_on(run: &Run) -> Vec<&String> {
    match &run.wrote {
        _ if here(&run.thing) => Vec::new(),
        Some(wrote) => vec![wrote],
        None => run.state.iter().collect(),
    }
}

/// Each thing that is wrong with what a run of a plan left.
pub(super) fn faults(left: &Left) -> Vec<String> {
    let mut faults = Vec::new();
    let openings = openings(&left.noted);
    let things: BTreeSet<&String> = (left.log.iter().map(|step| &step.thing))
        .chain(left.tables.keys())
        .collect();
    let stands: BTreeMap<&str, Vec<String>> = things
        .iter()
        .map(|thing| (thing.as_str(), standing(&left.log, thing)))
        .collect();
    let none = Vec::new();
    let of = |thing: &str| stands.get(thing).unwrap_or(&none);
    for thing in &things {
        let held = left.tables.get(*thing).unwrap_or(&none);
        let as_ordered = if here(thing) {
            // The tables keep the order of the log in one place for all.
            held.iter().collect::<BTreeSet<_>>() == of(thing).iter().collect()
        } else {
            held == of(thing)
        };
        if !as_ordered {
            faults.push(format!(
                "the tables hold {held:?} of {thing}, and the order gives {:?}",
                of(thing)
            ));
        }
    }
    for (number, opening) in openings.iter().enumerate() {
        let last = number + 1 == openings.len();
        let ran: BTreeSet<&String> = (opening.noted.iter())
            .filter_map(|(_, noted)| match noted {
                Noted::Ran(run) => Some(&run.thing),
                _ => None,
            })
            .collect();
        for thing in ran {
            let runs: Vec<_> = opening.runs(thing).collect();
            decided_once(&runs, of(thing), &left.log, last, &mut faults);
            in_order(&runs, of(thing), &left.log, &mut faults);
        }
    }
    if let Some(last) = openings.last() {
        for thing in &things {
            if let Some((_, run)) = last.runs(thing).last() {
                if !run.waiting.is_empty() {
                    faults.push(format!("nothing came after the order: {run:?}"));
                }
            }
        }
    }
    news(&openings, &of, &mut faults);
    theirs(&left.noted, &openings, &of, &mut faults);
    answers(left, &openings, &of, &mut faults);
    acts(left, &openings, &of, &mut faults);
    faults
}

/// Whether the thing's order holds no begin of the act that `run` was handed
/// back, of those in its state. The act then is dropped with no run. A later
/// request can begin it anew.
fn never_began(run: &Run, stands: &[String], log: &[Stepped]) -> bool {
    let Of::Unfinished(act) = &run.of else {
        return false;
    };
    !log.iter().any(|step| {
        step.kind == "began"
            && step.act == *act
            && run.state.contains(&step.id)
            && stands.contains(&step.id)
    })
}

/// Each message is decided again only where what it rested on fell, and in the
/// last opening its last decision stands.
fn decided_once(
    runs: &[(usize, &Run)],
    stands: &[String],
    log: &[Stepped],
    last: bool,
    faults: &mut Vec<String>,
) {
    for (place, (_, run)) in runs.iter().enumerate() {
        if run.of.wakes() {
            continue;
        }
        let again = runs[place + 1..]
            .iter()
            .any(|(_, other)| other.of == run.of);
        let fell = rests_on(run).iter().any(|step| !stands.contains(step));
        if again && !fell {
            faults.push(format!("{run:?} was decided again though it stood"));
        }
        if !again && fell && last && !never_began(run, stands, log) {
            faults.push(format!("{run:?} fell and was not decided again"));
        }
    }
}

/// Whether `state` lacks a step that must stand for `run` to count.
fn fell(run: &Run, state: &[String]) -> bool {
    rests_on(run).iter().any(|step| !state.contains(step))
}

/// The place of each run's message among those of its thing. Messages come to
/// be decided in the order that they came, so it is that of the message's first
/// run. News has no name, so a run of news is of the earliest news that fell and
/// was not decided again, or else of new news. An act is handed back at the
/// start's place, before all else, whenever it is found.
fn places(runs: &[(usize, &Run)]) -> Vec<usize> {
    // The first and the last run of each message that only wakes.
    let mut news: Vec<(usize, usize)> = Vec::new();
    let place = |(at, (_, run)): (usize, &(usize, &Run))| match run.of {
        Of::Unfinished(_) => 0,
        Of::News | Of::Confirmed => {
            let fallen = |(_, last): &&mut (usize, usize)| {
                runs[*last].1.of == run.of && fell(runs[*last].1, &run.state)
            };
            if let Some((first, last)) = news.iter_mut().find(fallen) {
                *last = at;
                *first + 1
            } else {
                news.push((at, at));
                at + 1
            }
        }
        _ => {
            let first = runs.iter().position(|(_, other)| other.of == run.of);
            first.unwrap_or(at) + 1
        }
    };
    runs.iter().enumerate().map(place).collect()
}

/// No message is decided on a state in which an earlier one's decision has
/// fallen, before that one is decided again.
fn in_order(runs: &[(usize, &Run)], stands: &[String], log: &[Stepped], faults: &mut Vec<String>) {
    let places = places(runs);
    for (at, (_, later)) in runs.iter().enumerate() {
        for (before, (_, earlier)) in runs[..at].iter().enumerate() {
            // Later news can stand for fallen news, which `news` holds.
            if !earlier.of.wakes()
                && places[before] < places[at]
                && !never_began(earlier, stands, log)
                && fell(earlier, &later.state)
                && !(runs[before + 1..at].iter()).any(|(_, run)| run.of == earlier.of)
            {
                faults.push(format!(
                    "{later:?} was decided before the fallen {earlier:?}"
                ));
            }
        }
    }
}

/// After each piece of news, the function got news on a state with every step
/// that the tables held as it came and that stands. A restart's own news stands
/// for what the stop lost.
fn news<'a>(
    openings: &[Opening<'_>],
    stands: &impl Fn(&str) -> &'a Vec<String>,
    faults: &mut Vec<String>,
) {
    for (number, opening) in openings.iter().enumerate() {
        for (sent, noted) in &opening.noted {
            let Noted::News { thing, held } = noted else {
                continue;
            };
            let facts: Vec<_> = (held.iter())
                .filter(|step| stands(thing).contains(step))
                .collect();
            let heard = openings[number..].iter().any(|opening| {
                opening.runs(thing).any(|(at, run)| {
                    at > *sent
                        && run.of == Of::News
                        && facts.iter().all(|fact| run.state.contains(fact))
                })
            });
            let lost = openings[number + 1..]
                .iter()
                .all(|later| !later.things.contains(thing));
            let excused = number + 1 < openings.len() && lost;
            if !heard && !excused {
                faults.push(format!(
                    "no news of {thing} was decided after the news at {sent}, with {facts:?}"
                ));
            }
        }
        if number + 1 == openings.len() {
            for thing in opening.things {
                if !opening.runs(thing).any(|(_, run)| run.of == Of::News) {
                    faults.push(format!("{thing} got no news at the last start"));
                }
            }
        }
    }
}

/// Each step of another host is handed over on a state that holds it where it
/// stands, or a later start's news has it.
fn theirs<'a>(
    noted: &[Noted],
    openings: &[Opening<'_>],
    stands: &impl Fn(&str) -> &'a Vec<String>,
    faults: &mut Vec<String>,
) {
    for (sent, noted) in noted.iter().enumerate() {
        let Noted::Theirs { thing, id } = noted else {
            continue;
        };
        let stood = stands(thing).contains(id);
        let handed = openings.iter().any(|opening| {
            let after = opening.noted.first().is_some_and(|(at, _)| *at > sent);
            opening.runs(thing).any(|(_, run)| {
                let holds = !stood || run.state.contains(id);
                match &run.of {
                    Of::Stored(step) => step == id && holds,
                    // The news of a start after the step.
                    Of::News => after && holds,
                    _ => false,
                }
            })
        });
        // A step that stands nowhere, sent before a start, asks for nothing.
        let nothing = !stood
            && openings
                .last()
                .is_some_and(|last| last.noted.first().is_none_or(|(at, _)| *at > sent));
        if !handed && !nothing {
            faults.push(format!("{id} of {thing} was not handed over"));
        }
    }
}

/// Each request is answered once, with what its last run gave and stands. No
/// caller hears a refusal, the function's or weir's own of an act that is begun
/// already, that rests on a step that fell.
fn answers<'a>(
    left: &Left,
    openings: &[Opening<'_>],
    stands: &impl Fn(&str) -> &'a Vec<String>,
    faults: &mut Vec<String>,
) {
    for (id, number, got) in &left.answers {
        let of = Of::Request(id.clone());
        let run = (openings[*number].noted.iter().rev()).find_map(|(_, noted)| match noted {
            Noted::Ran(run) if run.of == of => Some(run),
            _ => None,
        });
        let kept = (left.log.iter())
            .filter(|step| step.words == *id && stands(&step.thing).contains(&step.id))
            .count();
        if kept > 1 {
            faults.push(format!("{id} stands {kept} times"));
        }
        let last = number + 1 == openings.len();
        let right = match (got, run) {
            (Got::Yes(steps), Some(run)) => {
                let wrote: Vec<_> = run.wrote.iter().cloned().collect();
                run.begun.is_none()
                    && *steps == wrote
                    && rests_on(run)
                        .iter()
                        .all(|step| stands(&run.thing).contains(step))
            }
            (Got::Refused, Some(run)) => run.wrote.is_none() && run.begun.is_none(),
            (Got::Failed(words), Some(run)) => {
                (run.begun.iter()).any(|act| words.contains(&format!("`{act}`")))
            }
            (Got::Stopped, _) => !last,
            _ => false,
        };
        if !right {
            faults.push(format!("{id} got {got:?}, and its last run was {run:?}"));
        }
        if let (Got::Refused | Got::Failed(_), Some(run)) = (got, run) {
            if fell(run, stands(&run.thing)) {
                faults.push(format!(
                    "{id} got {got:?}, which rests on a step that fell: {run:?}"
                ));
            }
        }
    }
}

/// Each act whose begin stands has one end and took effect once, and no other
/// act took effect. The last fact read of a thing is what the outside holds.
fn acts<'a>(
    left: &Left,
    openings: &[Opening<'_>],
    stands: &impl Fn(&str) -> &'a Vec<String>,
    faults: &mut Vec<String>,
) {
    let kept: Vec<&Stepped> = (left.log.iter())
        .filter(|step| stands(&step.thing).contains(&step.id))
        .collect();
    let began = |act: &String| {
        kept.iter()
            .any(|step| step.kind == "began" && step.act == *act)
    };
    for step in kept.iter().filter(|step| step.kind == "began") {
        let ends = (kept.iter())
            .filter(|other| other.kind == "ended" && other.act == step.act)
            .count();
        let effects = left.effects.iter().filter(|act| **act == step.act).count();
        if (ends, effects) != (1, 1) {
            faults.push(format!(
                "{} has {ends} ends and took effect {effects} times",
                step.act
            ));
        }
    }
    for act in left.effects.iter().filter(|act| !began(act)) {
        faults.push(format!("{act} took effect, and its begin does not stand"));
    }
    let Some(last) = openings.last() else { return };
    for (thing, value) in &left.outside {
        let told = last.things.contains(thing)
            || (last.noted.iter())
                .any(|(_, noted)| matches!(noted, Noted::News { thing: of, .. } if of == thing));
        let fact = (kept.iter().rev())
            .find(|step| step.thing == *thing && step.kind == "fact")
            .and_then(|step| step.words.split_once(':'))
            .map(|(_, value)| value.to_string());
        if told && fact != Some(value.to_string()) {
            faults.push(format!(
                "the outside holds {value} of {thing}, and the last fact is {fact:?}"
            ));
        }
    }
}
