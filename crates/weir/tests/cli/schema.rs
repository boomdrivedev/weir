//! `weir schema gen` and `weir schema check`: the built binary run over the
//! test schema, its TypeScript by the `node` on its `PATH`, its Rust with
//! none (weir-command).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The test schema's folder, and what is committed beside it.
fn notes() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../weir-schema/tests/fixtures/notes")
}

/// The folder of the test schema's committed TypeScript.
fn typescript_notes() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/schema-effect/test/notes")
}

/// `weir schema <args>`, its `PATH` the caller's, or `path` where given.
fn schema(args: &[&Path], path: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_weir"));
    command.arg("schema").args(args);
    if let Some(path) = path {
        command.env("PATH", path);
    }
    command.output().unwrap()
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

/// Holds each file of `dir` to the committed file of its name in
/// `committed`, byte for byte, and `dir` to hold `names` alone.
fn holds(dir: &Path, committed: &Path, names: &[&str]) {
    let mut held: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    held.sort();
    assert_eq!(held, names, "{}", dir.display());
    for name in names {
        assert!(
            std::fs::read(dir.join(name)).unwrap() == std::fs::read(committed.join(name)).unwrap(),
            "{name} differs from the committed one"
        );
    }
}

#[test]
fn schema_gen_writes_both_sides() {
    let scratch = tempfile::tempdir().unwrap();
    let rust = scratch.path().join("src/events");
    let typescript = scratch.path().join("schema-ts");
    let output = schema(
        &[
            Path::new("gen"),
            &notes().join("schema"),
            Path::new("--rust"),
            &rust,
            Path::new("--typescript"),
            &typescript,
        ],
        None,
    );
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
    holds(&rust, &notes().join("rust"), &["mod.rs", "v1.rs", "v2.rs"]);
    holds(&typescript, &typescript_notes(), &["v1.ts", "v2.ts"]);
}

#[test]
fn schema_gen_writes_the_rust_with_no_node() {
    let scratch = tempfile::tempdir().unwrap();
    let rust = scratch.path().join("events");
    let no_node = scratch.path().join("bin");
    std::fs::create_dir(&no_node).unwrap();
    let output = schema(
        &[
            Path::new("gen"),
            &notes().join("schema"),
            Path::new("--rust"),
            &rust,
        ],
        Some(&no_node),
    );
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
    holds(&rust, &notes().join("rust"), &["mod.rs", "v1.rs", "v2.rs"]);
    let made: Vec<_> = std::fs::read_dir(scratch.path()).unwrap().collect();
    assert_eq!(made.len(), 2, "gen wrote more than the Rust");
}

/// Copies the folder at `from`, and each folder in it, into `to`.
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// `weir schema gen` with both options over the schema at `schema`, into
/// `rust` and `ts` under `into`.
fn gen_both(schema_dir: &Path, into: &Path) {
    let output = schema(
        &[
            Path::new("gen"),
            schema_dir,
            Path::new("--rust"),
            &into.join("rust"),
            Path::new("--typescript"),
            &into.join("ts"),
        ],
        None,
    );
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn schema_gen_from_two_folders_writes_the_same_files() {
    let scratch = tempfile::tempdir().unwrap();
    let copied = scratch.path().join("another place/schema");
    copy(&notes().join("schema"), &copied);
    gen_both(&notes().join("schema"), &scratch.path().join("here"));
    gen_both(&copied, &scratch.path().join("there"));
    for (side, names) in [
        ("rust", &["mod.rs", "v1.rs", "v2.rs"][..]),
        ("ts", &["v1.ts", "v2.ts"][..]),
    ] {
        holds(
            &scratch.path().join("there").join(side),
            &scratch.path().join("here").join(side),
            names,
        );
    }
}
