//! The `weir` program run once. Its line is compared with the values that
//! its own build gave this test, so the test reads no commit of the
//! repository (a-test-tasks-key-changes-only-with-what-its-tests-read).

use std::process::Command;

#[test]
fn the_program_names_its_tree() {
    let output = Command::new(env!("CARGO_BIN_EXE_weir"))
        .arg("--version")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let line = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        line,
        format!(
            "weir tree {}, built by {}\n",
            env!("WEIR_TREE"),
            env!("WEIR_BUILD")
        )
    );
    assert!(env!("WEIR_BUILD").starts_with("rustc "));
    assert!(env!("WEIR_BUILD").contains(" for "));
    // The version of a manifest that names none.
    assert!(!line.contains("0.0.0"), "{line}");
}
