//! `weir --version` and `weir -V`: the parser's answer names the revision
//! and the build that this build gave, and no version
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
//! The line is compared with the values of this same build, so no test
//! reads the tree's HEAD
//! (a-test-tasks-key-changes-only-with-what-its-tests-read).

use super::common::weir;

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

#[test]
fn version_the_version_line() {
    let output = weir(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        text(&output.stdout),
        format!(
            "weir revision {}, built by {}\n",
            env!("WEIR_REVISION"),
            env!("WEIR_BUILD")
        )
    );
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    assert!(env!("WEIR_BUILD").starts_with("rustc "));
    assert!(env!("WEIR_BUILD").contains(" for "));
    // A manifest that names no version reads as 0.0.0.
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.0.0");
    assert!(!text(&output.stdout).contains("0.0.0"));
}

#[test]
fn version_the_short_flag() {
    let long = weir(&["--version"]);
    let short = weir(&["-V"]);
    assert_eq!(short.status.code(), Some(0));
    assert_eq!(text(&short.stdout), text(&long.stdout));
    assert!(short.stderr.is_empty(), "{}", text(&short.stderr));
}
