//! `weir check` reads a declaration: the command's `run`, in this process,
//! against the kind format's fixtures, each fixture's bytes the same after
//! as before (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).

use super::common::{weir, Output};
use std::path::{Path, PathBuf};

/// `weir check <path>`, run on a file that is the same bytes after it.
fn check(path: &Path) -> Output {
    let before = std::fs::read(path).unwrap();
    let output = weir(&["check", path.to_str().unwrap()]);
    assert_eq!(std::fs::read(path).unwrap(), before, "{}", path.display());
    output
}

/// A fixture of the kind format's crate.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../weir-kinds/tests/fixtures")
        .join(name)
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

#[test]
fn stages_that_a_person_ends_are_listed() {
    // (a-stages-end-takes-the-policy-auto-or-manual).
    let output = check(&fixture("study.toml"));
    assert_eq!(
        text(&output.stdout),
        "study@1\n  gather: commits\n  talk: manual\n  rule: claims, manual\n"
    );
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn an_elaboration_kind_is_listed() {
    let output = check(&fixture("bump.toml"));
    assert_eq!(
        text(&output.stdout),
        "bump@2\n  code: commits\n  review: manual\n"
    );
    assert_eq!(output.status.code(), Some(0));

    let output = check(&fixture("elaboration.toml"));
    assert_eq!(
        text(&output.stdout),
        "writeback@1\n  write: committed:books/conclusion.md\n  elaboration\n"
    );
    assert_eq!(output.status.code(), Some(0));

    let output = check(&fixture("elaboration-ending.toml"));
    assert_eq!(text(&output.stdout), "");
    let stderr = text(&output.stderr);
    assert!(
        stderr.starts_with("kinds.writeback.elaboration.ending: "),
        "{stderr}"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_kind_that_lands_with_no_stages_is_listed() {
    let output = check(&fixture("lands-with-no-stages.toml"));
    assert_eq!(text(&output.stdout), "train@1\n  lands with no stages\n");
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn a_kind_of_each_format_that_says_what_it_lands_as() {
    // (flume-lands-a-place-under-its-title-and-its-kinds-type).
    let output = check(&fixture("lands-as.toml"));
    assert_eq!(
        text(&output.stdout),
        "change@1\n  lands as feat\n  code: commits\n\
         persona@1\n  title Persona test\n  lands as feat\n  landing fix acme/fix@1\n\
         \x20 region main from done: done (final)\n"
    );
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn a_kind_that_names_its_fix_is_listed() {
    // The fix is the landing fix
    // (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
    let output = check(&fixture("names-its-fix.toml"));
    assert_eq!(
        text(&output.stdout),
        "train@1\n  lands with no stages\n  landing fix acme/fix@1\n  landing fixes at most 2\n"
    );
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn a_statechart_kind_is_listed() {
    let output = check(&fixture("persona.toml"));
    assert_eq!(
        text(&output.stdout),
        "bump@2\n  code: commits\n  review: manual\n\
         persona@1\n  title Persona test\n\
         \x20 region stages from build: build, dropped (final), passed (final), stopped, test\n"
    );
    assert_eq!(text(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn a_declaration_that_is_refused() {
    let output = check(&fixture("two-deliverables.toml"));
    assert_eq!(text(&output.stdout), "");
    assert_eq!(
        text(&output.stderr),
        "kinds.bump.stages[0].deliverables: names 2 deliverables, and a stage has exactly one\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn every_problem_of_the_kinds_is_named() {
    let output = check(&fixture("two-faults.toml"));
    assert_eq!(text(&output.stdout), "");
    assert_eq!(
        text(&output.stderr),
        "kinds.bare.stages: is missing, and a kind declares its stages: one or more, \
         or none as `stages = []` where it lands\n\
         kinds.bump.stages[1].prompt: is missing, and every stage has a prompt\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn an_elaboration_section_is_checked_too() {
    let output = check(&fixture("elaboration-shapes.toml"));
    assert_eq!(text(&output.stdout), "");
    let fields: Vec<_> = text(&output.stderr)
        .lines()
        .map(|line| line.split_once(": ").unwrap().0)
        .collect();
    assert_eq!(
        fields,
        [
            "kinds.scalar.elaboration",
            "kinds.shapes.elaboration.inputs",
            "kinds.shapes.elaboration.conclusion",
            "kinds.shapes.elaboration.ending",
            "kinds.shapes.elaboration.transcripts",
            "kinds.shapes.elaboration.lands",
        ]
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn text_that_is_not_toml_is_refused_where_it_fails() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("not-toml.toml");
    std::fs::write(&path, "[[kinds.bump.stages]]\nname = \"code\"\nprompt = \n").unwrap();
    let output = check(&path);
    assert_eq!(text(&output.stdout), "");
    let stderr = text(&output.stderr);
    assert!(stderr.starts_with("line 3, column 10: "), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_file_it_cannot_read_is_named() {
    let path = fixture("no-such-declaration.toml");
    let output = weir(&["check", path.to_str().unwrap()]);
    assert_eq!(text(&output.stdout), "");
    let stderr = text(&output.stderr);
    assert!(
        stderr.starts_with(&format!("weir check: {}: ", path.display())),
        "{stderr}"
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(!path.exists());
}
