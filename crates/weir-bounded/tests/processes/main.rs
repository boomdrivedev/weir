//! A bounded call run against real processes, the crate's seam with the
//! host: each test starts `sh` or `cat` through `weir-bounded` and holds
//! what its process group does at its limit, its halt and its output
//! (core.53). Every other test of the crate is a unit in `src/tests`,
//! starting no process (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod halt;
mod output;
