//! A bounded call run against real processes, the crate's seam with the
//! host: each test starts `sh` or `cat` through `weir-bounded` and holds
//! what its process group does at its limit, its halt and its output
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
//! Every other test of the crate is a unit in `src/tests`,
//! starting no process (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod begun;
mod halt;
mod output;
