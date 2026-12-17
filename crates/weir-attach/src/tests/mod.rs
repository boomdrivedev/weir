//! The crate's unit tests. Each test reads and writes in a scratch folder,
//! keeps keys in an in-memory store, or serves the Worker's calls on
//! 127.0.0.1 within the test, and reaches no other network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod attach;
mod attachment;
mod bodies;
mod calls;
mod downloads;
mod drives;
mod follows;
mod id_key;
mod key;
mod keychain;
mod limit;
mod names;
mod origin;
mod policy;
mod refusals;
mod resolve;
mod retry;
mod schema;
mod secret;
mod socket;
mod sources;
mod statement;
#[cfg(unix)]
mod systemd;
mod tokens;
mod uploads;
mod worker;
