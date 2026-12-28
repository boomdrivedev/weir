//! The crate's manifest names no package that a build of it needs, so a
//! tool's deciding crate takes nothing else with it
//! (decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database).

use std::fs;
use std::path::Path;

/// The lines of a manifest that open or fill a table of the packages that a
/// build needs, a target's among them. A table of dev-dependencies is none.
fn packages(manifest: &str) -> Vec<&str> {
    manifest
        .lines()
        .filter(|line| {
            let line = line.trim();
            let path = line.split(['=', '#']).next().unwrap_or_default();
            // A target's table can hold a `=` in its quoted name.
            let path = if line.starts_with('[') { line } else { path };
            path.split(['.', '[', ']', ' ', '"', '\'']).any(|key| {
                matches!(
                    key,
                    "dependencies" | "build-dependencies" | "build_dependencies"
                )
            })
        })
        .collect()
}

#[test]
fn no_package() {
    let manifest = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("the crate's manifest");
    assert!(manifest.contains("name = \"weir-decide\""));
    assert_eq!(packages(&manifest), Vec::<&str>::new());
    for table in [
        "[dependencies]",
        "[dependencies.serde]",
        "dependencies.serde = \"1\"",
        "[build-dependencies]",
        "[target.'cfg(target_os = \"linux\")'.dependencies]",
    ] {
        assert_eq!(packages(table), [table]);
    }
}
