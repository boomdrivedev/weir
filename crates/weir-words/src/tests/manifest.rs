//! The crate takes no package, so that a tool's deciding crate can take it
//! (decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database).

#[test]
fn no_package() {
    let manifest = include_str!("../../Cargo.toml");
    let tables: Vec<&str> = manifest
        .lines()
        .filter(|line| line.starts_with('[') && line.contains("dependencies"))
        .collect();
    assert_eq!(tables, ["[dev-dependencies]"]);
}
