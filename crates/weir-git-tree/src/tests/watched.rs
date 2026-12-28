//! The build script runs again at a commit and at an edit of the program's
//! files alone.

use std::fs;
use std::path::{Path, PathBuf};

use super::{git, Scratch};

/// The paths that a build in `folder` watches: its program's files, and not
/// the documents among them.
fn watched(scratch: &Scratch, folder: &Path) -> Vec<PathBuf> {
    let mut build = scratch.build();
    build.folder = folder.to_path_buf();
    let lines = build.lines(&["crates", ":(exclude)*.md"]).unwrap();
    lines
        .iter()
        .filter_map(|line| line.strip_prefix("cargo:rerun-if-changed="))
        .map(PathBuf::from)
        .collect()
}

/// What a path holds: a file its bytes, a folder what each of its entries
/// holds, by name. Cargo reads a folder whole too.
#[derive(Debug, PartialEq)]
enum Held {
    Missing,
    File(Vec<u8>),
    Folder(Vec<(PathBuf, Held)>),
}

fn held(path: &Path) -> Held {
    if path.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .map(|path| (path.clone(), held(&path)))
            .collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        return Held::Folder(entries);
    }
    fs::read(path).map_or(Held::Missing, Held::File)
}

/// Whether `step` changes a file that a build in `folder` watches, each of
/// which is there before it.
fn runs_again(scratch: &Scratch, folder: &Path, step: impl FnOnce()) -> bool {
    let before: Vec<(PathBuf, Held)> = watched(scratch, folder)
        .into_iter()
        .map(|path| (path.clone(), held(&path)))
        .collect();
    assert!(before.len() > 1, "{before:?}");
    assert!(
        before.iter().all(|(_, held)| *held != Held::Missing),
        "{before:?}"
    );
    step();
    before.iter().any(|(path, was)| held(path) != *was)
}

#[test]
fn watched_an_edit_of_a_document() {
    let scratch = Scratch::checkout();
    scratch.write("crates/tool/notes.md", "Notes.\n");
    git(&scratch.root(), &["add", "crates"]);
    scratch.commit("a document among the code");
    assert!(!runs_again(&scratch, &scratch.root(), || {
        scratch.write("README.md", "Another tool.\n");
        scratch.write("crates/tool/notes.md", "Other notes.\n");
    }));
}

#[test]
fn watched_an_edit_of_code() {
    let scratch = Scratch::checkout();
    assert!(runs_again(&scratch, &scratch.root(), || {
        scratch.write("crates/tool/main.rs", "fn main() { /* edited */ }\n");
    }));
}

/// Each way that git can hold what HEAD names, with HEAD's log and in a
/// checkout that keeps none.
#[test]
fn watched_a_move_of_head() {
    for logged in [true, false] {
        let scratch = Scratch::checkout();
        let root = scratch.root();
        if !logged {
            git(&root, &["config", "core.logAllRefUpdates", "false"]);
            fs::remove_dir_all(root.join(".git/logs")).unwrap();
        }
        let git = |args: &[&str]| {
            git(&root, args);
        };
        let commit = || scratch.commit("the same files");
        let moves = |what: &str, step: &dyn Fn()| {
            assert!(
                runs_again(&scratch, &root, step),
                "{what}, logged: {logged}"
            );
        };

        moves("a commit on a branch in a file", &commit);
        git(&["pack-refs", "--all"]);
        assert!(!root.join(".git/refs/heads/main").exists());
        moves("a commit on a packed branch", &commit);
        moves("a checkout", &|| git(&["checkout", "-q", "-b", "other"]));
        moves("a reset", &|| git(&["reset", "-q", "--hard", "HEAD~1"]));
        git(&["checkout", "-q", "--detach"]);
        moves("a commit at a detached HEAD", &commit);

        let linked = scratch.0.path().join("linked");
        git(&[
            "worktree",
            "add",
            "-q",
            "-b",
            "linked",
            linked.to_str().unwrap(),
        ]);
        assert!(
            runs_again(&scratch, &linked, || {
                super::git(&linked, &["commit", "-q", "--allow-empty", "-m", "linked"]);
            }),
            "a commit in a linked checkout, logged: {logged}"
        );
    }
}

#[test]
fn watched_no_file_that_is_missing() {
    let scratch = Scratch::checkout();
    let root = scratch.root();
    scratch.write("crates/tool/gone.rs", "// Gone.\n");
    git(&root, &["add", "crates"]);
    scratch.commit("a second file");
    let two = watched(&scratch, &root).len();
    fs::remove_file(root.join("crates/tool/gone.rs")).unwrap();
    git(&root, &["pack-refs", "--all"]);

    let paths = watched(&scratch, &root);

    assert_eq!(paths.len(), two - 1);
    assert!(paths.iter().all(|path| path.exists()), "{paths:?}");
}
