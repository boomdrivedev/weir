//! The pack's inbox cases, `pack/inbox/<case>/`: every record of a case's
//! starting inbox and of the tip it expects passes `recfix`
//! (records-are-recutils-at-rest-and-json-in-flight). The cases themselves
//! run against the crate in its unit tests, `src/tests/pack.rs`
//! (every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises).

use std::fs;
use std::path::{Path, PathBuf};

use super::common::recfix;

/// The pack's folder of inbox cases.
fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pack/inbox")
}

/// Every `.rec` file under `dir`, at any depth.
fn records_under(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            records_under(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rec") {
            found.push(path);
        }
    }
}

#[test]
fn every_record_of_the_cases_passes_recfix() {
    let mut names: Vec<PathBuf> = fs::read_dir(folder())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    names.sort();
    assert!(!names.is_empty(), "no case under {}", folder().display());
    for case in names {
        let mut found = Vec::new();
        for under in ["start", "tip"] {
            records_under(&case.join(under), &mut found);
        }
        for path in found {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|_| panic!("{} is not UTF-8", path.display()));
            recfix(&text);
        }
    }
}
