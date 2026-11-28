//! The command's tests of its own code, as units: each runs the command's
//! `run` in this process, and starts no process, no git and no network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod capture;
mod check;
mod common;
mod conform;
mod import;
mod names;
