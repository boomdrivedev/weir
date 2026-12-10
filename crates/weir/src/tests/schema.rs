//! `weir schema gen` and `weir schema check` over a schema refused, or
//! given no output or no folder: the command's `run`, in this process,
//! which runs no `node` on these paths.

use std::path::Path;

use super::common::weir;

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

/// A schema whose one event keeps the form, its file holding `title`.
fn notes_schema(dir: &Path, title: &str) {
    std::fs::create_dir_all(dir.join("v1")).unwrap();
    std::fs::write(
        dir.join("v1/NoteWritten.schema.json"),
        format!(
            r#"{{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "{title}",
  "x-permission": "note.write",
  "type": "object",
  "additionalProperties": false,
  "required": ["text"],
  "properties": {{"text": {{"type": "string"}}}}
}}
"#
        ),
    )
    .unwrap();
}

/// Whether the usage names `--stable <revision>` on the line of `weir
/// schema check`.
fn usage_names_stable(stderr: &str) -> bool {
    stderr.starts_with("usage:")
        && stderr.lines().any(|line| {
            line.contains("weir schema check <schema>") && line.contains("--stable <revision>")
        })
}

#[test]
fn usage_no_check_named() {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    notes_schema(&schema, "a note written");
    let output = weir(&["schema", "check", schema.to_str().unwrap()]);
    assert!(
        usage_names_stable(text(&output.stderr)),
        "{}",
        text(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn usage_the_stable_check_asked_of_gen() {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    notes_schema(&schema, "a note written");
    let rust = scratch.path().join("events");
    let output = weir(&[
        "schema",
        "gen",
        schema.to_str().unwrap(),
        "--rust",
        rust.to_str().unwrap(),
        "--stable",
        "v0.1.0",
    ]);
    assert!(
        usage_names_stable(text(&output.stderr)),
        "{}",
        text(&output.stderr)
    );
    assert!(!rust.exists(), "gen made the Rust's folder");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn usage_the_stable_check_with_no_revision() {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    notes_schema(&schema, "a note written");
    let output = weir(&["schema", "check", schema.to_str().unwrap(), "--stable"]);
    assert!(
        usage_names_stable(text(&output.stderr)),
        "{}",
        text(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(2));
}
