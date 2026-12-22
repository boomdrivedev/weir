use std::collections::BTreeMap;
use std::time::Duration;

use toml::{Table, Value};

use crate::deliverable::{Deliverable, End};
use crate::fields::{boolean, field, flag, key, names, unnamed};
use crate::identity::Identity;
use crate::name::{fault, not_a_kinds_name, NAME};
use crate::quiet;
use crate::refusal::{not_toml, Problems, Refusal};
use crate::repeat::Repeat;
use crate::statechart::{read_statechart_kind, StatechartKind, STAGES_AND_REGIONS};

/// The fields of a kind the format names; every other key is a section.
const KIND_FIELDS: [&str; 9] = [
    "version",
    "branch",
    "starts_unready",
    "lands",
    "agents",
    "stages",
    "landing_fix",
    "max_landing_fixes",
    "change_reader",
];

/// The fields of a kind's table that declare a kind: a table holding
/// `agents` and none of these gives settings and declares no kind
/// (a-kinds-agents-tables-are-returned-as-written). An elaboration kind's
/// section is the format's own, and a landing fix, its bound and a change
/// reader are fields the format names on a kind
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats,
/// a-kind-names-its-change-reader-by-the-plugin-that-gives-it).
const DECLARING_FIELDS: [&str; 9] = [
    "version",
    "branch",
    "starts_unready",
    "lands",
    "stages",
    "landing_fix",
    "max_landing_fixes",
    "change_reader",
    "elaboration",
];

/// The fields of a stage the format names; every other key is a section.
const STAGE_FIELDS: [&str; 14] = [
    "name",
    "prompt",
    "standing",
    "deliverables",
    "conversation",
    "agents",
    "makes",
    "proposes",
    "wait",
    "quiet",
    "on_fail",
    "max_send_backs",
    "repeat",
    "hibernate",
];

/// A declaration read: every kind it declares, simple and statechart, the
/// settings it gives kinds it does not declare, and every section beside
/// them (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    /// Every simple kind under the `kinds` table, by name, in name order;
    /// none when there is no `kinds` table.
    pub kinds: BTreeMap<String, Kind>,
    /// Every statechart kind under the `kinds` table, a table holding
    /// `regions` and no `stages`, by name, in name order; none when there
    /// is none (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    /// A name is under one of `kinds` and `statecharts` at most.
    pub statecharts: BTreeMap<String, StatechartKind>,
    /// Every `[kinds.<kind>]` table that holds `agents` and nothing that
    /// declares a kind, by name, in name order: settings given to a kind of
    /// that name declared elsewhere, never a kind with no stage
    /// (a-kinds-agents-tables-are-returned-as-written). Whether a stage
    /// they name exists, and which declaration they join, are the reader's
    /// to say (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub settings: BTreeMap<String, KindSettings>,
    /// Every top-level key but `kinds`, unread and as written
    /// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
    pub sections: Table,
}

/// A kind: its version and its stages in order, with how its places are
/// run.
#[derive(Debug, Clone, PartialEq)]
pub struct Kind {
    /// The kind's name, its key under `kinds`, a name
    /// (a-kinds-identity-is-its-source-name-and-version).
    pub name: String,
    /// Its version, at least 1; 1 when left out
    /// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    pub version: u64,
    /// The prefix of its places' branches; the kind's name when left
    /// out.
    pub branch: String,
    /// Whether its first stage starts in a place that could not be made
    /// ready; false when left out.
    pub starts_unready: bool,
    /// Whether its work is submitted after the last stage; false when left
    /// out.
    pub lands: bool,
    /// Its `agents` table: settings for every stage's agents and for the
    /// stages it names, which a stage's own `agents` come before; empty
    /// when left out (a-kinds-agents-tables-are-returned-as-written).
    pub agents: KindAgents,
    /// Its stages in the order written: at least one, or none where the
    /// kind lands, declared as `stages = []`, and then it runs no agent
    /// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    pub stages: Vec<Stage>,
    /// Its landing fix, the kind a place runs when the merge queue sends
    /// its branch back, named by that kind's identity with its version and
    /// returned as written; `None` when left out, since the format gives no
    /// default
    /// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
    /// Only a kind that lands with no stages names it. Which kind the
    /// identity resolves to, and what that kind holds, are the reader's
    /// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub landing_fix: Option<Identity>,
    /// How many landing fixes it runs before its place waits on its caller,
    /// at least 0; `None` when left out, its meaning then its reader's
    /// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
    /// Only a kind that lands with no stages names it, and it reads with or
    /// without `landing_fix`.
    pub max_landing_fixes: Option<u64>,
    /// Its change reader, named by the plugin that gives it, a name as
    /// [`check_name`](crate::check_name) checks one, returned as written;
    /// `None` when left out, since the format gives no default and a kind
    /// that names none reads no change
    /// (a-kind-names-its-change-reader-by-the-plugin-that-gives-it). Any
    /// kind may name it, whatever its stages and whether or not it lands.
    /// Finding the plugin is the reader's
    /// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub change_reader: Option<String>,
    /// Every key of the kind the format does not name, unread and as
    /// written, an elaboration kind's `elaboration` section among them
    /// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
    pub sections: Table,
}

/// A stage of a kind.
#[derive(Debug, Clone, PartialEq)]
pub struct Stage {
    /// Its name, unique in its kind
    /// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    pub name: String,
    /// Its prompt as written; resolving it against the declaration's file
    /// is the reader's
    /// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub prompt: String,
    /// The path of its standing instructions as written; `None` when left
    /// out. Resolving it is the reader's, as a prompt's is, and how the
    /// text is sent is its own
    /// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub standing: Option<String>,
    /// Its one deliverable, or that it is a conversation.
    pub end: End,
    /// Its agents, each a table of its settings as written, since an
    /// agent's settings are its runner's; none when left out
    /// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub agents: Vec<Table>,
    /// What it makes besides its deliverable, each by its name as written,
    /// in the order written; none when left out.
    pub makes: Vec<String>,
    /// The kinds of claims it proposes, each by its name as written, in the
    /// order written; none when left out or declared empty
    /// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    /// Which kinds of claims there are, and what a stage that proposes
    /// does, are its reader's
    /// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub proposes: Vec<String>,
    /// Whether it waits on its caller's word; false when left out.
    pub wait: bool,
    /// How long its agent may be quiet before the stage is stuck, one whole
    /// number of seconds, minutes or hours; `None` when left out, since the
    /// format gives no default and what it means left out is its reader's
    /// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    pub quiet: Option<Duration>,
    /// The stage of its kind a failed submission sends a place back to;
    /// `None` when left out, its meaning then its reader's
    /// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    pub on_fail: Option<String>,
    /// How many times a place may go back before it waits on its caller;
    /// `None` when left out, its meaning then its reader's
    /// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    pub max_send_backs: Option<u64>,
    /// Whether it repeats, worked one group of its change's tasks at a
    /// time; `None` when left out. Only a stage whose deliverable is tasks
    /// ticked repeats
    /// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field);
    /// how a reader works a repetition is its own
    /// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub repeat: Option<Repeat>,
    /// Whether it hibernates, its agent let go once idle and its session
    /// resumed later, as written; `None` when left out, since the format
    /// gives no default
    /// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    /// Any stage may declare it, and what hibernating means, and what a
    /// stage that leaves it out does, are its reader's
    /// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    pub hibernate: Option<bool>,
    /// Every key of the stage the format does not name, unread and as
    /// written
    /// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
    pub sections: Table,
}

/// A kind's `agents` table: settings for its agents as written, since an
/// agent's settings are its runner's
/// (a-kinds-agents-tables-are-returned-as-written). Its fields, such as
/// `program`, `model`, `instructions` and `env`, are returned unread; the
/// format checks only that the table and each stage's are tables.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KindAgents {
    /// The settings for every stage's agents: every key of the table but
    /// `stages`, as written; empty when there are none.
    pub every_stage: Table,
    /// The settings for one stage's agents, by the stage's name, from each
    /// `agents.stages.<stage>` table, as written; none when left out.
    pub stages: BTreeMap<String, Table>,
}

impl KindAgents {
    /// Whether the table gives no setting, for every stage or for any.
    pub fn is_empty(&self) -> bool {
        self.every_stage.is_empty() && self.stages.is_empty()
    }
}

/// Settings a declaration gives a kind it does not declare: a
/// `[kinds.<kind>]` table holding `agents` and nothing that declares a kind
/// (a-kinds-agents-tables-are-returned-as-written).
#[derive(Debug, Clone, PartialEq)]
pub struct KindSettings {
    /// The name of the kind the settings are given to, its key under
    /// `kinds`, a name (a-kinds-identity-is-its-source-name-and-version).
    pub name: String,
    /// The settings for its agents, for every stage and for the stages
    /// named.
    pub agents: KindAgents,
    /// Every other key of the table, unread and as written
    /// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
    pub sections: Table,
}

/// `read-kinds`: every kind a declaration's text declares, each with its
/// stages and its sections, or the declaration refused whole, naming every
/// field that fails it
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
///
/// A kind declares its stages: one or more, or none as `stages = []` where
/// it lands. A kind's table that declares a kind and leaves `stages` out is
/// refused naming its `stages`, whether it lands or not, and so is
/// `stages = []` on a kind that does not land; a table that holds `agents`
/// and nothing else the format names gives settings and is never refused
/// for its stages
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field,
/// a-kinds-agents-tables-are-returned-as-written).
///
/// A kind that lands with no stages may name its landing fix,
/// `landing_fix`, by the kind's identity with its version, and how many
/// landing fixes it runs, `max_landing_fixes`, either without the other
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats). A
/// `landing_fix` that is not a string holding an identity with its version,
/// a bare name among them, or a `max_landing_fixes` that is not an integer
/// of at least 0, is refused naming the field, and so is either on a kind
/// whose stages read as one or more, whether it lands or not, named after
/// the stages' own problems; where the kind's `stages` is refused, neither
/// is judged against them
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
///
/// Any kind may name its change reader, `change_reader`, by the plugin that
/// gives it: a string of one or more ASCII letters, digits, `_` and `-`,
/// returned as written, and none returned as none, a kind that reads no
/// change. Any other value is refused naming the field, after the kind's
/// other fields. Which plugin the name resolves to, and whether a host
/// holds one, are the reader's
/// (a-kind-names-its-change-reader-by-the-plugin-that-gives-it,
/// weir-resolves-no-kind-name-and-checks-no-agent-setting).
///
/// A table holding `regions` is a statechart kind, returned in the
/// declaration's `statecharts`: its statechart read into the engine's
/// types, the kind's name and version its own, and checked whole with the
/// simple kinds, every failing field of either refused in one refusal; a
/// table holding both `stages` and `regions` is refused naming its
/// `regions`, and nothing else of it is read
/// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
///
/// A table or field the format does not name is returned unread and never
/// fails the read. The same text always gives the same result, and nothing
/// is read but the text
/// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
pub fn read_kinds(text: &str) -> Result<Declaration, Refusal> {
    let root: Table = text.parse().map_err(|error| not_toml(text, &error))?;
    let mut problems = Problems::default();
    let mut kinds = BTreeMap::new();
    let mut statecharts = BTreeMap::new();
    let mut settings = BTreeMap::new();
    match root.get("kinds") {
        None => {}
        Some(Value::Table(table)) => {
            for (name, kind) in table {
                let at = format!("kinds.{}", key(name));
                // Every kind read has an identity, so a key that is no name
                // is refused once and nothing under it is read
                // (a-kinds-identity-is-its-source-name-and-version).
                if let Some(reason) = not_a_kinds_name(name) {
                    problems.refuse(&at, reason);
                    continue;
                }
                match kind {
                    // A kind's table says its format by what it holds:
                    // regions for a statechart kind, and never both regions
                    // and stages
                    // (a-statechart-kind-is-read-by-read-kinds-and-checked-whole);
                    // a table holding `agents` and `regions` declares a
                    // kind (a-kinds-agents-tables-are-returned-as-written).
                    Value::Table(kind) if kind.contains_key("regions") => {
                        if kind.contains_key("stages") {
                            problems.refuse(&field(&at, "regions"), STAGES_AND_REGIONS);
                        } else {
                            statecharts.insert(
                                name.clone(),
                                read_statechart_kind(name, kind, &at, &mut problems),
                            );
                        }
                    }
                    Value::Table(kind) if gives_settings(kind) => {
                        settings.insert(
                            name.clone(),
                            KindSettings {
                                name: name.clone(),
                                agents: read_agents(kind, &at, &mut problems),
                                sections: unnamed(kind, &["agents"]),
                            },
                        );
                    }
                    Value::Table(kind) => {
                        kinds.insert(name.clone(), read_kind(name, kind, &at, &mut problems));
                    }
                    _ => problems.refuse(&at, "must be a table"),
                }
            }
        }
        Some(_) => problems.refuse("kinds", "must be a table of kinds"),
    }
    problems.finish(Declaration {
        kinds,
        statecharts,
        settings,
        sections: unnamed(&root, &["kinds"]),
    })
}

/// Whether a kind's table gives settings and declares no kind: it holds
/// `agents` and nothing that declares a kind
/// (a-kinds-agents-tables-are-returned-as-written).
fn gives_settings(kind: &Table) -> bool {
    kind.contains_key("agents") && !DECLARING_FIELDS.iter().any(|f| kind.contains_key(*f))
}

/// A kind's `agents` table, for every stage and for the stages it names;
/// empty when left out. A table of the wrong shape is refused naming the
/// field, and the settings inside are returned as written
/// (a-kinds-agents-tables-are-returned-as-written).
fn read_agents(kind: &Table, at: &str, problems: &mut Problems) -> KindAgents {
    let here = field(at, "agents");
    let table = match kind.get("agents") {
        None => return KindAgents::default(),
        Some(Value::Table(table)) => table,
        Some(_) => {
            problems.refuse(
                &here,
                "must be a table of settings for every stage's agents",
            );
            return KindAgents::default();
        }
    };
    let mut stages = BTreeMap::new();
    match table.get("stages") {
        None => {}
        Some(Value::Table(named)) => {
            for (stage, settings) in named {
                match settings {
                    Value::Table(settings) => {
                        stages.insert(stage.clone(), settings.clone());
                    }
                    _ => problems.refuse(
                        &field(&field(&here, "stages"), stage),
                        "must be a table of settings for that stage's agents",
                    ),
                }
            }
        }
        Some(_) => problems.refuse(
            &field(&here, "stages"),
            "must be a table of stages, each a table of its agents' settings",
        ),
    }
    KindAgents {
        every_stage: unnamed(table, &["stages"]),
        stages,
    }
}

fn read_kind(name: &str, kind: &Table, at: &str, problems: &mut Problems) -> Kind {
    let version = read_version(kind, at, problems);
    let branch = read_branch(name, kind, at, problems);
    let starts_unready = boolean(kind, "starts_unready", at, problems);
    let before = problems.len();
    let lands = boolean(kind, "lands", at, problems);
    let lands_read = (problems.len() == before).then_some(lands);
    let agents = read_agents(kind, at, problems);
    let stages = read_stages(kind, lands_read, at, problems);
    // `landing_fix` and `max_landing_fixes` are judged against stages read
    // as one or more: where `stages` is refused, it is named once and
    // neither is judged against it
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
    let with_stages = !stages.is_empty();
    let landing_fix = read_landing_fix(
        kind,
        with_stages.then_some(LANDING_FIX_WITH_STAGES),
        at,
        problems,
    );
    let max_landing_fixes = read_max_landing_fixes(
        kind,
        with_stages.then_some(MAX_LANDING_FIXES_WITH_STAGES),
        at,
        problems,
    );
    let change_reader = read_change_reader(kind, at, problems);
    Kind {
        name: name.to_owned(),
        version,
        branch,
        starts_unready,
        lands,
        agents,
        stages,
        landing_fix,
        max_landing_fixes,
        change_reader,
        sections: unnamed(kind, &KIND_FIELDS),
    }
}

/// A kind's `version`: an integer of at least 1, 1 when left out
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
pub(crate) fn read_version(kind: &Table, at: &str, problems: &mut Problems) -> u64 {
    match kind.get("version") {
        None => 1,
        Some(Value::Integer(version)) if *version >= 1 => version.unsigned_abs(),
        Some(_) => {
            problems.refuse(&field(at, "version"), "must be an integer of at least 1");
            1
        }
    }
}

/// A kind's `branch`: a non-empty string, the kind's name when left
/// out.
pub(crate) fn read_branch(name: &str, kind: &Table, at: &str, problems: &mut Problems) -> String {
    match kind.get("branch") {
        None => name.to_owned(),
        Some(Value::String(branch)) if !branch.is_empty() => branch.clone(),
        Some(_) => {
            problems.refuse(&field(at, "branch"), "must be a non-empty string");
            name.to_owned()
        }
    }
}

/// Why a simple kind whose stages read as one or more names no landing fix
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
const LANDING_FIX_WITH_STAGES: &str = "is on a kind with stages, and only a kind that lands with no stages names its landing fix; a kind with stages names where a failed submission sends its place back by a stage's `on_fail`";

/// Why a simple kind whose stages read as one or more names no bound on its
/// landing fixes
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
const MAX_LANDING_FIXES_WITH_STAGES: &str = "is on a kind with stages, and only a kind that lands with no stages names how many landing fixes it runs; a kind with stages bounds its send-backs by a stage's `max_send_backs`";

/// A kind's `landing_fix`, the kind a place runs when the merge queue sends
/// its branch back: an identity with its version,
/// `<source>/<name>@<version>`, returned as written; `None` when left out
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats). A
/// value that is not a string, or a string that is no identity with its
/// version, a bare name among them, is refused naming the field with why,
/// and so is an identity on a kind that may not name one, refused with
/// `misplaced`, its reason
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field);
/// which kind it names is the reader's
/// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
pub(crate) fn read_landing_fix(
    kind: &Table,
    misplaced: Option<&str>,
    at: &str,
    problems: &mut Problems,
) -> Option<Identity> {
    let here = field(at, "landing_fix");
    match kind.get("landing_fix")? {
        Value::String(text) => match (text.parse(), misplaced) {
            (Ok(_), Some(misplaced)) => {
                problems.refuse(&here, misplaced);
                None
            }
            (Ok(landing_fix), None) => Some(landing_fix),
            (Err(refusal), _) => {
                problems.refuse(&here, refusal.to_string());
                None
            }
        },
        _ => {
            problems.refuse(
                &here,
                "must be a kind's identity with its version written as a string, such as \"acme/fix@1\"",
            );
            None
        }
    }
}

/// A kind's `max_landing_fixes`, how many landing fixes it runs: an integer
/// of at least 0; `None` when left out, its meaning then its reader's
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
/// Any other value is refused naming the field, and so is a count on a kind
/// that may not name one, refused with `misplaced`, its reason
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
pub(crate) fn read_max_landing_fixes(
    kind: &Table,
    misplaced: Option<&str>,
    at: &str,
    problems: &mut Problems,
) -> Option<u64> {
    let here = field(at, "max_landing_fixes");
    match (kind.get("max_landing_fixes")?, misplaced) {
        (Value::Integer(times), Some(misplaced)) if *times >= 0 => {
            problems.refuse(&here, misplaced);
            None
        }
        (Value::Integer(times), None) if *times >= 0 => Some(times.unsigned_abs()),
        _ => {
            problems.refuse(&here, "must be an integer of at least 0");
            None
        }
    }
}

/// A kind's `change_reader`, the plugin that gives its change reader, by
/// the plugin's name: one or more ASCII letters, digits, `_` and `-`, as a
/// source's name is, returned as written; `None` when left out, and the
/// kind then reads no change
/// (a-kind-names-its-change-reader-by-the-plugin-that-gives-it). A string
/// that is no such name, a path or a name with a version among them, and a
/// value that is not a string are refused naming the field with why
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
/// Finding the plugin, and whether a host holds one, are the reader's
/// (weir-resolves-no-kind-name-and-checks-no-agent-setting).
pub(crate) fn read_change_reader(
    kind: &Table,
    at: &str,
    problems: &mut Problems,
) -> Option<String> {
    let reason = match kind.get("change_reader")? {
        Value::String(plugin) => match fault(plugin) {
            None => return Some(plugin.clone()),
            Some(fault) => format!("{fault}, and a plugin's name is {NAME}"),
        },
        _ => "must be a plugin's name written as a string, such as \"openspec\"".to_owned(),
    };
    problems.refuse(&field(at, "change_reader"), reason);
    None
}

/// A kind's stages, in the order written: one or more, or none declared as
/// `stages = []` on a kind that lands
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
/// `lands` is what the kind's `lands` read as, false when left out, or
/// `None` where the read refused it.
///
/// `stages` left out is refused naming it, whatever the kind's `lands`,
/// since a kind declares its stages, none among them
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field); a
/// table that gives settings is no kind and never reaches here
/// (a-kinds-agents-tables-are-returned-as-written). `stages = []` is
/// refused naming it on a kind that does not land. Beside a `lands` the
/// read refused, `lands` is named once, by its own field, and `stages = []`
/// is judged against no `lands` and not refused.
fn read_stages(kind: &Table, lands: Option<bool>, at: &str, problems: &mut Problems) -> Vec<Stage> {
    let here = field(at, "stages");
    let tables = match kind.get("stages") {
        None => {
            problems.refuse(
                &here,
                "is missing, and a kind declares its stages: one or more, or none as `stages = []` where it lands",
            );
            return Vec::new();
        }
        Some(Value::Array(items)) if items.is_empty() => {
            if lands == Some(false) {
                problems.refuse(
                    &here,
                    "is empty, and a kind that does not land has at least one stage",
                );
            }
            return Vec::new();
        }
        Some(Value::Array(items)) => items
            .iter()
            .map(Value::as_table)
            .collect::<Option<Vec<_>>>(),
        Some(_) => None,
    };
    let Some(tables) = tables else {
        problems.refuse(&here, "must be an array of tables, one per stage");
        return Vec::new();
    };

    // A send-back names the stage, which a name two stages share does not
    // do
    // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field):
    // the second use of a name is refused.
    let mut stages: Vec<Stage> = Vec::with_capacity(tables.len());
    for (n, table) in tables.into_iter().enumerate() {
        let at = format!("{here}[{n}]");
        let stage = read_stage(table, &at, problems);
        if let Some(first) = stages
            .iter()
            .position(|s| !stage.name.is_empty() && s.name == stage.name)
        {
            problems.refuse(
                &field(&at, "name"),
                format!("`{}` is the name of stages[{first}] too", stage.name),
            );
        }
        stages.push(stage);
    }
    for (n, stage) in stages.iter().enumerate() {
        if let Some(target) = &stage.on_fail {
            if target.is_empty() || !stages.iter().any(|s| &s.name == target) {
                problems.refuse(
                    &field(&format!("{here}[{n}]"), "on_fail"),
                    format!("`{target}` names no stage of this kind"),
                );
            }
        }
    }
    stages
}

fn read_stage(stage: &Table, at: &str, problems: &mut Problems) -> Stage {
    let name = required(stage, "name", at, problems);
    let prompt = required(stage, "prompt", at, problems);
    let standing = match stage.get("standing") {
        None => None,
        Some(Value::String(path)) if !path.is_empty() => Some(path.clone()),
        Some(_) => {
            problems.refuse(&field(at, "standing"), "must be a non-empty string");
            None
        }
    };
    let before = problems.len();
    let end = read_end(stage, at, problems);
    let end_read = problems.len() == before;
    let agents = match stage.get("agents") {
        None => Some(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| item.as_table().cloned())
            .collect::<Option<Vec<_>>>(),
        Some(_) => None,
    }
    .unwrap_or_else(|| {
        problems.refuse(
            &field(at, "agents"),
            "must be an array of tables, one per agent",
        );
        Vec::new()
    });
    let makes = names(
        stage,
        "makes",
        at,
        problems,
        "names a thing by an empty string, and each thing it makes has a name",
    );
    let proposes = names(
        stage,
        "proposes",
        at,
        problems,
        "names a kind of claim by an empty string, and each kind of claim it proposes has a name",
    );
    let wait = boolean(stage, "wait", at, problems);
    let quiet = match stage.get("quiet") {
        None => None,
        Some(Value::String(text)) => {
            let quiet = quiet::parse(text);
            if quiet.is_none() {
                problems.refuse(
                    &field(at, "quiet"),
                    format!("`{text}` is not one whole number followed by s, m or h, such as 45m"),
                );
            }
            quiet
        }
        Some(_) => {
            problems.refuse(
                &field(at, "quiet"),
                "must be a duration written as a string, such as \"45m\"",
            );
            None
        }
    };
    let on_fail = match stage.get("on_fail") {
        None => None,
        Some(Value::String(target)) => Some(target.clone()),
        Some(_) => {
            problems.refuse(
                &field(at, "on_fail"),
                "must be the name of a stage of this kind",
            );
            None
        }
    };
    let max_send_backs = match stage.get("max_send_backs") {
        None => None,
        Some(Value::Integer(times)) if *times >= 0 => Some(times.unsigned_abs()),
        Some(_) => {
            problems.refuse(
                &field(at, "max_send_backs"),
                "must be an integer of at least 0",
            );
            None
        }
    };
    let repeat = read_repeat(stage, &end, end_read, at, problems);
    // Read last, so a stage's refusals name its `hibernate` after every
    // other field, and judged against no other field of the stage
    // (weir-resolves-no-kind-name-and-checks-no-agent-setting).
    let hibernate = flag(stage, "hibernate", at, problems);
    Stage {
        name,
        prompt,
        standing,
        end,
        agents,
        makes,
        proposes,
        wait,
        quiet,
        on_fail,
        max_send_backs,
        repeat,
        hibernate,
        sections: unnamed(stage, &STAGE_FIELDS),
    }
}

/// A stage's `repeat`: none when left out, and refused naming the field
/// when it is not `per-task-group` or the stage's end is not tasks ticked
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field). An
/// end the read already refused is named once, by its own field, and the
/// `repeat` is judged against no end.
fn read_repeat(
    stage: &Table,
    end: &End,
    end_read: bool,
    at: &str,
    problems: &mut Problems,
) -> Option<Repeat> {
    let here = field(at, "repeat");
    let repeat = match stage.get("repeat") {
        None => return None,
        Some(Value::String(spelling)) => match Repeat::from_spelling(spelling) {
            Some(repeat) => repeat,
            None => {
                problems.refuse(
                    &here,
                    format!("`{spelling}` is not per-task-group, the one way a stage repeats"),
                );
                return None;
            }
        },
        Some(_) => {
            problems.refuse(&here, "must be the string \"per-task-group\"");
            return None;
        }
    };
    if !end_read {
        return None;
    }
    let delivers = match end {
        End::Deliverable(Deliverable::Tasks) => return Some(repeat),
        End::Deliverable(deliverable) => format!("delivers {deliverable}"),
        End::Conversation => "is a conversation".to_owned(),
    };
    problems.refuse(
        &here,
        format!(
            "is on a stage that {delivers}, and only a stage that delivers tasks repeats per task group"
        ),
    );
    None
}

/// A stage's name or prompt: a non-empty string it must hold
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
fn required(stage: &Table, name: &str, at: &str, problems: &mut Problems) -> String {
    match stage.get(name) {
        Some(Value::String(text)) if !text.is_empty() => text.clone(),
        None => {
            problems.refuse(
                &field(at, name),
                format!("is missing, and every stage has a {name}"),
            );
            String::new()
        }
        Some(_) => {
            problems.refuse(&field(at, name), "must be a non-empty string");
            String::new()
        }
    }
}

/// A stage's end: exactly one deliverable, or a conversation with
/// none.
fn read_end(stage: &Table, at: &str, problems: &mut Problems) -> End {
    let here = field(at, "deliverables");
    let conversation = match stage.get("conversation") {
        None => Some(false),
        Some(Value::Boolean(flag)) => Some(*flag),
        Some(_) => {
            problems.refuse(&field(at, "conversation"), "must be true or false");
            None
        }
    };
    match (conversation, stage.get("deliverables")) {
        (Some(true), Some(_)) => {
            problems.refuse(&here, "is declared on a conversation, which has none");
            End::Conversation
        }
        (Some(true), None) => End::Conversation,
        (Some(false), None) => {
            problems.refuse(
                &here,
                "is missing, and a stage that is not a conversation has exactly one deliverable",
            );
            End::Conversation
        }
        (_, Some(deliverables)) => read_deliverables(deliverables, &here, problems),
        // The conversation flag is refused already, and with it the end.
        (None, None) => End::Conversation,
    }
}

fn read_deliverables(deliverables: &Value, here: &str, problems: &mut Problems) -> End {
    let spellings = deliverables
        .as_array()
        .and_then(|items| items.iter().map(Value::as_str).collect::<Option<Vec<_>>>());
    let reason = match spellings.as_deref() {
        None => "must be an array of strings".to_owned(),
        Some([spelling]) => match Deliverable::from_spelling(spelling) {
            Ok(deliverable) => return End::Deliverable(deliverable),
            Err(reason) => reason,
        },
        Some([]) => "is empty, and a stage that is not a conversation has exactly one deliverable"
            .to_owned(),
        Some(many) => format!(
            "names {} deliverables, and a stage has exactly one",
            many.len()
        ),
    };
    problems.refuse(here, reason);
    End::Conversation
}
