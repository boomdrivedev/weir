//! `weir schema gen` and `weir schema check` over a schema refused, or
//! given no output or no folder: the command's `run`, in this process,
//! which runs no `node` on these paths (weir-command).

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
