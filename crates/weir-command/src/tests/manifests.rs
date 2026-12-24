//! `weir` alone takes the crate that names a build by its files, so a commit
//! compiles no library again
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::fs;
use std::path::Path;

use toml::{Table, Value};

const CRATE: &str = "weir-git-tree";

/// The path of each key of `table` that names the crate, as a dependency's
/// own name or as the package of one that has another.
fn takes(table: &Table, path: &str, found: &mut Vec<String>) {
    for (key, value) in table {
        let path = format!("{path}.{key}");
        if key == CRATE || (key == "package" && value.as_str() == Some(CRATE)) {
            found.push(path);
        } else if let Value::Table(table) = value {
            takes(table, &path, found);
        }
    }
}

#[test]
fn the_program_alone_takes_the_tree() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    let mut read = 0;
    for entry in fs::read_dir(crates).unwrap() {
        let folder = entry.unwrap().path();
        let Ok(text) = fs::read_to_string(folder.join("Cargo.toml")) else {
            continue;
        };
        let name = folder.file_name().unwrap().to_str().unwrap();
        takes(&text.parse().unwrap(), name, &mut found);
        read += 1;
    }
    assert!(read > 20, "only {read} manifests were read");
    assert_eq!(found, ["weir.build-dependencies.weir-git-tree"]);
}
