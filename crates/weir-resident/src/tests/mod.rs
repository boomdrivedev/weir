//! The crate's tests of its logic, as units: each runs on a runtime it
//! builds, opens its stores in a scratch state folder, and serves the sync
//! on 127.0.0.1 in the test where it needs one, and reaches no other
//! network (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod names;
