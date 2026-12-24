//! `weir schema gen` and `weir schema check`: the example `weir` run over the
//! test schema, its TypeScript by the `node` on its `PATH`, its Rust with
//! none (weir-schema-gen-builds-on-typify-and-effects-own-json-schema-import).
//! `weir schema publish`: the example `weir` run against a bare repository
//! through a `file://` address, its temporary folder its own
//! (weir-checks-and-publishes-each-schema-set,
//! no-crate-keeps-state-or-outlives-its-call).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use super::weir_program;

/// The test schema's folder, and what is committed beside it.
fn notes() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../weir-schema/tests/fixtures/notes")
}

/// The folder of the test schema's committed TypeScript.
fn typescript_notes() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/schema-effect/test/notes")
}

/// The test schema of calls' folder, and what is committed beside it.
fn greetings() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../weir-schema/tests/fixtures/greetings")
}

/// The folder of the test schema of calls' committed TypeScript.
fn typescript_greetings() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/schema-effect/test/greetings")
}

/// `weir schema <args>`, its `PATH` the caller's, or `path` where given.
fn schema(args: &[&Path], path: Option<&Path>) -> Output {
    let mut command = Command::new(weir_program());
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

#[test]
fn schema_check_passes_where_alike() {
    let scratch = tempfile::tempdir().unwrap();
    gen_both(&notes().join("schema"), scratch.path());
    let rust = scratch.path().join("rust");
    let ts = scratch.path().join("ts");
    let output = schema(
        &[
            Path::new("check"),
            &notes().join("schema"),
            Path::new("--rust"),
            &rust,
            Path::new("--typescript"),
            &ts,
        ],
        None,
    );
    assert_eq!(text(&output.stdout), "");
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn schema_check_names_a_file_that_differs() {
    let scratch = tempfile::tempdir().unwrap();
    gen_both(&notes().join("schema"), scratch.path());
    let ts = scratch.path().join("ts");
    let path = ts.join("v1.ts");
    let mut bytes = std::fs::read(&path).unwrap();
    bytes.push(b'\n');
    std::fs::write(&path, &bytes).unwrap();
    let output = schema(
        &[
            Path::new("check"),
            &notes().join("schema"),
            Path::new("--typescript"),
            &ts,
        ],
        None,
    );
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("v1.ts") && lines[0].contains("differs"),
        "{lines:?}"
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "check wrote the file");
}

#[test]
fn schema_check_names_a_version_added_alone() {
    let scratch = tempfile::tempdir().unwrap();
    let schema_dir = scratch.path().join("schema");
    copy(&notes().join("schema/v1"), &schema_dir.join("v1"));
    gen_both(&schema_dir, scratch.path());
    copy(&notes().join("schema/v2"), &schema_dir.join("v2"));
    let output = schema(
        &[
            Path::new("check"),
            &schema_dir,
            Path::new("--rust"),
            &scratch.path().join("rust"),
            Path::new("--typescript"),
            &scratch.path().join("ts"),
        ],
        None,
    );
    let mut lines: Vec<&str> = text(&output.stderr).lines().collect();
    lines.sort();
    assert_eq!(lines.len(), 3, "{lines:?}");
    let named = |file: &str, how: &str| {
        lines
            .iter()
            .any(|line| line.contains(&format!("/{file}: ")) && line.contains(how))
    };
    assert!(named("mod.rs", "differs"), "{lines:?}");
    assert!(named("v2.rs", "missing"), "{lines:?}");
    assert!(named("v2.ts", "missing"), "{lines:?}");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        !scratch.path().join("rust/v2.rs").exists(),
        "check wrote v2.rs"
    );
}

#[test]
fn schema_gen_names_node_where_none_is() {
    let scratch = tempfile::tempdir().unwrap();
    let ts = scratch.path().join("ts");
    let rust = scratch.path().join("rust");
    let no_node = scratch.path().join("bin");
    std::fs::create_dir(&no_node).unwrap();
    for action in ["gen", "check"] {
        let output = schema(
            &[
                Path::new(action),
                &notes().join("schema"),
                Path::new("--rust"),
                &rust,
                Path::new("--typescript"),
                &ts,
            ],
            Some(&no_node),
        );
        let lines: Vec<&str> = text(&output.stderr).lines().collect();
        assert_eq!(lines.len(), 1, "{action}: {lines:?}");
        assert!(lines[0].contains("node"), "{action}: {lines:?}");
        assert_eq!(output.status.code(), Some(1), "{action}");
        assert!(!ts.exists(), "{action} made the TypeScript's folder");
        assert!(!rust.exists(), "{action} wrote the Rust");
    }
}

#[test]
fn schema_calls_gen_writes_both_sides() {
    let scratch = tempfile::tempdir().unwrap();
    let rust = scratch.path().join("src/bodies");
    let typescript = scratch.path().join("calls-ts");
    let output = schema(
        &[
            Path::new("gen"),
            &greetings().join("schema"),
            Path::new("--calls"),
            Path::new("--rust"),
            &rust,
            Path::new("--typescript"),
            &typescript,
        ],
        None,
    );
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
    holds(&rust, &greetings().join("rust"), &["mod.rs", "v1.rs"]);
    holds(&typescript, &typescript_greetings(), &["v1.ts"]);
}

#[test]
fn schema_calls_check_passes_where_alike() {
    let scratch = tempfile::tempdir().unwrap();
    let rust = scratch.path().join("rust");
    let gen = schema(
        &[
            Path::new("gen"),
            &greetings().join("schema"),
            Path::new("--calls"),
            Path::new("--rust"),
            &rust,
        ],
        None,
    );
    assert_eq!(text(&gen.stderr), "");
    assert_eq!(gen.status.code(), Some(0));
    let output = schema(
        &[
            Path::new("check"),
            &greetings().join("schema"),
            Path::new("--calls"),
            Path::new("--rust"),
            &rust,
        ],
        None,
    );
    assert_eq!(text(&output.stdout), "");
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn schema_calls_read_as_a_stores_is_refused() {
    let scratch = tempfile::tempdir().unwrap();
    let rust = scratch.path().join("rust");
    let output = schema(
        &[
            Path::new("gen"),
            &greetings().join("schema"),
            Path::new("--rust"),
            &rust,
        ],
        None,
    );
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for body in ["v1/GreetAnswer.schema.json", "v1/GreetRequest.schema.json"] {
        assert!(
            lines
                .iter()
                .any(|line| line.contains(body) && line.contains("/x-permission")),
            "{body}: {lines:?}"
        );
    }
    assert!(!rust.exists(), "gen made the Rust's folder");
    assert_eq!(output.status.code(), Some(1));
}

/// Each entry of `folder`, by name.
fn entries(folder: &Path) -> Vec<String> {
    std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn a_publish_leaves_its_temporary_folder_as_it_found_it() {
    let scratch = tempfile::tempdir().unwrap();
    let remote = scratch.path().join("remote.git");
    let mut init = Command::new("git");
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_COMMON_DIR",
        "GIT_QUARANTINE_PATH",
    ] {
        init.env_remove(name);
    }
    let made = init
        .args(["init", "--quiet", "--bare"])
        .arg(&remote)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", text(&made.stderr));
    let address = format!("file://{}", remote.display());
    let set = scratch.path().join("set/stores/notes/v1");
    std::fs::create_dir_all(&set).unwrap();
    std::fs::write(set.join("NoteWritten.schema.json"), "{}\n").unwrap();
    let temporary = scratch.path().join("tmp");
    std::fs::create_dir(&temporary).unwrap();

    // Once landing a set on beta, once refused on stable, whose version
    // the copy finds on beta with other files.
    for (branch, version, exit) in [("beta", "v1.9.0", 0), ("stable", "v1.9.1", 1)] {
        if branch == "stable" {
            std::fs::write(set.join("NoteWritten.schema.json"), "{\"a\": 1}\n").unwrap();
        }
        let output = Command::new(weir_program())
            .args([
                "schema",
                "publish",
                "--repository",
                &address,
                "--branch",
                branch,
            ])
            .args(["--version", version, "--index", "sha256:ab12"])
            .args(["--asked-by", "a test"])
            .arg(scratch.path().join("set"))
            .env("TMPDIR", &temporary)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(exit), "{}", text(&output.stderr));
        assert_eq!(entries(&temporary), Vec::<String>::new(), "{branch}");
    }
}
