//! The crate's tests of its logic, as units: each reads or writes in a
//! scratch folder, keeps a key in a store in memory, or serves the Worker's
//! calls on 127.0.0.1 in the test, and reaches no other network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod attach;
mod attachment;
mod bodies;
mod calls;
mod key;
mod keychain;
mod limit;
mod names;
mod origin;
mod refusals;
mod schema;
mod socket;
mod statement;
mod tokens;
mod worker;
