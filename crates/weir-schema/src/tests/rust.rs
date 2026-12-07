//! The Rust holds one module for each version
//! (each-stores-events-have-one-schema-and-one-generator).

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

#[test]
fn the_rust_is_the_committed_one() {
    let folder = super::notes::fixtures().join("rust");
    for (name, written) in rust(&notes()).unwrap() {
        super::notes::committed(&folder.join(name), &written);
    }
}

#[test]
fn each_rust_file_begins_with_its_comment() {
    let files = rust(&notes()).unwrap();
    assert!(files["v1.rs"].starts_with(
        "// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.\n"
    ));
    assert!(files["mod.rs"].starts_with(
        "// Written by `weir schema gen` from versions 1 and 2 of the store's schema. Do not edit it by hand.\n"
    ));
}
