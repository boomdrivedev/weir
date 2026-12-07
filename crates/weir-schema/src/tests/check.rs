//! The check fails where what is committed differs from what the generator
//! writes (each-stores-events-have-one-schema-and-one-generator).
//! It runs no `node`: the Rust is checked through `check`, and the
//! TypeScript through `compare`, with the committed TypeScript as what the
//! generator would write.

use std::path::Path;

use super::notes::{emitter_notes, fixtures};
use crate::{check, compare, Files, Form, How, Kind, Outputs};

/// Copies each file of the folder at `from` into the folder at `to`.
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
    }
}

/// The committed Rust, in a scratch folder.
fn rust_copy(scratch: &Path) -> std::path::PathBuf {
    let dir = scratch.join("rust");
    copy(&fixtures().join("rust"), &dir);
    dir
}

/// The committed TypeScript, as what the generator would write.
fn typescript() -> Files {
    ["v1.ts", "v2.ts"]
        .into_iter()
        .map(|name| {
            let text = std::fs::read_to_string(emitter_notes().join(name)).unwrap();
            (name.to_string(), text)
        })
        .collect()
}

/// The committed TypeScript, in a scratch folder.
fn typescript_copy(scratch: &Path) -> std::path::PathBuf {
    let dir = scratch.join("typescript");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in typescript() {
        std::fs::write(dir.join(name), text).unwrap();
    }
    dir
}

/// Each difference, by its file's name and how it differs.
fn named(differences: &[crate::Difference]) -> Vec<(String, How)> {
    differences
        .iter()
        .map(|difference| {
            let name = difference
                .path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            (name, difference.how)
        })
        .collect()
}

fn rust_alone(dir: &Path) -> Outputs<'_> {
    Outputs {
        form: Form::Store,
        rust: Some(dir),
        typescript: None,
    }
}

#[test]
fn check_passes_where_alike() {
    let scratch = tempfile::tempdir().unwrap();
    let rust = rust_copy(scratch.path());
    let schema = fixtures().join("schema");
    assert_eq!(check(&schema, &rust_alone(&rust)).unwrap(), []);
    let ts = typescript_copy(scratch.path());
    assert_eq!(compare(&typescript(), &ts, Kind::TypeScript).unwrap(), []);
}

#[test]
fn check_names_a_file_changed_by_hand() {
    let scratch = tempfile::tempdir().unwrap();
    let rust = rust_copy(scratch.path());
    let path = rust.join("v1.rs");
    let mut bytes = std::fs::read(&path).unwrap();
    let last = bytes.len() - 2;
    bytes[last] ^= 1;
    std::fs::write(&path, &bytes).unwrap();
    let differences = check(&fixtures().join("schema"), &rust_alone(&rust)).unwrap();
    assert_eq!(named(&differences), [("v1.rs".to_string(), How::Differs)]);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        bytes,
        "the check wrote the file"
    );
}

#[test]
fn check_names_a_file_missing() {
    let scratch = tempfile::tempdir().unwrap();
    let rust = rust_copy(scratch.path());
    std::fs::remove_file(rust.join("v2.rs")).unwrap();
    let differences = check(&fixtures().join("schema"), &rust_alone(&rust)).unwrap();
    assert_eq!(named(&differences), [("v2.rs".to_string(), How::Missing)]);
    assert!(!rust.join("v2.rs").exists(), "the check wrote the file");
}

#[test]
fn check_names_a_version_left_behind() {
    let scratch = tempfile::tempdir().unwrap();
    let ts = typescript_copy(scratch.path());
    std::fs::write(ts.join("v3.ts"), "export {};\n").unwrap();
    let differences = compare(&typescript(), &ts, Kind::TypeScript).unwrap();
    assert_eq!(named(&differences), [("v3.ts".to_string(), How::NoVersion)]);
    let rust = rust_copy(scratch.path());
    std::fs::write(rust.join("v3.rs"), "\n").unwrap();
    let differences = check(&fixtures().join("schema"), &rust_alone(&rust)).unwrap();
    assert_eq!(named(&differences), [("v3.rs".to_string(), How::NoVersion)]);
}

#[test]
fn check_leaves_a_file_of_the_tools_own() {
    let scratch = tempfile::tempdir().unwrap();
    let rust = rust_copy(scratch.path());
    std::fs::write(rust.join("README.txt"), "the store's events\n").unwrap();
    std::fs::write(rust.join("helpers.rs"), "\n").unwrap();
    assert_eq!(
        check(&fixtures().join("schema"), &rust_alone(&rust)).unwrap(),
        []
    );
    assert_eq!(
        std::fs::read_to_string(rust.join("README.txt")).unwrap(),
        "the store's events\n"
    );
}
