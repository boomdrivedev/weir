//! A statechart: its regions side by side, each with its initial state and
//! its states, each state with its transitions out.

use std::collections::BTreeMap;

use toml::Table;

use crate::{Decision, Effect, Guard};

/// A statechart kind's statechart: the kind's name and version, and its
/// regions side by side
/// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
#[derive(Debug, Clone, PartialEq)]
pub struct Statechart {
    /// The kind's name, its key under `kinds`, the statechart's own.
    pub name: String,
    /// The kind's `version`, at least 1, the statechart's own.
    pub version: u64,
    /// Its `regions`, one or more, side by side, by name in name order.
    pub regions: BTreeMap<String, Region>,
}

/// A region, `regions.<region>`: its initial state and its states
/// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    /// Its `initial`, the state it starts in, one of its own states.
    pub initial: String,
    /// Its `states`, one or more, by name in name order.
    pub states: BTreeMap<String, State>,
    /// Every key of the region the format does not name, unread and as
    /// written, `doc` and `note` among them.
    pub sections: Table,
}

/// A state, `states.<state>`.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    /// Its `final`, whether it is a final state; false when left out.
    pub is_final: bool,
    /// Its `decision`, asked while it is active; `None` when left out.
    pub decision: Option<Decision>,
    /// Its `entry`, the effects performed on entering it, in the order
    /// written; none when left out.
    pub entry: Vec<Effect>,
    /// Its `exit`, the effects performed on leaving it, in the order
    /// written; none when left out.
    pub exit: Vec<Effect>,
    /// Its `machine`, the template or statechart it runs, by name as
    /// written; `None` when left out. Which names there are, and what each
    /// means, are the reader's
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub machine: Option<String>,
    /// Its `params`, the parameters it gives what it runs, as written;
    /// `None` when left out.
    pub params: Option<Table>,
    /// Its `enter`, the state its entering moves each region of what it
    /// runs to, by region, as written; none when left out.
    pub enter: BTreeMap<String, String>,
    /// Its own `regions`, by name in name order; none when left out.
    pub regions: BTreeMap<String, Region>,
    /// Its `transitions` out, in priority order, as written; none when
    /// left out.
    pub transitions: Vec<Transition>,
    /// Every key of the state the format does not name, unread and as
    /// written, `doc` and `note` among them
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub sections: Table,
}

/// A transition out of a state.
#[derive(Debug, Clone, PartialEq)]
pub struct Transition {
    /// Its `when`, the guard that fires it.
    pub when: Guard,
    /// Its `to`, the state of its own region it goes to
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub to: String,
    /// Its `effects`, performed when it fires, in the order written; none
    /// when left out.
    pub effects: Vec<Effect>,
    /// Its `bump`, the counter it bumps when it fires, by name as written;
    /// `None` when left out.
    pub bump: Option<String>,
    /// Its `enter`, the state its target's entering moves each region of
    /// what the target runs to, by region, as written; none when left out.
    pub enter: BTreeMap<String, String>,
    /// Every key of the transition the format does not name, unread and as
    /// written, `doc` and `note` among them
    /// (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
    pub sections: Table,
}
