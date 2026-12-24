//! A guard: what must hold for a transition to fire, one of the forms the
//! kind format names.

use std::time::Duration;

use toml::Value;

/// A transition's `when`: a table of exactly one form the kind format
/// names (a-guard-holds-the-keys-of-its-form-alone).
#[derive(Debug, Clone, PartialEq)]
pub enum Guard {
    /// `{ all = [...] }`: every guard holds.
    All(Vec<Guard>),
    /// `{ any = [...] }`: one guard or more holds.
    Any(Vec<Guard>),
    /// `{ not = ... }`: the guard does not hold.
    Not(Box<Guard>),
    /// `{ ev = "<atom>", ... }`: an evidence, by the name its reader binds,
    /// put to one test (the-engines-tick-is-one-pure-function).
    Evidence {
        /// Its `ev`, the evidence's name as written; which names there are
        /// is the reader's (the-engines-tick-is-one-pure-function).
        ev: String,
        /// The one test it is put to.
        test: Test,
    },
    /// `{ response = "<answer>" }`: a response that answers a decision.
    Response(String),
    /// `{ final = "<state>" }`: a final state of a statechart its state
    /// runs, `<state>` or `<region>.<state>`, as written.
    Final(String),
    /// `{ region = { name, in } }`: a sibling region's state.
    Region {
        /// Its `name`, the region's, a dotted path where the region lies
        /// in a statechart a sibling runs.
        name: String,
        /// Its `in`, the states of which the region's one must be.
        within: Vec<String>,
    },
    /// `{ parent = { in } }`: its owner's state.
    Parent {
        /// Its `in`, the states of which the owner's one must be.
        within: Vec<String>,
    },
    /// `{ children = { kind, ... } }`: its children's states.
    Children {
        /// Its `kind`, the children's, by name as written.
        kind: String,
        /// The one test the children are put to.
        test: ChildrenTest,
    },
    /// `{ always = <bool> }`: always, as written.
    Always(bool),
}

/// An evidence's one test, the key beside its `ev`.
#[derive(Debug, Clone, PartialEq)]
pub enum Test {
    /// `is`: equal to the value.
    Is(Value),
    /// `in`: one of the values.
    In(Vec<Value>),
    /// `exists`: whether the evidence exists.
    Exists(bool),
    /// `gt`: greater than the value, by order.
    Gt(Value),
    /// `gte`: greater than or equal to the value, by order.
    Gte(Value),
    /// `lt`: less than the value, by order.
    Lt(Value),
    /// `lte`: less than or equal to the value, by order.
    Lte(Value),
    /// `older`: older than the duration, by age, written as a whole number
    /// and one unit, `s`, `m`, `h`, `d` or `w`.
    Older(Duration),
    /// `eq_ev`: equal to another evidence, by its name.
    EqEv(String),
    /// `ne_ev`: not equal to another evidence, by its name.
    NeEv(String),
    /// `gt_ev`: greater than another evidence, by its name.
    GtEv(String),
    /// `gte_ev`: greater than or equal to another evidence, by its name.
    GteEv(String),
    /// `lt_ev`: less than another evidence, by its name.
    LtEv(String),
}

/// A `children` guard's one test, the key beside its `kind`.
#[derive(Debug, Clone, PartialEq)]
pub enum ChildrenTest {
    /// `all`: every child is in one of the states.
    All(Vec<String>),
    /// `any`: a child or more is in one of the states.
    Any(Vec<String>),
    /// `none`: no child is in any of the states.
    None(Vec<String>),
    /// `count_gte`: at least that many children.
    CountGte(u64),
}
