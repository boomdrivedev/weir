//! The `weir` command run as a program, its one binary built by cargo:
//! `check`, `capture`, `import`, `conform` and `schema`, each through its
//! arguments, its standard output and error and its exit status, `conform`
//! holding the example host (weir-conform-holds-a-host-through-one-seam),
//! and `schema` the `node` on its `PATH`, or none. Every other test of the
//! crate is a unit in `src/tests`, starting no process
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod capture;
mod check;
mod conform;
mod import;
mod schema;
