//! The shared-branch write protocol run against git itself, the crate's
//! seam with a real tool: each test makes bare repositories and working
//! copies, lands writes through the branch keeper and reads what git
//! holds after (records-are-recutils-at-rest-and-json-in-flight,
//! a-write-lands-only-on-the-tip-it-was-checked-on,
//! a-write-is-one-commit-pushed-with-its-expected-tip,
//! the-writers-lock-keeps-one-machines-writers-in-turn,
//! every-writes-commit-names-what-it-did-and-who-asked). Every other test
//! of the crate is a unit in `src`, starting no process
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod calls;
mod common;
mod copy;
mod environment;
mod helpers;
mod history;
mod land;
mod lock;
mod pack;
mod read;
mod whole;
mod write;
