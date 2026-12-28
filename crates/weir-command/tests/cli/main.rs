//! The `weir` command run as a program, the example `weir`, whose build's
//! name is the tests' own, so a commit builds none of them again:
//! `check`, `capture`, `import`, `conform` and `schema`, each through its
//! arguments, its standard output and error and its exit status, `conform`
//! holding the example host (weir-conform-holds-a-host-through-one-seam),
//! and `schema` the `node` on its `PATH`, or none. Every other test of the
//! crate is a unit in `src/tests`, starting no process
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::path::PathBuf;

mod capture;
mod check;
mod conform;
mod import;
mod schema;

/// The example named `name`, which cargo builds in the folder beside the
/// tests' own.
fn example(name: &str) -> PathBuf {
    let tests = std::env::current_exe().unwrap();
    let example = tests
        .ancestors()
        .nth(2)
        .unwrap()
        .join("examples")
        .join(name);
    assert!(example.is_file(), "{} is not built", example.display());
    example
}

/// The command as a program.
fn weir_program() -> PathBuf {
    example("weir")
}
