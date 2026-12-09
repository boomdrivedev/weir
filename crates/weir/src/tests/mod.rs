//! The command's tests of its own code, as units: each runs the command's
//! `run` in this process, and starts no network. None starts a process
//! but the git of `weir schema check --released`'s tests, over
//! repositories made in temporary folders
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod capture;
mod check;
mod common;
mod conform;
mod import;
mod names;
mod schema;

/// The example host's bank, taken in so that its tests run with the
/// command's.
#[path = "../../examples/pack-host/bank.rs"]
mod pack_host_bank;
