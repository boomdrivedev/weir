//! The revision the binary names in place of any version, chosen over git
//! repositories made in temporary folders: a given one, else the commit of
//! the checkout's HEAD, else `unknown`, and the files whose change builds
//! the line again
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
//! They run git, and start no `weir` process
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

#[path = "../../build/revision.rs"]
mod revision;

use std::fs;
use std::path::{Path, PathBuf};

use super::common::git;

/// A repository in a temporary folder on the branch `main`, with one
/// commit.
fn checkout() -> tempfile::TempDir {
    let scratch = tempfile::tempdir().unwrap();
    git(scratch.path(), &["init", "-q", "-b", "main"]);
    commit(scratch.path(), "the first commit");
    scratch
}

/// An empty commit in `dir`'s checkout, and its full id.
fn commit(dir: &Path, message: &str) -> String {
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
    git(dir, &["rev-parse", "HEAD"])
}

/// Each path made canonical, so that a temporary folder behind a link
/// compares as itself.
fn canonical(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths
        .into_iter()
        .map(|path| fs::canonicalize(&path).unwrap_or(path))
        .collect()
}

/// Each file the build watches in `dir`'s checkout, and what it holds,
/// `None` where it is missing.
fn held(dir: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    revision::watched(dir)
        .into_iter()
        .map(|path| {
            let bytes = fs::read(&path).ok();
            (path, bytes)
        })
        .collect()
}

/// Whether the build runs again after `before`: a file it watched is
/// missing, or holds something else now.
fn runs_again(before: &[(PathBuf, Option<Vec<u8>>)]) -> bool {
    before
        .iter()
        .any(|(path, bytes)| bytes.is_none() || fs::read(path).ok() != *bytes)
}

/// `step` in `dir`'s checkout builds the line again, and the line then
/// names the commit that HEAD names.
fn builds_again(dir: &Path, step: impl FnOnce()) {
    let before = held(dir);
    step();
    assert!(
        runs_again(&before),
        "the step wrote none of the files the build watches: {before:?}"
    );
    assert_eq!(
        revision::chosen(None, dir),
        git(dir, &["rev-parse", "HEAD"])
    );
}

#[test]
fn revision_a_build_in_a_checkout() {
    let scratch = checkout();
    let head = git(scratch.path(), &["rev-parse", "HEAD"]);
    assert_eq!(head.len(), 40, "{head}");
    assert_eq!(revision::chosen(None, scratch.path()), head);
    // The build runs in the crate's folder, below the checkout's root.
    let crate_dir = scratch.path().join("crates/weir");
    fs::create_dir_all(&crate_dir).unwrap();
    assert_eq!(revision::chosen(None, &crate_dir), head);
}

#[test]
fn revision_a_revision_given() {
    let scratch = checkout();
    let first = git(scratch.path(), &["rev-parse", "HEAD"]);
    let second = commit(scratch.path(), "the second commit");
    assert_ne!(first, second);
    assert_eq!(revision::chosen(Some(&first), scratch.path()), first);
}

#[test]
fn revision_an_empty_revision_given() {
    let scratch = checkout();
    let head = git(scratch.path(), &["rev-parse", "HEAD"]);
    assert_eq!(revision::chosen(Some(""), scratch.path()), head);
}

#[test]
fn revision_no_checkout() {
    let scratch = tempfile::tempdir().unwrap();
    assert_eq!(revision::head(scratch.path()), None);
    assert_eq!(revision::chosen(None, scratch.path()), "unknown");
}

/// HEAD names a branch wherever git holds it: as a file of its own, packed
/// with no file, which the build watches as missing and so runs again each
/// time, and in a linked worktree.
#[test]
fn revision_a_commit_on_the_branch_builds_the_line_again() {
    let scratch = checkout();
    let dir = scratch.path();
    assert_eq!(
        canonical(revision::watched(dir)),
        canonical(vec![
            dir.join(".git/HEAD"),
            dir.join(".git/refs/heads/main")
        ])
    );

    builds_again(dir, || {
        commit(dir, "the second commit");
    });
    git(dir, &["branch", "other", "HEAD~1"]);
    builds_again(dir, || {
        git(dir, &["checkout", "-q", "other"]);
    });
    let main = git(dir, &["rev-parse", "main"]);
    builds_again(dir, || {
        git(dir, &["reset", "-q", "--hard", &main]);
    });

    git(dir, &["pack-refs", "--all"]);
    assert!(
        held(dir).iter().any(|(_, bytes)| bytes.is_none()),
        "the build watches no missing file: {:?}",
        held(dir)
    );
    builds_again(dir, || {
        commit(dir, "the commit after the packing");
    });

    let linked = tempfile::tempdir().unwrap();
    let unit = linked.path().join("unit");
    git(
        dir,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "unit",
            unit.to_str().unwrap(),
            "main",
        ],
    );
    assert_eq!(revision::watched(&unit).len(), 2);
    builds_again(&unit, || {
        commit(&unit, "the linked worktree's commit");
    });
}

#[test]
fn revision_a_detached_head() {
    let scratch = checkout();
    let dir = scratch.path();
    git(dir, &["checkout", "-q", "--detach"]);
    assert_eq!(
        canonical(revision::watched(dir)),
        canonical(vec![dir.join(".git/HEAD")])
    );
    builds_again(dir, || {
        commit(dir, "a detached commit");
    });
}
