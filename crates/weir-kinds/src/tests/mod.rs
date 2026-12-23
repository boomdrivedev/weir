//! The crate's tests of its logic, as units: each starts no process, no
//! git and no network (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod agents;
mod change_reader;
mod common;
mod elaboration;
mod hash;
mod identity;
mod lock;
mod names;
mod pack;
mod package;
mod package_dir;
mod read;
mod refuse;
mod repeat;
mod same;
mod statechart;
