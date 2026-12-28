//! `weir check` reads a declaration: the example `weir` run against the kind
//! format's fixtures, each fixture's bytes the same after as before
//! (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use super::weir_program;

/// A fixture of the kind format's crate.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../weir-kinds/tests/fixtures")
        .join(name)
}

/// `weir check <path>`, run on a file that is the same bytes after it.
fn check(path: &Path) -> Output {
    let before = std::fs::read(path).unwrap();
    let output = Command::new(weir_program())
        .arg("check")
        .arg(path)
        .output()
        .unwrap();
    assert_eq!(std::fs::read(path).unwrap(), before, "{}", path.display());
    output
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

#[test]
fn a_declaration_that_reads() {
    let output = check(&fixture("fix-and-change.toml"));
    assert_eq!(
        text(&output.stdout),
        "change@1\n  construct: change\n  code: tasks\n  verify: archived\n\
         fix@1\n  code: commits\n"
    );
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}
