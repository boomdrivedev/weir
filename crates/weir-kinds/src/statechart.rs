//! A statechart kind: a `[kinds.<kind>]` table holding `regions` and no
//! `stages`, read into the engine's types beside the simple kinds
//! (a-statechart-kind-is-read-by-read-kinds-and-checked-whole). A state's
//! `params` say who ends its stage by the same `policy` as a simple kind's
//! stage, and what that stage is refused for a state is too, in the same
//! words, the keys `conversation`, `proposes`, `wait` and `ending` among it
//! (a-stages-end-takes-the-policy-auto-or-manual).

use std::collections::BTreeMap;
use std::fmt;

use toml::{Table, Value};
use weir_engine::{Decision, Effect, Guard, Region, State, Statechart, Transition};

use crate::deliverable::Deliverable;
use crate::fields::{boolean, field, flag, strings, unnamed};
use crate::guard::read_guard;
use crate::identity::Identity;
use crate::kinds::{
    read_branch, read_change_reader, read_landing_fix, read_lands_as, read_max_landing_fixes,
    read_version,
};
use crate::name::{fault, NAME};
use crate::policy::{
    manual_with_agents, read_policy, refuse_retired, Policy, AUTO_WITH_CLAIMS,
    AUTO_WITH_NO_DELIVERABLE, MANUAL_REPEATS, MANUAL_WITH_AGENTS_RULE,
};
use crate::refusal::Problems;

/// The fields of a statechart kind the format names; every other key is a
/// section (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
pub(crate) const KIND_FIELDS: &[&str] = &[
    "version",
    "title",
    "label",
    "branch",
    "starts_unready",
    "lands",
    "lands_as",
    "landing_fix",
    "max_landing_fixes",
    "change_reader",
    "regions",
];

/// The fields of a region the format names.
pub(crate) const REGION_FIELDS: [&str; 2] = ["initial", "states"];

/// The fields of a state the format names.
pub(crate) const STATE_FIELDS: [&str; 9] = [
    "final",
    "decision",
    "entry",
    "exit",
    "machine",
    "params",
    "enter",
    "regions",
    "transitions",
];

/// The keys of a state's `params` that only a stage with an agent has. A
/// state that runs a command gives none of them, so a state that gives one is
/// held to what ends an auto stage and any other is not
/// (a-stages-end-takes-the-policy-auto-or-manual).
const AGENT_PARAMS: [&str; 3] = ["agents", "policy", "repository_rules"];

/// The fields of a transition the format names.
pub(crate) const TRANSITION_FIELDS: [&str; 5] = ["when", "to", "effects", "bump", "enter"];

/// The fields of an effect the format names.
pub(crate) const EFFECT_FIELDS: [&str; 2] = ["do", "args"];

/// The fields of a decision the format names.
pub(crate) const DECISION_FIELDS: [&str; 3] = ["kind", "answers", "shows"];

/// Why a statechart kind that does not land names no landing fix
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
const LANDING_FIX_NOT_LANDING: &str =
    "is on a kind that does not land, and only a kind that lands names its landing fix";

/// Why a statechart kind that does not land names no bound on its landing
/// fixes
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
const MAX_LANDING_FIXES_NOT_LANDING: &str =
    "is on a kind that does not land, and only a kind that lands names how many landing fixes it runs";

/// Why a kind's table holding both `stages` and `regions` is refused
/// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
pub(crate) const STAGES_AND_REGIONS: &str = "is declared beside `stages`, and a kind's table holds stages for a simple kind or regions for a statechart kind, never both";

/// A statechart kind: its statechart, in the engine's types, its name and
/// version the kind's, and the fields of the kind the format names beside
/// it (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
#[derive(Debug, Clone, PartialEq)]
pub struct StatechartKind {
    /// Its statechart: its regions side by side, its name the kind's key
    /// under `kinds` and its version the kind's `version`, at least 1 and 1
    /// when left out
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub statechart: Statechart,
    /// Its `title`, the words a person reads for it, a non-empty
    /// string.
    pub title: String,
    /// Its `label`, a non-empty string; `None` when left out. What it
    /// means is its reader's.
    pub label: Option<String>,
    /// The prefix of its places' branches; the kind's name when left out,
    /// as a simple kind's.
    pub branch: String,
    /// Whether its first stage starts in a place that could not be made
    /// ready; false when left out, as a simple kind's. Starting the stage
    /// is the reader's
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub starts_unready: bool,
    /// Whether its work is submitted; false when left out.
    pub lands: bool,
    /// What its merges land as, as a simple kind's: one word of ASCII
    /// lowercase letters as written, on a kind that lands alone; `None` when
    /// left out
    /// (flume-lands-a-place-under-its-title-and-its-kinds-type).
    pub lands_as: Option<String>,
    /// Its landing fix, the kind a place runs when the merge queue sends
    /// its branch back, named by that kind's identity with its version and
    /// returned as written; `None` when left out. Only a statechart kind
    /// that lands names it, and which kind it resolves to is the reader's
    /// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats,
    /// weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub landing_fix: Option<Identity>,
    /// How many landing fixes it runs, at least 0; `None` when left out,
    /// its meaning then its reader's. Only a statechart kind that lands
    /// names it
    /// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
    pub max_landing_fixes: Option<u64>,
    /// Its change reader, named by the plugin that gives it, as a simple
    /// kind's is and returned as written, whether or not the kind lands;
    /// `None` when left out, and the kind then reads no change. Finding the
    /// plugin is the reader's
    /// (a-kind-names-its-change-reader-by-the-plugin-that-gives-it,
    /// weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub change_reader: Option<String>,
    /// The stage template's parameters of each state that gives `params`,
    /// by the state's path: its regions' names and its own joined by `.`,
    /// as `stages.test`.
    pub params: BTreeMap<String, Params>,
    /// Every key of the kind the format does not name, unread and as
    /// written, `agents` among them
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub sections: Table,
}

impl StatechartKind {
    /// The kind's name, its statechart's
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub fn name(&self) -> &str {
        &self.statechart.name
    }

    /// The kind's version, its statechart's
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub fn version(&self) -> u64 {
        self.statechart.version
    }
}

/// The stage template's parameters a state gives in its `params`, read
/// wherever a state gives them, whatever its `machine` names; every other
/// key of `params` is a template's own, left as written in the engine's
/// state (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Params {
    /// Its `agents`: entries with their settings, or a rule its reader
    /// resolves; `None` when left out.
    pub agents: Option<ParamAgents>,
    /// Its `join`: all, any or a count; `None` when left out
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub join: Option<Join>,
    /// Its `on_fail`, the state of its own region a send-back returns to;
    /// `None` when left out.
    pub on_fail: Option<String>,
    /// Its `max_send_backs`, how many times before the work waits on its
    /// caller, at least 0; `None` when left out.
    pub max_send_backs: Option<u64>,
    /// Its `policy`, who ends its stage; auto when left out, as a simple
    /// stage's is (a-stages-end-takes-the-policy-auto-or-manual).
    pub policy: Policy,
    /// Its `deliverables`, each spelled as a simple stage's is, several or
    /// none; `None` when left out
    /// (a-deliverable-is-one-of-seven-spellings-claims-among-them).
    pub deliverables: Option<Vec<Deliverable>>,
    /// Its `repository_rules`, whether it asks for every rule of its
    /// repository at its agent's start; false when left out, as a simple
    /// stage's is
    /// (a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).
    pub repository_rules: bool,
}

/// A state's `params.agents`.
#[derive(Debug, Clone, PartialEq)]
pub enum ParamAgents {
    /// A list of entries, each a table of its settings as written, as a
    /// simple stage's `agents` are.
    Entries(Vec<Table>),
    /// `{ rule, pattern }`: a rule its reader resolves against the
    /// place.
    Rule {
        /// Its `rule`, by name as written; what it means is the reader's.
        rule: String,
        /// Its `pattern`, as written; `None` when left out.
        pattern: Option<String>,
    },
}

/// A state's `params.join`: all, any or a count
/// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole). Its
/// [`Display`](fmt::Display) is its spelling: `all`, `any` or `count:<n>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Join {
    /// `all`.
    All,
    /// `any`.
    Any,
    /// `count:<n>`, `n` at least 1.
    Count(u64),
}

impl Join {
    /// The join a spelling names: `all`, `any` or `count:<n>`, `n` a whole
    /// number of at least 1 in decimal digits with no leading zero.
    fn from_spelling(spelling: &str) -> Option<Self> {
        match spelling {
            "all" => Some(Self::All),
            "any" => Some(Self::Any),
            _ => {
                let n = spelling.strip_prefix("count:")?;
                if n.is_empty() || n.starts_with('0') || !n.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                n.parse().ok().map(Self::Count)
            }
        }
    }
}

impl fmt::Display for Join {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => f.write_str("all"),
            Self::Any => f.write_str("any"),
            Self::Count(n) => write!(f, "count:{n}"),
        }
    }
}

/// A statechart kind's table, `kinds.<name>` at `at`, holding `regions` and
/// no `stages`, read into the engine's types and checked whole, every
/// failing field refused by its path
/// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
///
/// The walk names its problems in one order: the kind's `version`,
/// `branch`, `title`, `label`, `starts_unready`, `lands` and `lands_as`, its
/// regions in name order, then its `landing_fix`, `max_landing_fixes` and
/// `change_reader`. In a region, its key, its `initial`'s shape and its
/// states in name order; in a state, its key, `final`, `decision`, `entry`,
/// `exit`, `machine`, `params`, `enter`, its own regions and its transitions
/// in order. Once a region's states are
/// read, its `initial`, each transition's `to` and each state's
/// `params.on_fail` are checked against them, in state order.
pub(crate) fn read_statechart_kind(
    name: &str,
    kind: &Table,
    at: &str,
    problems: &mut Problems,
) -> StatechartKind {
    let mut walk = Walk {
        problems,
        params: BTreeMap::new(),
    };
    let version = read_version(kind, at, walk.problems);
    let branch = read_branch(name, kind, at, walk.problems);
    let title = walk.title(kind, at);
    let label = walk.label(kind, at);
    let starts_unready = boolean(kind, "starts_unready", at, walk.problems);
    let before = walk.problems.len();
    let lands = boolean(kind, "lands", at, walk.problems);
    let lands_read = (walk.problems.len() == before).then_some(lands);
    let lands_as = read_lands_as(kind, lands_read, at, walk.problems);
    let regions = walk.regions(kind.get("regions"), &field(at, "regions"), None);
    // Beside a `lands` the read refused, `lands` is named once, by its own
    // field, and neither is judged against it
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let not_landing = lands_read == Some(false);
    let landing_fix = read_landing_fix(
        kind,
        not_landing.then_some(LANDING_FIX_NOT_LANDING),
        at,
        walk.problems,
    );
    let max_landing_fixes = read_max_landing_fixes(
        kind,
        not_landing.then_some(MAX_LANDING_FIXES_NOT_LANDING),
        at,
        walk.problems,
    );
    let change_reader = read_change_reader(kind, at, walk.problems);
    StatechartKind {
        statechart: Statechart {
            name: name.to_owned(),
            version,
            regions,
        },
        title,
        label,
        branch,
        starts_unready,
        lands,
        lands_as,
        landing_fix,
        max_landing_fixes,
        change_reader,
        params: walk.params,
        sections: unnamed(kind, KIND_FIELDS),
    }
}

/// One statechart kind's walk: the problems the declaration's read
/// gathers, and the stage template's parameters of each state read so far,
/// by its path.
struct Walk<'a> {
    problems: &'a mut Problems,
    params: BTreeMap<String, Params>,
}

impl Walk<'_> {
    /// The kind's `title`: a non-empty string it must hold.
    fn title(&mut self, kind: &Table, at: &str) -> String {
        match kind.get("title") {
            Some(Value::String(title)) if !title.is_empty() => title.clone(),
            None => {
                self.problems.refuse(
                    &field(at, "title"),
                    "is missing, and a statechart kind holds its title, the words a person reads for it",
                );
                String::new()
            }
            Some(_) => {
                self.problems
                    .refuse(&field(at, "title"), "must be a non-empty string");
                String::new()
            }
        }
    }

    /// The kind's `label`: a non-empty string; `None` when left out.
    fn label(&mut self, kind: &Table, at: &str) -> Option<String> {
        match kind.get("label")? {
            Value::String(label) if !label.is_empty() => Some(label.clone()),
            _ => {
                self.problems
                    .refuse(&field(at, "label"), "must be a non-empty string");
                None
            }
        }
    }

    /// A statechart's `regions` at `here`, by name in name order: the
    /// kind's, `within` none, one or more, and a state's own, `within` the
    /// state's path, none when left out or empty
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole). A
    /// region's key is a name, and one that is no name is refused naming
    /// it, nothing under it read.
    fn regions(
        &mut self,
        regions: Option<&Value>,
        here: &str,
        within: Option<&str>,
    ) -> BTreeMap<String, Region> {
        let mut read = BTreeMap::new();
        let table = match (regions, within) {
            (None, Some(_)) => return read,
            (Some(Value::Table(table)), Some(_)) => table,
            (Some(Value::Table(table)), None) if !table.is_empty() => table,
            (Some(Value::Table(_)), None) => {
                self.problems
                    .refuse(here, "is empty, and a statechart holds one or more regions");
                return read;
            }
            _ => {
                self.problems.refuse(
                    here,
                    "must be a table of regions, each with its initial state and its states",
                );
                return read;
            }
        };
        for (name, region) in in_name_order(table) {
            let at = field(here, name);
            if let Some(fault) = fault(name) {
                self.problems
                    .refuse(&at, format!("{fault}, and a region's name is {NAME}"));
                continue;
            }
            let Value::Table(region) = region else {
                self.problems.refuse(
                    &at,
                    "must be a table holding its initial state and its states",
                );
                continue;
            };
            let path = match within {
                None => name.clone(),
                Some(within) => format!("{within}.{name}"),
            };
            read.insert(name.clone(), self.region(region, &at, &path));
        }
        read
    }

    /// A region, `regions.<region>` at `at`, its path `path`: its initial
    /// state and its states, the states in name order and then, once they
    /// are read, every name of a state of the region checked against them
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole). Where
    /// its `states` is refused, its `initial` is named for its own shape
    /// alone, judged against no states.
    fn region(&mut self, region: &Table, at: &str, path: &str) -> Region {
        let initial = match region.get("initial") {
            None => {
                self.problems.refuse(
                    &field(at, "initial"),
                    "is missing, and a region names the state it starts in",
                );
                None
            }
            Some(Value::String(initial)) if !initial.is_empty() => Some(initial.clone()),
            Some(_) => {
                self.problems.refuse(
                    &field(at, "initial"),
                    "must be a non-empty string naming a state of the region",
                );
                None
            }
        };
        let here = field(at, "states");
        let mut states = BTreeMap::new();
        let mut targets = Targets::default();
        let names = match region.get("states") {
            None => {
                self.problems
                    .refuse(&here, "is missing, and a region holds one or more states");
                None
            }
            Some(Value::Table(table)) if table.is_empty() => {
                self.problems
                    .refuse(&here, "is empty, and a region holds one or more states");
                None
            }
            Some(Value::Table(table)) => {
                for (name, state) in in_name_order(table) {
                    let at = field(&here, name);
                    if let Some(fault) = fault(name) {
                        self.problems
                            .refuse(&at, format!("{fault}, and a state's name is {NAME}"));
                        continue;
                    }
                    let Value::Table(state) = state else {
                        self.problems.refuse(&at, "must be a table");
                        continue;
                    };
                    let state = self.state(state, &at, &format!("{path}.{name}"), &mut targets);
                    states.insert(name.clone(), state);
                }
                Some(table)
            }
            Some(_) => {
                self.problems
                    .refuse(&here, "must be a table of one or more states");
                None
            }
        };
        if let Some(names) = names {
            if let Some(initial) = &initial {
                self.held(names, &field(at, "initial"), initial);
            }
            for (at, target) in &targets.to {
                self.held(names, at, target);
            }
            for (at, target) in &targets.on_fail {
                self.held(names, at, target);
            }
        }
        Region {
            initial: initial.unwrap_or_default(),
            states,
            sections: unnamed(region, &REGION_FIELDS),
        }
    }

    /// A state's name a field at `at` gives, refused naming the field where
    /// `states`, its region's as written, holds no state of that name
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    fn held(&mut self, states: &Table, at: &str, name: &str) {
        if !states.contains_key(name) {
            self.problems
                .refuse(at, format!("`{name}` names no state of this region"));
        }
    }

    /// A state, `states.<state>` at `at`, its path `path`, every name of a
    /// state of its region it gives gathered in `targets`.
    fn state(&mut self, state: &Table, at: &str, path: &str, targets: &mut Targets) -> State {
        let is_final = boolean(state, "final", at, self.problems);
        let decision = self.decision(state, at);
        let entry = self.effects(state, "entry", at);
        let exit = self.effects(state, "exit", at);
        let machine = self.name(state, "machine", at);
        let params = match state.get("params") {
            None => None,
            Some(Value::Table(params)) => {
                let read = self.stage_params(params, &field(at, "params"), targets);
                self.params.insert(path.to_owned(), read);
                Some(params.clone())
            }
            Some(_) => {
                self.problems.refuse(
                    &field(at, "params"),
                    "must be a table of the parameters it gives what it runs",
                );
                None
            }
        };
        let enter = self.enter(state, at);
        let regions = self.regions(state.get("regions"), &field(at, "regions"), Some(path));
        let transitions = self.transitions(state, at, targets);
        State {
            is_final,
            decision,
            entry,
            exit,
            machine,
            params,
            enter,
            regions,
            transitions,
            sections: unnamed(state, &STATE_FIELDS),
        }
    }

    /// The stage template's parameters a state's `params` at `at` gives,
    /// read whatever its `machine` names, its `on_fail` gathered in
    /// `targets`; every other key is a template's own, left as written in
    /// the state
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole). The keys
    /// that said who ends a stage before `policy` did are refused first.
    fn stage_params(&mut self, params: &Table, at: &str, targets: &mut Targets) -> Params {
        let retired = refuse_retired(params, at, self.problems);
        let policy = read_policy(params, at, self.problems);
        let agents = params.get("agents").and_then(|agents| {
            let read = match agents {
                Value::Array(items) => items
                    .iter()
                    .map(|item| item.as_table().cloned())
                    .collect::<Option<Vec<_>>>()
                    .map(ParamAgents::Entries),
                Value::Table(rule) => agents_rule(rule),
                _ => None,
            };
            if read.is_none() {
                self.problems.refuse(
                    &field(at, "agents"),
                    "must be an array of tables, one per agent, or a table holding `rule`, a non-empty string, and, where given, `pattern`, a string, and no other key",
                );
            }
            read
        });
        let join = params.get("join").and_then(|join| {
            let read = join.as_str().and_then(Join::from_spelling);
            if read.is_none() {
                let reason = match join.as_str() {
                    Some(text) => format!(
                        "`{text}` is not all, any or count:<n>, n a whole number of at least 1 with no leading zero"
                    ),
                    None => "must be all, any or count:<n> written as a string".to_owned(),
                };
                self.problems.refuse(&field(at, "join"), reason);
            }
            read
        });
        let on_fail = match params.get("on_fail") {
            None => None,
            Some(Value::String(target)) if !target.is_empty() => {
                targets.on_fail.push((field(at, "on_fail"), target.clone()));
                Some(target.clone())
            }
            Some(_) => {
                self.problems.refuse(
                    &field(at, "on_fail"),
                    "must be the name of a state of its region",
                );
                None
            }
        };
        let max_send_backs = match params.get("max_send_backs") {
            None => None,
            Some(Value::Integer(times)) if *times >= 0 => Some(times.unsigned_abs()),
            Some(_) => {
                self.problems.refuse(
                    &field(at, "max_send_backs"),
                    "must be an integer of at least 0",
                );
                None
            }
        };
        let deliverables = params.get("deliverables").and_then(|deliverables| {
            let read = match deliverables
                .as_array()
                .and_then(|items| items.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
            {
                None => Err("must be an array of strings".to_owned()),
                Some(spellings) => spellings
                    .into_iter()
                    .map(Deliverable::from_spelling)
                    .collect::<Result<Vec<_>, _>>(),
            };
            read.map_err(|reason| {
                self.problems.refuse(&field(at, "deliverables"), reason);
            })
            .ok()
        });
        let repository_rules = flag(params, "repository_rules", at, self.problems);
        // Beside a retired key, or a policy refused, the end is judged no
        // further.
        if let (false, Some(policy)) = (retired, policy) {
            let refused = params.contains_key("agents") && agents.is_none()
                || params.contains_key("deliverables") && deliverables.is_none()
                || params.contains_key("repository_rules") && repository_rules.is_none();
            let delivers = deliverables.as_deref().unwrap_or_default();
            match policy {
                Policy::Auto => self.auto_end(params, delivers, refused, at),
                Policy::Manual => self.manual_end(params, agents.as_ref(), at),
            }
        }
        Params {
            agents,
            join,
            on_fail,
            max_send_backs,
            policy: policy.unwrap_or_default(),
            deliverables,
            repository_rules: repository_rules.unwrap_or(false),
        }
    }

    /// The end of a state whose `params` at `at` are `auto`: it delivers no
    /// claims, and where it runs an agent's stage it delivers something,
    /// which is not judged where `refused` says that one of the fields that
    /// tell it was refused
    /// (a-stages-end-takes-the-policy-auto-or-manual).
    fn auto_end(&mut self, params: &Table, delivers: &[Deliverable], refused: bool, at: &str) {
        let runs_an_agent = AGENT_PARAMS.iter().any(|name| params.contains_key(*name));
        if delivers.contains(&Deliverable::Claims) {
            self.problems.refuse(&field(at, "policy"), AUTO_WITH_CLAIMS);
        } else if delivers.is_empty() && runs_an_agent && !refused {
            self.problems
                .refuse(&field(at, "deliverables"), AUTO_WITH_NO_DELIVERABLE);
        }
    }

    /// The end of a state whose `params` at `at` are `manual`: it has one
    /// agent, which a rule may not promise, and does not repeat. Its
    /// `repeat` is no parameter the format names, so it is refused by its
    /// presence (a-stages-end-takes-the-policy-auto-or-manual).
    fn manual_end(&mut self, params: &Table, agents: Option<&ParamAgents>, at: &str) {
        let here = field(at, "agents");
        match agents {
            Some(ParamAgents::Entries(entries)) if entries.len() > 1 => {
                self.problems
                    .refuse(&here, manual_with_agents(entries.len()));
            }
            Some(ParamAgents::Rule { .. }) => self.problems.refuse(&here, MANUAL_WITH_AGENTS_RULE),
            _ => {}
        }
        if params.contains_key("repeat") {
            self.problems.refuse(&field(at, "repeat"), MANUAL_REPEATS);
        }
    }

    /// A state's `transitions`, in priority order as written, each `to`
    /// gathered in `targets`; none when left out.
    fn transitions(&mut self, state: &Table, at: &str, targets: &mut Targets) -> Vec<Transition> {
        let here = field(at, "transitions");
        match state.get("transitions") {
            None => Vec::new(),
            Some(Value::Array(items)) => {
                let mut read = Vec::with_capacity(items.len());
                for (n, item) in items.iter().enumerate() {
                    let at = format!("{here}[{n}]");
                    match item {
                        Value::Table(transition) => {
                            read.push(self.transition(transition, &at, targets));
                        }
                        _ => self.problems.refuse(
                            &at,
                            "must be a table holding its guard and the state it goes to",
                        ),
                    }
                }
                read
            }
            Some(_) => {
                self.problems
                    .refuse(&here, "must be an array of transitions, in priority order");
                Vec::new()
            }
        }
    }

    /// A transition at `at`: its guard, `when`, and the state of its region
    /// it goes to, `to`, which `targets` gathers to be checked once the
    /// region's states are read
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    fn transition(&mut self, transition: &Table, at: &str, targets: &mut Targets) -> Transition {
        let when = match transition.get("when") {
            None => {
                self.problems.refuse(
                    &field(at, "when"),
                    "is missing, and a transition has a guard",
                );
                Guard::Always(false)
            }
            Some(guard) => read_guard(guard, &field(at, "when"), self.problems),
        };
        let to = match transition.get("to") {
            None => {
                self.problems.refuse(
                    &field(at, "to"),
                    "is missing, and a transition names the state it goes to",
                );
                String::new()
            }
            Some(Value::String(to)) if !to.is_empty() => {
                targets.to.push((field(at, "to"), to.clone()));
                to.clone()
            }
            Some(_) => {
                self.problems.refuse(
                    &field(at, "to"),
                    "must be a non-empty string naming a state of its region",
                );
                String::new()
            }
        };
        let effects = self.effects(transition, "effects", at);
        let bump = self.name(transition, "bump", at);
        let enter = self.enter(transition, at);
        Transition {
            when,
            to,
            effects,
            bump,
            enter,
            sections: unnamed(transition, &TRANSITION_FIELDS),
        }
    }

    /// The effects under `name`, a state's `entry` or `exit` or a
    /// transition's `effects`, in the order written; none when left
    /// out.
    fn effects(&mut self, table: &Table, name: &str, at: &str) -> Vec<Effect> {
        let here = field(at, name);
        match table.get(name) {
            None => Vec::new(),
            Some(Value::Array(items)) => {
                let mut read = Vec::with_capacity(items.len());
                for (n, item) in items.iter().enumerate() {
                    let at = format!("{here}[{n}]");
                    match item {
                        Value::Table(effect) => read.push(self.effect(effect, &at)),
                        _ => self.problems.refuse(
                            &at,
                            "must be a table holding its atom, `do`, and its `args`",
                        ),
                    }
                }
                read
            }
            Some(_) => {
                self.problems.refuse(&here, "must be an array of effects");
                Vec::new()
            }
        }
    }

    /// An effect at `at`: its atom, `do`, a non-empty string it must hold,
    /// and its `args`, a table, empty when left out.
    fn effect(&mut self, effect: &Table, at: &str) -> Effect {
        let atom = self.required(effect, "do", at, "is missing, and an effect names its atom");
        let args = match effect.get("args") {
            None => Table::new(),
            Some(Value::Table(args)) => args.clone(),
            Some(_) => {
                self.problems
                    .refuse(&field(at, "args"), "must be a table of its arguments");
                Table::new()
            }
        };
        Effect {
            atom,
            args,
            sections: unnamed(effect, &EFFECT_FIELDS),
        }
    }

    /// A state's `decision`: its `kind`, a non-empty string it must hold,
    /// and its `answers` and `shows`, arrays of strings, each empty when
    /// left out; `None` when left out.
    fn decision(&mut self, state: &Table, at: &str) -> Option<Decision> {
        let here = field(at, "decision");
        let Value::Table(decision) = state.get("decision")? else {
            self.problems.refuse(
                &here,
                "must be a table holding its kind, its answers and what it shows",
            );
            return None;
        };
        let kind = self.required(
            decision,
            "kind",
            &here,
            "is missing, and a decision names its kind",
        );
        let answers = strings(decision, "answers", &here, self.problems);
        let shows = strings(decision, "shows", &here, self.problems);
        Some(Decision {
            kind,
            answers,
            shows,
            sections: unnamed(decision, &DECISION_FIELDS),
        })
    }

    /// A name a table must hold, a non-empty string, refused with
    /// `missing` where it is left out.
    fn required(&mut self, table: &Table, name: &str, at: &str, missing: &str) -> String {
        match table.get(name) {
            Some(Value::String(text)) if !text.is_empty() => text.clone(),
            None => {
                self.problems.refuse(&field(at, name), missing);
                String::new()
            }
            Some(_) => {
                self.problems
                    .refuse(&field(at, name), "must be a non-empty string");
                String::new()
            }
        }
    }

    /// A field holding a name as written, a non-empty string; `None` when
    /// left out.
    fn name(&mut self, table: &Table, name: &str, at: &str) -> Option<String> {
        match table.get(name)? {
            Value::String(text) if !text.is_empty() => Some(text.clone()),
            _ => {
                self.problems
                    .refuse(&field(at, name), "must be a non-empty string");
                None
            }
        }
    }

    /// An `enter`, a state's or a transition's: for each region of what the
    /// state runs, the state it enters, a non-empty string, as written; none
    /// when left out.
    fn enter(&mut self, table: &Table, at: &str) -> BTreeMap<String, String> {
        let here = field(at, "enter");
        let mut read = BTreeMap::new();
        match table.get("enter") {
            None => {}
            Some(Value::Table(enter)) => {
                for (region, state) in in_name_order(enter) {
                    match state {
                        Value::String(state) if !state.is_empty() => {
                            read.insert(region.clone(), state.clone());
                        }
                        _ => self.problems.refuse(
                            &field(&here, region),
                            "must be a non-empty string naming the state it enters",
                        ),
                    }
                }
            }
            Some(_) => self.problems.refuse(
                &here,
                "must be a table naming, for each region, the state it enters",
            ),
        }
        read
    }
}

/// Every name of a state of its region a region's states give, each with
/// the path of the field that gives it, checked once the region's states
/// are read (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
#[derive(Default)]
struct Targets {
    /// Each transition's `to`, in state order and then the order written.
    to: Vec<(String, String)>,
    /// Each state's `params.on_fail`, in state order.
    on_fail: Vec<(String, String)>,
}

/// A state's `params.agents` given as a rule: `rule`, a non-empty string,
/// and, where given, `pattern`, a string, and no other key.
fn agents_rule(table: &Table) -> Option<ParamAgents> {
    if table.keys().any(|key| key != "rule" && key != "pattern") {
        return None;
    }
    let rule = table
        .get("rule")?
        .as_str()
        .filter(|rule| !rule.is_empty())?;
    let pattern = match table.get("pattern") {
        None => None,
        Some(pattern) => Some(pattern.as_str()?.to_owned()),
    };
    Some(ParamAgents::Rule {
        rule: rule.to_owned(),
        pattern,
    })
}

/// A table's entries in name order, whatever order the table keeps, so
/// that a walk names its problems in one order.
pub(crate) fn in_name_order(table: &Table) -> Vec<(&String, &Value)> {
    let mut entries: Vec<_> = table.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    entries
}
