//! The crate's records held to GNU recutils itself: each test here runs
//! `recfix` or `recsel` over what the crate writes (core.24), the seam with
//! a real tool. Every other test of the crate is a unit, in `src`, starting
//! no process (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod capture;
mod common;
mod fakes;
mod policy;
mod rec;
