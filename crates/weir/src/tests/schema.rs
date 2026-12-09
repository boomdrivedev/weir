//! `weir schema gen` and `weir schema check` over a schema refused, or
//! given no output or no folder, and `weir schema check --released` over
//! git repositories made in temporary folders: the command's `run`, in
//! this process, which runs git but no `node` on these paths
//! (a-released-schema-version-never-changes).

use std::path::{Path, PathBuf};
use std::process::Command;

use super::common::{weir, Output};

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

/// A schema whose one event names no permission.
fn refused_schema(dir: &Path) {
    std::fs::create_dir_all(dir.join("v1")).unwrap();
    std::fs::write(
        dir.join("v1/NoteWritten.schema.json"),
        r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "additionalProperties": false,
  "properties": {"text": {"type": "string"}}
}
"#,
    )
    .unwrap();
}

#[test]
fn schema_gen_writes_nothing_from_a_refused_schema() {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    refused_schema(&schema);
    let rust = scratch.path().join("events");
    for action in ["gen", "check"] {
        let output = weir(&[
            "schema",
            action,
            schema.to_str().unwrap(),
            "--rust",
            rust.to_str().unwrap(),
        ]);
        let lines: Vec<&str> = text(&output.stderr).lines().collect();
        assert_eq!(lines.len(), 1, "{action}: {lines:?}");
        assert!(
            lines[0].contains("v1/NoteWritten.schema.json") && lines[0].contains("/x-permission"),
            "{action}: {lines:?}"
        );
        assert_eq!(output.status.code(), Some(1), "{action}");
        assert!(!rust.exists(), "{action} made the Rust's folder");
    }
}

#[test]
fn schema_gen_with_no_output_prints_the_usage() {
    for args in [
        &["schema", "gen", "schema"][..],
        &["schema", "check", "schema"],
        &["schema", "gen", "--rust", "events"],
        &["schema", "gen", "schema", "--rust"],
        &[
            "schema", "gen", "schema", "--rust", "events", "--python", "py",
        ],
        &["schema", "check", "schema", "other", "--rust", "events"],
    ] {
        let output = weir(args);
        assert!(text(&output.stderr).starts_with("usage:"), "{args:?}");
        assert!(
            text(&output.stderr).contains("weir schema gen <schema>"),
            "{args:?}"
        );
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn schema_check_names_a_folder_not_there() {
    let scratch = tempfile::tempdir().unwrap();
    let missing = scratch.path().join("missing");
    let rust = scratch.path().join("events");
    let output = weir(&[
        "schema",
        "check",
        missing.to_str().unwrap(),
        "--rust",
        rust.to_str().unwrap(),
    ]);
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("missing"), "{lines:?}");
    assert_eq!(output.status.code(), Some(2));
    assert!(!rust.exists());
}

#[test]
fn usage_no_check_named() {
    for args in [
        &["schema", "check", "schema"][..],
        &["schema", "check", "schema", "--calls"],
    ] {
        let output = weir(args);
        let usage = text(&output.stderr);
        assert!(usage.starts_with("usage:"), "{args:?}");
        assert!(
            usage.contains(
                "weir schema check <schema> [--calls] [--rust <dir>] [--typescript <dir>] [--released]"
            ),
            "{args:?}: {usage}"
        );
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn usage_the_released_check_asked_of_gen() {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    let rust = scratch.path().join("events");
    let output = weir(&[
        "schema",
        "gen",
        schema.to_str().unwrap(),
        "--rust",
        rust.to_str().unwrap(),
        "--released",
    ]);
    assert!(text(&output.stderr).starts_with("usage:"));
    assert_eq!(output.status.code(), Some(2));
    assert!(!rust.exists(), "gen made the Rust's folder");
}

/// The test schema of notes, which keeps its form, with its committed Rust.
fn notes() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../weir-schema/tests/fixtures/notes")
}

/// Copies the folder `from`, and each folder and file in it, to `to`.
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let to = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &to);
        } else {
            std::fs::copy(entry.path(), to).unwrap();
        }
    }
}

/// Runs git in `at`, with the host's configuration shut out, signing
/// nothing and committing as the test's own identity; fails the test with
/// git's words where git fails.
fn git(at: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    command
        .current_dir(at)
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Notes Test")
        .env("GIT_AUTHOR_EMAIL", "notes@example.invalid")
        .env("GIT_COMMITTER_NAME", "Notes Test")
        .env("GIT_COMMITTER_EMAIL", "notes@example.invalid")
        .env("LC_ALL", "C");
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_COMMON_DIR",
        "GIT_QUARANTINE_PATH",
    ] {
        command.env_remove(name);
    }
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("git is not on PATH: {error}"));
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A repository in a temporary folder whose `schema` is the test schema of
/// notes, released as `v0.1.0`.
fn released_repository() -> tempfile::TempDir {
    let repo = tempfile::tempdir().unwrap();
    copy(&notes().join("schema"), &repo.path().join("schema"));
    git(repo.path(), &["init", "-q", "-b", "main"]);
    git(repo.path(), &["add", "-A"]);
    git(repo.path(), &["commit", "-q", "-m", "notes"]);
    git(repo.path(), &["tag", "v0.1.0"]);
    repo
}

/// Changes `v1/NoteWritten.schema.json`'s bytes, and keeps its form.
fn change_note_written(schema: &Path) {
    let path = schema.join("v1/NoteWritten.schema.json");
    let mut bytes = std::fs::read(&path).unwrap();
    bytes.push(b'\n');
    std::fs::write(path, bytes).unwrap();
}

fn check_released(schema: &Path, rust: Option<&Path>) -> Output {
    let mut args = vec!["schema", "check", schema.to_str().unwrap(), "--released"];
    if let Some(rust) = rust {
        args.extend(["--rust", rust.to_str().unwrap()]);
    }
    weir(&args)
}

const NOTE_WRITTEN_CHANGED: &str = "weir schema check: v1.NoteWritten: changed in version 1 since v0.1.0, the first release that carries it";

#[test]
fn released_versions_as_their_first_releases_held_them() {
    let repo = released_repository();
    let output = check_released(&repo.path().join("schema"), None);
    assert_eq!(text(&output.stderr), "");
    assert_eq!(text(&output.stdout), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn released_event_changed() {
    let repo = released_repository();
    let schema = repo.path().join("schema");
    change_note_written(&schema);
    let output = check_released(&schema, None);
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines, [NOTE_WRITTEN_CHANGED]);
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn released_both_checks_fail() {
    let repo = released_repository();
    let schema = repo.path().join("schema");
    let scratch = tempfile::tempdir().unwrap();
    let rust = scratch.path().join("events");
    copy(&notes().join("rust"), &rust);
    let v1 = rust.join("v1.rs");
    let mut bytes = std::fs::read(&v1).unwrap();
    bytes[0] = if bytes[0] == b'/' { b'#' } else { b'/' };
    std::fs::write(&v1, bytes).unwrap();
    change_note_written(&schema);

    let output = check_released(&schema, Some(&rust));
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("v1.rs"), "{lines:?}");
    assert_eq!(lines[1], NOTE_WRITTEN_CHANGED);
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn released_schema_refused() {
    let repo = released_repository();
    let schema = repo.path().join("schema");
    std::fs::remove_dir_all(&schema).unwrap();
    refused_schema(&schema);
    let output = check_released(&schema, None);
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("v1/NoteWritten.schema.json") && lines[0].contains("/x-permission"),
        "{lines:?}"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn released_schema_in_no_repository() {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    copy(&notes().join("schema"), &schema);
    let output = check_released(&schema, None);
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains(schema.to_str().unwrap()), "{lines:?}");
    assert_eq!(output.status.code(), Some(2));
}
