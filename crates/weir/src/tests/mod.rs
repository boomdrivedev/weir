//! The command's tests of its own code, as units: each runs the command's
//! `run` in this process, and starts no process, no git and no network,
//! but the tests of `weir schema check --stable`, of `weir schema compare`,
//! `weir schema publish` and `weir schema published`, and of the revision
//! the binary names, which run git over repositories made in temporary
//! folders
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod attachments;
mod capture;
mod check;
mod common;
mod conform;
mod import;
mod names;
mod revision;
mod schema;
mod version;

/// The example host's bank, taken in so that its tests run with the
/// command's.
#[path = "../../examples/pack-host/bank.rs"]
mod pack_host_bank;
