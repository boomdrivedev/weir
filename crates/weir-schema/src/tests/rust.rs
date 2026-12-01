//! The Rust holds one module for each version (schema-generation).

use super::notes::notes;
use crate::rust;

#[test]
fn rust_holds_one_module_for_each_version() {
    let files = rust(&notes()).unwrap();
    let names: Vec<&String> = files.keys().collect();
    assert_eq!(names, ["mod.rs", "v1.rs", "v2.rs"]);
    let declared: Vec<&str> = files["mod.rs"]
        .lines()
        .filter(|line| line.starts_with("pub mod "))
        .collect();
    assert_eq!(declared, ["pub mod v1;", "pub mod v2;"]);
}
