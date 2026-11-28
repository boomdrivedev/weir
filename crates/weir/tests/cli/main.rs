//! The `weir` command run as a program, its one binary built by cargo:
//! `check`, `capture`, `import` and `conform`, each through its arguments,
//! its standard output and error and its exit status, `conform` holding the
//! example host (section 9; C.7; core.46). Every other test of the crate is
//! a unit in `src/tests`, starting no process
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod capture;
mod check;
mod conform;
mod import;
