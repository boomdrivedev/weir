//! The crate's tests of its logic, as units: each starts no process, no
//! git and no network (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod boundary;
mod common;
mod decisions;
mod effects;
mod guards;
mod listing;
mod names;
mod refusals;
mod regions;
mod responses;
mod start;
mod templates;
mod tick;
