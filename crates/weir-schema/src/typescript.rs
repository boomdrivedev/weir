//! The TypeScript of a store's schema, written by the emitter weir carries
//! and runs with Node (design 8).
//!
//! The emitter is fixed bytes in the crate, the bundle of
//! `packages/schema-effect` at weir's revision, so its output depends on
//! the schema and weir's revision alone
//! (a-builds-table-of-fixed-bytes-is-no-state). Each call writes it into a
//! folder of its own, runs `node` on it and waits for `node` to end, and the
//! folder is removed before the call returns: nothing it starts outlives
//! it (no-crate-keeps-state-or-outlives-its-call).

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::check::Schema;
use crate::document::documents;
use crate::{Files, GenerateError};

/// The emitter's bundle, `packages/schema-effect`'s `main.ts` with what it
/// uses of `effect`.
const EMITTER: &str = include_str!("../emitter/emit.mjs");

/// The TypeScript of `schema`: `v<N>.ts` for each version, by its file
/// name, written by the `node` on the caller's `PATH`. A `node` that is
/// missing, that exits other than 0, or that writes what weir cannot read
/// is an error that names `node` and what it wrote on standard error.
pub fn typescript(schema: &Schema) -> Result<Files, GenerateError> {
    let folder = tempfile::tempdir().map_err(|error| {
        GenerateError(format!(
            "node: no folder could be made for the emitter: {error}"
        ))
    })?;
    let script = folder.path().join("emit.mjs");
    std::fs::write(&script, EMITTER).map_err(|error| {
        GenerateError(format!("node: the emitter could not be written: {error}"))
    })?;
    let mut child = Command::new("node")
        .arg(&script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| GenerateError(format!("node could not be run from PATH: {error}")))?;
    let input = documents(schema);
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| GenerateError("node took no input".into()))?;
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child
        .wait_with_output()
        .map_err(|error| GenerateError(format!("node did not end: {error}")))?;
    let written = writer.join();
    let stderr = one_line(&String::from_utf8_lossy(&output.stderr));
    if !output.status.success() {
        return Err(GenerateError(format!(
            "node ended with {}: {stderr}",
            output.status
        )));
    }
    if !matches!(written, Ok(Ok(()))) {
        return Err(GenerateError(format!(
            "node did not read the documents: {stderr}"
        )));
    }
    files(&output.stdout).ok_or_else(|| {
        GenerateError(format!(
            "node wrote what weir cannot read, where it writes each file by its name: {stderr}"
        ))
    })
}

/// The files the emitter writes, a JSON object of each file's text by its
/// name `v<N>.ts`.
fn files(stdout: &[u8]) -> Option<Files> {
    let Value::Object(members) = serde_json::from_slice(stdout).ok()? else {
        return None;
    };
    let mut files = Files::new();
    for (name, text) in members {
        let valid = name
            .strip_prefix('v')
            .and_then(|rest| rest.strip_suffix(".ts"))
            .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()));
        if !valid {
            return None;
        }
        files.insert(name, text.as_str()?.to_string());
    }
    Some(files)
}

/// What `node` wrote on standard error, on one line.
fn one_line(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        "it wrote nothing on standard error".into()
    } else {
        lines.join(" / ")
    }
}
