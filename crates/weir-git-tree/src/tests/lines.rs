//! What a build script tells Cargo.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::{with, Scratch};

#[test]
fn lines_of_a_tools_build() {
    let scratch = Scratch::checkout();
    let compiler = Command::new("rustc").arg("-V").output().unwrap().stdout;
    let compiler = String::from_utf8(compiler).unwrap();
    let given = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let mut handed = scratch.build();
    handed.environment = with(handed.environment, "TOOL_TREE", given);

    for (build, id) in [
        (scratch.build(), scratch.heads_tree()),
        (handed, given.to_string()),
    ] {
        let lines = build.lines(&["crates"]).unwrap();
        // The checkout's folder can lie behind a link.
        let root = fs::canonicalize(scratch.root()).unwrap();
        let watched = |path: &str| {
            format!(
                "cargo:rerun-if-changed={}",
                Path::new(&root).join(path).display()
            )
        };
        assert_eq!(
            lines,
            [
                format!("cargo:rustc-env=TOOL_TREE={id}"),
                format!(
                    "cargo:rustc-env=TOOL_BUILD={} for a-target",
                    compiler.trim()
                ),
                "cargo:rerun-if-env-changed=TOOL_TREE".to_string(),
                watched(".git/logs/HEAD"),
                watched("crates/tool/main.rs"),
            ]
        );
    }
}

/// The build is named `unknown` once, with one line of git's words, and
/// watches no file that is not there.
#[test]
fn lines_of_a_tools_build_with_no_checkout() {
    let lines = Scratch::folder().build().lines(&["crates"]).unwrap();
    assert_eq!(lines[0], "cargo:rustc-env=TOOL_TREE=unknown");
    assert_eq!(lines[2], "cargo:rerun-if-env-changed=TOOL_TREE");
    assert!(lines[3].starts_with("cargo:warning=TOOL_TREE is unknown: fatal: "));
    assert_eq!(lines.len(), 4, "{lines:?}");
}
