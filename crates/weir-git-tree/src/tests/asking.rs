//! Asking for the tree id writes nothing in the checkout, and reads no
//! checkout that the environment names.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::{git, with, Scratch};

/// Every folder and file below `folder`, a file with its bytes.
fn held(folder: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut held = BTreeMap::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            held.extend(self::held(&path));
            held.insert(path, None);
        } else {
            let bytes = fs::read(&path).unwrap();
            held.insert(path, Some(bytes));
        }
    }
    held
}

/// With an index in one file, one that git would split in two at its next
/// write, and one that it has split.
#[test]
fn asking_in_a_checkout_with_a_change() {
    for (split, splits) in [("false", "false"), ("false", "true"), ("true", "true")] {
        let scratch = Scratch::checkout();
        git(&scratch.root(), &["config", "core.splitIndex", split]);
        scratch.write("crates/tool/main.rs", "fn main() { /* staged */ }\n");
        git(&scratch.root(), &["add", "crates"]);
        scratch.write("README.md", "Another tool.\n");
        git(&scratch.root(), &["config", "core.splitIndex", splits]);
        let before = held(&scratch.root());
        assert!(before.contains_key(&scratch.root().join(".git/index")));

        let id = scratch.tree_id();

        assert_ne!(id, scratch.heads_tree());
        assert!(
            held(&scratch.root()) == before,
            "splitIndex = {split}, then {splits}"
        );
        assert!(!scratch.build().scratch.exists());
    }
}

#[test]
fn asking_in_an_environment_of_another_checkout() {
    let (scratch, other) = (Scratch::checkout(), Scratch::checkout());
    other.write("README.md", "The other checkout.\n");
    other.commit("another tree");
    let mut build = scratch.build();
    for (name, path) in [
        ("GIT_DIR", ".git"),
        ("GIT_INDEX_FILE", ".git/index"),
        ("GIT_WORK_TREE", ""),
    ] {
        build.environment = with(build.environment, name, other.root().join(path));
    }

    assert_eq!(build.tree_id().unwrap(), scratch.heads_tree());
    assert_ne!(scratch.heads_tree(), other.heads_tree());
}
