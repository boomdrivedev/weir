//! A program's bytes hold the tree id and no commit's id
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::fs;
use std::process::Command;

use super::{environment, git, Scratch};

/// The commit is the same at each run, so the bytes hold its short id by
/// chance at every run or at none.
#[test]
fn a_programs_bytes_hold_no_commit() {
    let scratch = Scratch::checkout();
    let root = scratch.root();
    scratch.write(
        "crates/tool/main.rs",
        r#"fn main() { println!("tree {}, built by {}", env!("TOOL_TREE"), env!("TOOL_BUILD")) }"#,
    );
    scratch.commit("a program that says what it is");
    let lines = scratch.build().lines(&["crates"]).unwrap();
    let given = lines
        .iter()
        .filter_map(|line| line.strip_prefix("cargo:rustc-env=")?.split_once('='));

    let compiled = Command::new("rustc")
        .args(["--edition=2021", "-o", "../tool", "crates/tool/main.rs"])
        .current_dir(&root)
        .env_clear()
        .envs(environment())
        .envs(given)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );

    let bytes = fs::read(scratch.0.path().join("tool")).unwrap();
    let holds = |id: &str| bytes.windows(id.len()).any(|part| part == id.as_bytes());
    assert!(holds(&scratch.heads_tree()));
    let short = git(&root, &["rev-parse", "--short", "HEAD"]);
    assert!(git(&root, &["rev-parse", "HEAD"]).starts_with(&short));
    assert!(!holds(&short), "the program holds {short}");
}
