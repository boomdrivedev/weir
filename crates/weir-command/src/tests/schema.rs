//! `weir schema gen` and `weir schema check` over a schema refused, or
//! given no output or no folder, and `weir schema check --stable` over git
//! repositories made in temporary folders, each git run of the tests' own
//! with the host's git configuration shut out: the command's `run`, in this
//! process, which runs no `node` on these paths
//! (a-released-schema-version-only-grows). `weir schema compare`,
//! `weir schema publish` and `weir schema published` over folders and bare
//! repositories reached at `file://` addresses, their refusals and their
//! usage each one table (weir-checks-and-publishes-each-schema-set,
//! wrong-input-is-one-table-of-cases-for-each-input).

use std::path::Path;

use super::common::{git, weir};

pub(super) fn text(bytes: &[u8]) -> &str {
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

/// A git repository in a temporary folder whose tag `v0.1.0` holds the
/// notes' schema at `schema`, and the schema's folder.
fn released() -> (tempfile::TempDir, std::path::PathBuf) {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    git(root, &["init", "-q", "-b", "main"]);
    let schema = root.join("schema");
    notes_schema(&schema, "a note written");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "the notes' schema"]);
    git(root, &["tag", "v0.1.0"]);
    (scratch, schema)
}

/// `weir schema check <schema> [extra...] --stable <revision>`.
fn stable_check(schema: &Path, extra: &[&str], revision: &str) -> super::common::Output {
    let mut args = vec!["schema", "check", schema.to_str().unwrap()];
    args.extend_from_slice(extra);
    args.extend(["--stable", revision]);
    weir(&args)
}

#[test]
fn stable_carried_versions_as_the_stable_release_held_them() {
    let (_scratch, schema) = released();
    let output = stable_check(&schema, &[], "v0.1.0");
    assert_eq!(text(&output.stderr), "");
    assert_eq!(text(&output.stdout), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn stable_a_carried_event_changed() {
    let (_scratch, schema) = released();
    notes_schema(&schema, "a note, written");
    let output = stable_check(&schema, &[], "v0.1.0");
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(
        lines,
        ["weir schema check: v1.NoteWritten: changed since the stable release v0.1.0"]
    );
    assert_eq!(text(&output.stdout), "");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn stable_a_carried_event_grown() {
    let (_scratch, schema) = released();
    std::fs::write(
        schema.join("v1/NoteWritten.schema.json"),
        r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "a note written",
  "x-permission": "note.write",
  "type": "object",
  "additionalProperties": false,
  "required": ["text"],
  "properties": {"text": {"type": "string"}, "summary": {"type": "string"}}
}
"#,
    )
    .unwrap();
    let output = stable_check(&schema, &[], "v0.1.0");
    assert_eq!(text(&output.stderr), "");
    assert_eq!(text(&output.stdout), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn stable_both_checks_fail() {
    let (scratch, schema) = released();
    notes_schema(&schema, "a note, written");
    let rust = scratch.path().join("events");
    let generated = weir(&[
        "schema",
        "gen",
        schema.to_str().unwrap(),
        "--rust",
        rust.to_str().unwrap(),
    ]);
    assert_eq!(
        generated.status.code(),
        Some(0),
        "{}",
        text(&generated.stderr)
    );
    let path = rust.join("v1.rs");
    let mut bytes = std::fs::read(&path).unwrap();
    let last = bytes.len() - 2;
    bytes[last] ^= 1;
    std::fs::write(&path, &bytes).unwrap();
    let output = stable_check(&schema, &["--rust", rust.to_str().unwrap()], "v0.1.0");
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("v1.rs"), "{lines:?}");
    assert_eq!(
        lines[1],
        "weir schema check: v1.NoteWritten: changed since the stable release v0.1.0"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn stable_a_schema_refused_with_stable() {
    let (_scratch, schema) = released();
    refused_schema(&schema);
    let output = stable_check(&schema, &[], "v0.1.0");
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("v1/NoteWritten.schema.json") && lines[0].contains("/x-permission"),
        "{lines:?}"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn stable_a_schema_in_no_repository() {
    let scratch = tempfile::tempdir().unwrap();
    let schema = scratch.path().join("schema");
    notes_schema(&schema, "a note written");
    let output = stable_check(&schema, &[], "v0.1.0");
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains(schema.to_str().unwrap()), "{lines:?}");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn stable_a_revision_the_repository_does_not_hold() {
    let (_scratch, schema) = released();
    let output = stable_check(&schema, &[], "v9.9.9");
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains(schema.to_str().unwrap()) && lines[0].contains("v9.9.9"),
        "{lines:?}"
    );
    assert_eq!(output.status.code(), Some(2));
}

// The schema set commands

pub(super) const NOTE: &str = "{\"type\": \"object\"}\n";
pub(super) const OTHER: &str = "{\"type\": \"string\"}\n";

/// A folder at `dir` holding `files`, each path with its text.
pub(super) fn set_folder(dir: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

#[test]
fn compare_each_stable_version_kept() {
    let scratch = tempfile::tempdir().unwrap();
    let stable = scratch.path().join("stable");
    let candidate = scratch.path().join("candidate");
    let kept = [
        ("stores/notes/v1/NoteWritten.schema.json", NOTE),
        ("stores/notes/v2/NoteWritten.schema.json", NOTE),
    ];
    set_folder(&stable, &kept);
    set_folder(&candidate, &kept);
    set_folder(
        &candidate,
        &[("stores/notes/v3/NoteWritten.schema.json", OTHER)],
    );
    let stable = stable.to_str().unwrap();

    let output = weir(&[
        "schema",
        "compare",
        "--stable",
        stable,
        candidate.to_str().unwrap(),
    ]);

    assert_eq!(text(&output.stderr), "");
    assert_eq!(
        text(&output.stdout),
        format!(
            "compared 2 versions of the stable set {stable}, and none changed other than by \
             growth\n"
        )
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn compare_a_stable_version_grown() {
    let scratch = tempfile::tempdir().unwrap();
    let stable = scratch.path().join("stable");
    let candidate = scratch.path().join("candidate");
    let kept = [("stores/notes/v1/NoteWritten.schema.json", NOTE)];
    set_folder(&stable, &kept);
    set_folder(&candidate, &kept);
    set_folder(
        &candidate,
        &[("stores/notes/v1/NoteArchived.schema.json", NOTE)],
    );
    let stable = stable.to_str().unwrap();

    let output = weir(&[
        "schema",
        "compare",
        "--stable",
        stable,
        candidate.to_str().unwrap(),
    ]);

    assert_eq!(text(&output.stderr), "");
    assert_eq!(
        text(&output.stdout),
        format!(
            "compared 1 version of the stable set {stable}, and none changed other than by \
             growth\n\
             stores/notes: version 1 grew by the event v1.NoteArchived\n"
        )
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn compare_a_stable_event_changed() {
    let scratch = tempfile::tempdir().unwrap();
    let stable = scratch.path().join("stable");
    let candidate = scratch.path().join("candidate");
    set_folder(
        &stable,
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
    );
    set_folder(
        &candidate,
        &[("stores/notes/v1/NoteWritten.schema.json", OTHER)],
    );
    let stable = stable.to_str().unwrap();

    let output = weir(&[
        "schema",
        "compare",
        "--stable",
        stable,
        candidate.to_str().unwrap(),
    ]);

    assert_eq!(text(&output.stdout), "");
    assert_eq!(
        text(&output.stderr),
        format!(
            "weir schema compare: stores/notes: v1.NoteWritten: changed since the stable set \
             {stable}\n"
        )
    );
    assert_eq!(output.status.code(), Some(1));
}

/// The event `v4.Declared` of a store of policies, as a stable set holds
/// it: each installation of its array holds `applied_by`, an object or
/// null, and an `address` it does not require.
fn declared() -> serde_json::Value {
    serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "A policy a landing declares",
        "x-permission": "policy.publish",
        "type": "object",
        "additionalProperties": false,
        "required": ["repository", "installations", "at"],
        "properties": {
            "repository": {"$ref": "shared.schema.json#/$defs/repository"},
            "installations": {
                "description": "Each installation the policy declares.",
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["installation", "applied_by"],
                    "properties": {
                        "installation": {"$ref": "shared.schema.json#/$defs/installation"},
                        "applied_by": {
                            "description": "What runs the installation's apply.",
                            "type": ["object", "null"],
                            "additionalProperties": false,
                            "required": ["by", "name"],
                            "properties": {
                                "by": {"type": "string", "enum": ["ci", "kind", "schedule"]},
                                "name": {"type": "string", "minLength": 1}
                            }
                        },
                        "address": {"type": "string", "pattern": "^https://\\S+$"}
                    }
                }
            },
            "at": {"type": "string", "format": "date-time"}
        }
    })
}

/// The shared definitions of version 4 of the store of policies, as a
/// stable set holds them: `source` is an object.
fn policies_shared() -> serde_json::Value {
    serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": {
            "repository": {"type": "string", "pattern": "^[^/A-Z]+/[^/A-Z]+$"},
            "installation": {"type": "string", "minLength": 1},
            "source": {
                "type": "object",
                "additionalProperties": false,
                "required": ["seam"],
                "properties": {"seam": {"type": "string", "enum": ["store", "build"]}}
            }
        }
    })
}

/// The members of the schema at `pointer` in `value`.
fn members<'a>(
    value: &'a mut serde_json::Value,
    pointer: &str,
) -> &'a mut serde_json::Map<String, serde_json::Value> {
    value.pointer_mut(pointer).unwrap().as_object_mut().unwrap()
}

const APPLIED_BY: &str = "/properties/installations/items/properties/applied_by";

#[test]
fn compare_a_stable_events_objects_grown_or_changed() {
    // Each case: what it does to `v4.Declared` and to the version's shared
    // definitions, and the growth it gives, or none where it is a change
    // (a-released-schema-version-only-grows).
    type Edit = fn(&mut serde_json::Value, &mut serde_json::Value);
    let cases: [(&str, Edit, Option<&str>); 6] = [
        (
            "an optional property added inside an object of an array",
            |event, _| {
                members(event, &format!("{APPLIED_BY}/properties"))
                    .insert("machine".into(), serde_json::json!({"type": "string"}));
            },
            Some("the property `installations[].applied_by.machine` of v4.Declared"),
        ),
        (
            "an optional property added inside an object of a shared definition",
            |_, shared| {
                members(shared, "/$defs/source/properties").insert(
                    "profile".into(),
                    serde_json::json!({"type": "string", "minLength": 1}),
                );
            },
            Some("the property `profile` of the shared definition `source`"),
        ),
        (
            "a property added inside an object, and its `required` names it",
            |event, _| {
                members(event, &format!("{APPLIED_BY}/properties"))
                    .insert("machine".into(), serde_json::json!({"type": "string"}));
                event
                    .pointer_mut(&format!("{APPLIED_BY}/required"))
                    .unwrap()
                    .as_array_mut()
                    .unwrap()
                    .push(serde_json::json!("machine"));
            },
            None,
        ),
        (
            "a nested property removed",
            |event, _| {
                members(event, "/properties/installations/items/properties").remove("address");
            },
            None,
        ),
        (
            "a nested property's type changed",
            |event, _| {
                members(event, &format!("{APPLIED_BY}/properties/name"))
                    .insert("type".into(), serde_json::json!("integer"));
            },
            None,
        ),
        (
            "a nested bound tightened",
            |event, _| {
                members(event, &format!("{APPLIED_BY}/properties/name"))
                    .insert("minLength".into(), serde_json::json!(2));
            },
            None,
        ),
    ];
    let file = |value: &serde_json::Value| serde_json::to_string_pretty(value).unwrap() + "\n";
    let mut wrong = Vec::new();
    for (case, edit, growth) in cases {
        let scratch = tempfile::tempdir().unwrap();
        let stable = scratch.path().join("stable");
        let candidate = scratch.path().join("candidate");
        let (event, shared) = (declared(), policies_shared());
        set_folder(
            &stable,
            &[
                ("stores/policies/v4/Declared.schema.json", &file(&event)),
                ("stores/policies/v4/shared.schema.json", &file(&shared)),
            ],
        );
        let (mut event, mut shared) = (event, shared);
        edit(&mut event, &mut shared);
        set_folder(
            &candidate,
            &[
                ("stores/policies/v4/Declared.schema.json", &file(&event)),
                ("stores/policies/v4/shared.schema.json", &file(&shared)),
            ],
        );
        let stable = stable.to_str().unwrap();

        let output = weir(&[
            "schema",
            "compare",
            "--stable",
            stable,
            candidate.to_str().unwrap(),
        ]);

        let said = (
            text(&output.stdout).to_string(),
            text(&output.stderr).to_string(),
            output.status.code(),
        );
        let says = match growth {
            Some(growth) => (
                format!(
                    "compared 1 version of the stable set {stable}, and none changed other \
                     than by growth\nstores/policies: version 4 grew by {growth}\n"
                ),
                String::new(),
                Some(0),
            ),
            None => (
                String::new(),
                format!(
                    "weir schema compare: stores/policies: v4.Declared: changed since the \
                     stable set {stable}\n"
                ),
                Some(1),
            ),
        };
        if said != says {
            wrong.push(format!("{case}: {said:?}, not {says:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn compare_a_folder_it_cannot_read() {
    let scratch = tempfile::tempdir().unwrap();
    let candidate = scratch.path().join("candidate");
    set_folder(
        &candidate,
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
    );
    let missing = scratch.path().join("missing");

    let output = weir(&[
        "schema",
        "compare",
        "--stable",
        missing.to_str().unwrap(),
        candidate.to_str().unwrap(),
    ]);

    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains(missing.to_str().unwrap()), "{lines:?}");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn repositories_refused() {
    let scratch = tempfile::tempdir().unwrap();
    let candidate = scratch.path().join("candidate");
    set_folder(
        &candidate,
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
    );
    let candidate = candidate.to_str().unwrap();
    let neither = |repository: &str| {
        format!(
            "the repository `{repository}` is neither `<owner>/<name>` on GitHub \
             nor a git address holding `://`"
        )
    };
    let cases = [
        ("schemas", neither("schemas")),
        ("a/b/c", neither("a/b/c")),
        ("../schemas", neither("../schemas")),
        (
            "https://user:secret@example.invalid/schemas.git",
            "the remote's address `https://user@example.invalid/schemas.git` holds a password: \
             a remote is reached through git's credential helpers"
                .to_string(),
        ),
    ];
    for (repository, words) in cases {
        let stable = format!("{repository}@stable");
        for (command, args) in [
            (
                "schema compare",
                vec!["schema", "compare", "--stable", &stable, candidate],
            ),
            (
                "schema publish",
                vec![
                    "schema",
                    "publish",
                    "--repository",
                    repository,
                    "--branch",
                    "beta",
                    "--version",
                    "v1.9.0",
                    "--index",
                    "sha256:ab12",
                    "--asked-by",
                    "a test",
                    candidate,
                ],
            ),
            (
                "schema published",
                vec![
                    "schema",
                    "published",
                    "--repository",
                    repository,
                    "--branch",
                    "beta",
                ],
            ),
        ] {
            let output = weir(&args);
            assert_eq!(
                text(&output.stderr),
                format!("weir {command}: {words}\n"),
                "{command} {repository}"
            );
            assert!(!text(&output.stderr).contains("secret"));
            assert_eq!(text(&output.stdout), "", "{command} {repository}");
            assert_eq!(output.status.code(), Some(2), "{command} {repository}");
        }
    }
}

#[test]
fn githubs_repository() {
    assert_eq!(
        crate::repository_address("boomdrivedev/schemas"),
        Ok("https://github.com/boomdrivedev/schemas.git".to_string())
    );
}

/// A bare repository at `remote.git` in `scratch`, and its address.
pub(super) fn bare_remote(scratch: &Path) -> (std::path::PathBuf, String) {
    git(scratch, &["init", "-q", "--bare", "remote.git"]);
    let remote = scratch.join("remote.git");
    let address = format!("file://{}", remote.display());
    (remote, address)
}

/// Lands `files` on `branch` of the bare repository `remote` as one whole
/// write whose message is `what`, as another machine would; gives the
/// commit.
pub(super) fn land(remote: &Path, branch: &str, files: &[(&str, &str)], what: &str) -> String {
    land_by(remote, branch, files, what, &time::OffsetDateTime::now_utc)
}

/// [`land`], the commit dated by `clock`.
fn land_by(
    remote: &Path,
    branch: &str,
    files: &[(&str, &str)],
    what: &str,
    clock: &dyn Fn() -> time::OffsetDateTime,
) -> String {
    let files: weir_branch::Files = files
        .iter()
        .map(|(path, text)| (path.to_string(), text.to_string()))
        .collect();
    let ask = weir_branch::Ask {
        what,
        who: "another machine",
        bound: None,
        stale_after: std::time::Duration::from_secs(60),
        clock,
    };
    match weir_branch::write_whole(&weir_branch::Branch::local(branch, remote), &ask, |_| {
        Ok(files.clone())
    }) {
        Ok(weir_branch::Written::Landed(landed)) => landed.commit,
        other => panic!("not landed: {other:?}"),
    }
}

#[test]
fn compare_the_head_of_a_remotes_stable_branch() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let files = [("stores/notes/v1/NoteWritten.schema.json", NOTE)];
    let a = land(
        &remote,
        "stable",
        &files,
        "publish the schema set of v1.8.3 from the index sha256:0a0a",
    );
    let candidate = scratch.path().join("candidate");
    set_folder(&candidate, &files);
    set_folder(
        &candidate,
        &[("stores/notes/v2/NoteWritten.schema.json", OTHER)],
    );

    let output = weir(&[
        "schema",
        "compare",
        "--stable",
        &format!("{address}@stable"),
        candidate.to_str().unwrap(),
    ]);

    assert_eq!(text(&output.stderr), "");
    assert_eq!(
        text(&output.stdout),
        format!(
            "compared 1 version of the stable set {address}@stable at {a}, and none changed \
             other than by growth\n"
        )
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn compare_a_remote_with_no_stable_branch() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let files = [("stores/notes/v1/NoteWritten.schema.json", NOTE)];
    land(
        &remote,
        "beta",
        &files,
        "publish the schema set of v1.8.3 from the index sha256:0a0a",
    );
    let candidate = scratch.path().join("candidate");
    set_folder(&candidate, &files);

    let output = weir(&[
        "schema",
        "compare",
        "--stable",
        &format!("{address}@stable"),
        candidate.to_str().unwrap(),
    ]);

    assert_eq!(text(&output.stderr), "");
    assert_eq!(
        text(&output.stdout),
        format!(
            "compared no version of the stable set {address}@stable, \
             which the remote does not hold, and none changed other than by growth\n"
        )
    );
    assert_eq!(output.status.code(), Some(0));
}

/// What git printed in the bare repository `remote`, trimmed.
pub(super) fn git_out(remote: &Path, args: &[&str]) -> String {
    let mut command = std::process::Command::new("git");
    command.arg("--git-dir").arg(remote).args(args);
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
    let output = command.output().expect("git ran");
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// The commit `branch` of `remote` stands at, or none.
pub(super) fn remote_tip(remote: &Path, branch: &str) -> Option<String> {
    let listed = git_out(
        remote,
        &[
            "for-each-ref",
            "--format=%(objectname)",
            &format!("refs/heads/{branch}"),
        ],
    );
    (!listed.is_empty()).then_some(listed)
}

/// `weir schema publish` of the set in `folder` onto `branch` of the
/// remote at `address`, as `v1.9.0` from the index `sha256:ab12`.
fn publish_folder(address: &str, branch: &str, folder: &Path) -> super::common::Output {
    weir(&[
        "schema",
        "publish",
        "--repository",
        address,
        "--branch",
        branch,
        "--version",
        "v1.9.0",
        "--index",
        "sha256:ab12",
        "--asked-by",
        "a test",
        folder.to_str().unwrap(),
    ])
}

const BEFORE: &str = "publish the schema set of v1.8.3 from the index sha256:0a0a";

#[test]
fn publish_a_set_published_to_beta() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let folder = scratch.path().join("set");
    set_folder(
        &folder,
        &[
            ("stores/notes/v1/NoteWritten.schema.json", NOTE),
            ("LICENSE", "a licence\n"),
        ],
    );

    let output = publish_folder(&address, "beta", &folder);

    assert_eq!(text(&output.stderr), "");
    let commit = remote_tip(&remote, "beta").expect("beta made");
    assert_eq!(
        text(&output.stdout),
        format!("published v1.9.0 onto beta as {commit}\n")
    );
    assert_eq!(
        git_out(&remote, &["ls-tree", "-r", "--name-only", &commit]),
        "LICENSE\nstores/notes/v1/NoteWritten.schema.json"
    );
    assert_eq!(
        git_out(&remote, &["log", "-1", "--format=%s", &commit]),
        "publish the schema set of v1.9.0 from the index sha256:ab12"
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn publish_the_same_set_published_again() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let folder = scratch.path().join("set");
    set_folder(
        &folder,
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
    );
    let first = publish_folder(&address, "beta", &folder);
    assert_eq!(first.status.code(), Some(0), "{}", text(&first.stderr));
    let commit = remote_tip(&remote, "beta").expect("beta made");

    let output = publish_folder(&address, "beta", &folder);

    assert_eq!(text(&output.stderr), "");
    assert_eq!(
        text(&output.stdout),
        format!("beta already holds v1.9.0 at {commit}\n")
    );
    assert_eq!(remote_tip(&remote, "beta"), Some(commit));
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn publish_a_stable_version_changed() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let a = land(
        &remote,
        "stable",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        BEFORE,
    );
    let changed = [("stores/notes/v1/NoteWritten.schema.json", OTHER)];
    land(&remote, "beta", &changed, BEFORE);
    let folder = scratch.path().join("set");
    set_folder(&folder, &changed);

    let output = publish_folder(&address, "stable", &folder);

    assert_eq!(
        text(&output.stderr),
        format!(
            "weir schema publish: stores/notes: v1.NoteWritten: changed since the stable set \
             stable at {a}\n"
        )
    );
    assert_eq!(text(&output.stdout), "");
    assert_eq!(remote_tip(&remote, "stable"), Some(a));
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn publish_a_version_that_no_beta_set_held() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let held = [("stores/notes/v1/NoteWritten.schema.json", NOTE)];
    land(&remote, "beta", &held, BEFORE);
    let a = land(&remote, "stable", &held, BEFORE);
    let folder = scratch.path().join("set");
    set_folder(&folder, &held);
    set_folder(
        &folder,
        &[("stores/notes/v3/NoteWritten.schema.json", NOTE)],
    );

    let output = publish_folder(&address, "stable", &folder);

    assert_eq!(
        text(&output.stderr),
        "weir schema publish: stores/notes: version 3: no set of the beta branch held it \
         with these files\n"
    );
    assert_eq!(text(&output.stdout), "");
    assert_eq!(remote_tip(&remote, "stable"), Some(a));
    assert_eq!(output.status.code(), Some(1));
}

/// `weir schema published` of `branch` of the remote at `address`.
fn published_of(address: &str, branch: &str) -> super::common::Output {
    weir(&[
        "schema",
        "published",
        "--repository",
        address,
        "--branch",
        branch,
    ])
}

#[test]
fn published_the_version_a_branch_holds() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    land(
        &remote,
        "beta",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        "publish the schema set of v1.9.0 from the index sha256:ab12",
    );

    let output = published_of(&address, "beta");

    assert_eq!(text(&output.stderr), "");
    assert_eq!(text(&output.stdout), "v1.9.0\n");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn published_a_branch_the_remote_lacks() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    land(
        &remote,
        "beta",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        BEFORE,
    );

    let output = published_of(&address, "stable");

    assert_eq!(text(&output.stderr), "");
    assert_eq!(text(&output.stdout), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn published_a_head_that_no_publish_made() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let commit = land(
        &remote,
        "beta",
        &[("LICENSE", "a licence\n")],
        "add the license",
    );

    let output = published_of(&address, "beta");

    assert_eq!(
        text(&output.stderr),
        format!(
            "weir schema published: the commit {commit} is no publish of a schema set: \
             its message begins `add the license`\n"
        )
    );
    assert_eq!(text(&output.stdout), "");
    assert_eq!(output.status.code(), Some(1));
}

/// `weir schema published --json` of `branch` of the remote at `address`.
fn published_json_of(address: &str, branch: &str) -> super::common::Output {
    weir(&[
        "schema",
        "published",
        "--repository",
        address,
        "--branch",
        branch,
        "--json",
    ])
}

/// The one line of standard output, parsed as JSON: its `version`,
/// `index`, `commit` and `at`, and none of its keys besides.
fn answer(output: &super::common::Output) -> [serde_json::Value; 4] {
    let out = text(&output.stdout);
    let line = out.strip_suffix('\n').expect("a line");
    assert!(!line.contains('\n'), "more than one line: {out:?}");
    let serde_json::Value::Object(mut answer) = serde_json::from_str(line).expect("JSON") else {
        panic!("no JSON object: {line}");
    };
    let values = ["version", "index", "commit", "at"].map(|key| {
        answer
            .remove(key)
            .unwrap_or_else(|| panic!("no `{key}`: {line}"))
    });
    assert!(answer.is_empty(), "keys besides: {line}");
    values
}

#[test]
fn published_the_answer_of_a_branch() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let made = time::OffsetDateTime::parse(
        "2026-12-15T10:00:00Z",
        &time::format_description::well_known::Rfc3339,
    )
    .unwrap();
    let commit = land_by(
        &remote,
        "beta",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        "publish the schema set of v1.9.0 from the index sha256:ab12",
        &|| made,
    );

    let output = published_json_of(&address, "beta");

    assert_eq!(text(&output.stderr), "");
    assert_eq!(
        answer(&output),
        [
            serde_json::json!("v1.9.0"),
            serde_json::json!("sha256:ab12"),
            serde_json::json!(commit),
            serde_json::json!("2026-12-15T10:00:00Z"),
        ]
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn published_the_answer_for_a_branch_the_remote_lacks() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    land(
        &remote,
        "beta",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        BEFORE,
    );

    let output = published_json_of(&address, "stable");

    assert_eq!(text(&output.stderr), "");
    assert_eq!(answer(&output), [const { serde_json::Value::Null }; 4]);
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn published_the_answer_for_a_head_that_no_publish_made() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let commit = land(
        &remote,
        "beta",
        &[("LICENSE", "a licence\n")],
        "add the license",
    );

    let output = published_json_of(&address, "beta");

    assert_eq!(
        text(&output.stderr),
        format!(
            "weir schema published: the commit {commit} is no publish of a schema set: \
             its message begins `add the license`\n"
        )
    );
    assert_eq!(text(&output.stdout), "");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn published_a_remote_that_cannot_be_fetched() {
    let scratch = tempfile::tempdir().unwrap();
    let address = format!("file://{}", scratch.path().join("missing").display());

    let output = published_of(&address, "beta");

    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with(&format!(
            "weir schema published: the fetch of `beta` from `{address}` failed: "
        )),
        "{lines:?}"
    );
    assert_eq!(text(&output.stdout), "");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn set_commands_usage() {
    let publish = |leave_out: &str| {
        let mut args = vec!["schema", "publish"];
        for (option, value) in [
            ("--repository", "boomdrivedev/schemas"),
            ("--branch", "beta"),
            ("--version", "v1.9.0"),
            ("--index", "sha256:ab12"),
            ("--asked-by", "a test"),
        ] {
            if option != leave_out {
                args.extend([option, value]);
            }
        }
        if leave_out != "<folder>" {
            args.push("set");
        }
        args
    };
    let mut cases: Vec<(String, Vec<&str>)> = vec![
        (
            "compare with no --stable".to_string(),
            vec!["schema", "compare", "candidate"],
        ),
        (
            "published with no --branch".to_string(),
            vec![
                "schema",
                "published",
                "--repository",
                "boomdrivedev/schemas",
            ],
        ),
        (
            "published onto main".to_string(),
            vec![
                "schema",
                "published",
                "--repository",
                "boomdrivedev/schemas",
                "--branch",
                "main",
            ],
        ),
        (
            "compare with no folder".to_string(),
            vec![
                "schema",
                "compare",
                "--stable",
                "boomdrivedev/schemas@stable",
            ],
        ),
        (
            "compare with --stable and no set".to_string(),
            vec!["schema", "compare", "candidate", "--stable"],
        ),
        (
            "compare with an option it does not take".to_string(),
            vec![
                "schema",
                "compare",
                "--stable",
                "stable",
                "candidate",
                "--branch",
                "beta",
            ],
        ),
        (
            "compare with two folders".to_string(),
            vec!["schema", "compare", "--stable", "stable", "one", "two"],
        ),
        (
            "published with no --repository".to_string(),
            vec!["schema", "published", "--branch", "beta"],
        ),
        (
            "published with a folder".to_string(),
            vec![
                "schema",
                "published",
                "--repository",
                "boomdrivedev/schemas",
                "--branch",
                "beta",
                "set",
            ],
        ),
        (
            "publish onto main".to_string(),
            vec![
                "schema",
                "publish",
                "--repository",
                "boomdrivedev/schemas",
                "--branch",
                "main",
                "--version",
                "v1.9.0",
                "--index",
                "sha256:ab12",
                "--asked-by",
                "a test",
                "set",
            ],
        ),
        (
            "publish with --version twice".to_string(),
            vec![
                "schema",
                "publish",
                "--repository",
                "boomdrivedev/schemas",
                "--branch",
                "beta",
                "--version",
                "v1.9.0",
                "--version",
                "v1.9.1",
                "--index",
                "sha256:ab12",
                "--asked-by",
                "a test",
                "set",
            ],
        ),
    ];
    for leave_out in [
        "--repository",
        "--branch",
        "--version",
        "--index",
        "--asked-by",
        "<folder>",
    ] {
        cases.push((format!("publish with no {leave_out}"), publish(leave_out)));
    }
    let mut old_option = publish("--index");
    old_option.splice(old_option.len() - 1.., ["--digest", "sha256:ab12", "set"]);
    cases.push(("The digest under its old option".to_string(), old_option));
    let mut publish_json = publish("");
    publish_json.push("--json");
    cases.push(("publish with --json".to_string(), publish_json));
    cases.push((
        "compare with --json".to_string(),
        vec![
            "schema",
            "compare",
            "--stable",
            "stable",
            "candidate",
            "--json",
        ],
    ));
    cases.push((
        "published with --json twice".to_string(),
        vec![
            "schema",
            "published",
            "--json",
            "--repository",
            "boomdrivedev/schemas",
            "--branch",
            "beta",
            "--json",
        ],
    ));
    for (case, args) in cases {
        let output = weir(&args);
        assert_eq!(
            (output.status.code(), text(&output.stderr)),
            (Some(2), crate::usage().as_str()),
            "{case}"
        );
        assert_eq!(text(&output.stdout), "", "{case}");
    }
}
