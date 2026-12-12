//! A remote's copy of its shared branches: one fetch brings the branches a
//! reader names, and every branch under the prefixes it names, into the
//! copy in one call, each counted by the stage's counted remote
//! (sluice-host-alone-fetches-and-only-when-an-act-asks).

use super::common::{git, refs, seed, Stage};
use weir_branch::read;

#[test]
fn several_branches_and_a_prefix_in_one_call() {
    let stage = Stage::new();
    let main = seed(&stage.remote, "l/main", &[("a", "a\n")], "a", "one@one");
    let one = seed(
        &stage.remote,
        "l/runner/one",
        &[("b", "b\n")],
        "b",
        "one@one",
    );
    let two = seed(
        &stage.remote,
        "l/runner/two",
        &[("c", "c\n")],
        "c",
        "one@one",
    );
    let remote = stage.counted("copy");
    assert!(
        !remote.cache().join("HEAD").exists(),
        "a fetch made the copy"
    );

    remote.fetch(&["l/main"], &["l/runner/"]).unwrap();

    assert_eq!(stage.calls(), ["upload-pack"]);
    assert!(remote.cache().join("HEAD").is_file(), "no copy made");
    assert_eq!(
        refs(remote.cache()),
        format!(
            "{main} refs/weir/l/main\n{one} refs/weir/l/runner/one\n{two} refs/weir/l/runner/two"
        )
    );
}

#[test]
fn a_named_branch_the_remote_lacks() {
    let stage = Stage::new();
    let main = seed(&stage.remote, "l/main", &[("a", "a\n")], "a", "one@one");
    let remote = stage.counted("copy");

    remote.fetch(&["l/main", "l/gone"], &[]).unwrap();

    assert_eq!(stage.calls(), ["upload-pack"]);
    assert_eq!(refs(remote.cache()), format!("{main} refs/weir/l/main"));
}

#[test]
fn a_branch_the_fetch_does_not_cover() {
    let stage = Stage::new();
    let main = seed(&stage.remote, "l/main", &[("a", "a\n")], "a", "one@one");
    let other = seed(&stage.remote, "other", &[("b", "b\n")], "b", "one@one");
    let remote = stage.counted("copy");
    remote.fetch(&["other"], &[]).unwrap();
    git(&stage.remote, &["update-ref", "-d", "refs/heads/other"]);

    remote.fetch(&["l/main"], &[]).unwrap();

    assert_eq!(stage.calls(), ["upload-pack", "upload-pack"]);
    assert_eq!(
        refs(remote.cache()),
        format!("{main} refs/weir/l/main\n{other} refs/weir/other")
    );
}

#[test]
fn a_fetch_of_nothing() {
    let stage = Stage::new();
    seed(&stage.remote, "l/main", &[("a", "a\n")], "a", "one@one");
    let remote = stage.counted("copy");

    remote.fetch(&[], &[]).unwrap();

    assert_eq!(stage.calls(), Vec::<String>::new());
    assert!(!remote.cache().join("HEAD").exists(), "a copy was made");
}

#[test]
fn the_branches_under_a_prefix() {
    let stage = Stage::new();
    seed(&stage.remote, "l/main", &[("a", "a\n")], "a", "one@one");
    seed(
        &stage.remote,
        "l/runner/two",
        &[("c", "c\n")],
        "c",
        "one@one",
    );
    seed(
        &stage.remote,
        "l/runner/one",
        &[("b", "b\n")],
        "b",
        "one@one",
    );
    let remote = stage.counted("copy");
    remote.fetch(&["l/main"], &["l/runner/"]).unwrap();

    let listed = remote.branches("l/runner/").unwrap();

    assert_eq!(listed, ["l/runner/one", "l/runner/two"]);
    assert_eq!(stage.calls(), ["upload-pack"]);
}

#[test]
fn a_copy_that_no_fetch_has_made() {
    let stage = Stage::new();
    seed(
        &stage.remote,
        "l/runner/one",
        &[("b", "b\n")],
        "b",
        "one@one",
    );
    let remote = stage.counted("copy");

    let listed = remote.branches("l/runner/").unwrap();

    assert_eq!(listed, Vec::<String>::new());
    assert!(!remote.cache().join("HEAD").exists(), "a copy was made");
    assert_eq!(stage.calls(), Vec::<String>::new());
}

#[test]
fn a_branch_deleted_on_the_remote() {
    let stage = Stage::new();
    seed(
        &stage.remote,
        "l/runner/one",
        &[("b", "b\n")],
        "b",
        "one@one",
    );
    seed(
        &stage.remote,
        "l/runner/two",
        &[("c", "c\n")],
        "c",
        "one@one",
    );
    let remote = stage.counted("copy");
    remote.fetch(&[], &["l/runner/"]).unwrap();
    assert_eq!(
        remote.branches("l/runner/").unwrap(),
        ["l/runner/one", "l/runner/two"]
    );
    git(
        &stage.remote,
        &["update-ref", "-d", "refs/heads/l/runner/two"],
    );

    remote.fetch(&[], &["l/runner/"]).unwrap();

    assert_eq!(remote.branches("l/runner/").unwrap(), ["l/runner/one"]);
    assert_eq!(read(&remote.branch("l/runner/two")).unwrap(), None);
}
