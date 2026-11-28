//! The shared-branch write protocol run against git itself, the crate's
//! seam with a real tool: each test makes bare repositories and working
//! copies, lands writes through the branch keeper and reads what git
//! holds after (44 to 50, C.3; core.24, core.26 to core.29). Every other
//! test of the crate is a unit in `src`, starting no process
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod common;
mod environment;
mod helpers;
mod land;
mod lock;
mod pack;
mod read;
mod write;
