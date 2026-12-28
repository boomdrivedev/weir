//! The tree id is git's id of the tracked files as they are on disk.

use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::{git, Scratch};

/// The id after `change`, which is another than before it, and the one that
/// a commit of the changed files has.
fn holds_after(scratch: &Scratch, change: impl FnOnce()) {
    let before = scratch.tree_id();
    change();
    let after = scratch.tree_id();
    assert_ne!(after, before);
    scratch.commit("the change");
    assert_eq!(after, scratch.heads_tree());
}

#[test]
fn tree_id_a_clean_checkout() {
    let scratch = Scratch::checkout();
    assert_eq!(scratch.tree_id(), scratch.heads_tree());
}

#[test]
fn tree_id_two_commits_of_the_same_files() {
    let scratch = Scratch::checkout();
    let (first, id) = (
        git(&scratch.root(), &["rev-parse", "HEAD"]),
        scratch.tree_id(),
    );
    scratch.commit("the same files");
    assert_ne!(git(&scratch.root(), &["rev-parse", "HEAD"]), first);
    assert_eq!(scratch.tree_id(), id);
}

#[test]
fn tree_id_a_changed_file() {
    let scratch = Scratch::checkout();
    holds_after(&scratch, || scratch.write("README.md", "Another tool.\n"));
}

/// The file's time and the index's are one second, and git is told to
/// compare no other time, as it compares on a disk that keeps whole
/// seconds. So the file's size and time say that nothing changed, and only
/// the index's own time says that they cannot be trusted.
#[test]
fn tree_id_a_change_of_the_same_length_in_the_same_second() {
    let scratch = Scratch::checkout();
    let root = scratch.root();
    let second = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    let set = |path: &Path| {
        let file = File::options().append(true).open(path).unwrap();
        file.set_modified(second).unwrap();
    };
    git(&root, &["config", "core.trustCTime", "false"]);
    git(&root, &["config", "core.checkStat", "minimal"]);
    let file = root.join("README.md");
    scratch.write("README.md", "aaaa");
    set(&file);
    scratch.commit("four letters");

    holds_after(&scratch, || {
        scratch.write("README.md", "bbbb");
        set(&file);
        set(&root.join(".git/index"));
    });
}

#[test]
fn tree_id_a_deleted_file() {
    let scratch = Scratch::checkout();
    holds_after(&scratch, || {
        fs::remove_file(scratch.root().join("README.md")).unwrap();
    });
}

#[test]
fn tree_id_a_new_file_and_an_ignored_one() {
    let scratch = Scratch::checkout();
    let id = scratch.tree_id();
    scratch.write("new.md", "New.\n");
    assert_eq!(scratch.tree_id(), id, "a file that is not added counts");

    // A file that git tracks and `.gitignore` names counts, changed too.
    scratch.write(".gitignore", "kept\n");
    scratch.write("kept", "Kept.\n");
    git(&scratch.root(), &["add", "--force", ".gitignore", "kept"]);
    scratch.commit("an ignored file");
    assert_eq!(scratch.tree_id(), scratch.heads_tree());
    holds_after(&scratch, || scratch.write("kept", "Changed.\n"));
}

#[test]
fn tree_id_a_folder_below_the_root() {
    let scratch = Scratch::checkout();
    scratch.write("README.md", "Another tool.\n");
    let mut build = scratch.build();
    build.folder = scratch.root().join("crates/tool");
    assert_eq!(build.tree_id().unwrap(), scratch.tree_id());
}
