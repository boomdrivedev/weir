//! Reading a branch at one tip, on a remote and on a branch with no
//! remote. A branch on a remote is read from its copy, with no call to
//! the remote (sluice-host-alone-fetches-and-only-when-an-act-asks).

use std::path::Path;

use super::common::{
    ask, at, bare, fetch, git, git_with, land_raw, now, refs, seed, tip, write_of, Stage,
};
use weir_branch::{read, write, Branch, Step, Written};

fn remote_branch(folder: &Path, remote: &Path) -> Branch {
    Branch::remote(
        "inbox",
        folder.join("cache"),
        remote.to_str().expect("a UTF-8 path"),
    )
}

/// Each kind of branch over the bare repository `repo`: through a cache of
/// its own, and as a branch with no remote.
fn both(folder: &Path, repo: &Path) -> [Branch; 2] {
    [remote_branch(folder, repo), Branch::local("inbox", repo)]
}

#[test]
fn a_tip_read_stays_readable() {
    let folder = tempfile::tempdir().unwrap();
    let repo = bare(folder.path(), "repo.git");
    for branch in both(folder.path(), &repo) {
        let a = seed(
            &repo,
            "inbox",
            &[
                ("inbox/moves/moves.rec", "format: weir-move/1\n"),
                ("README", "an inbox\n"),
            ],
            "start",
            "operator@one",
        );
        fetch(&branch);
        let at_a = read(&branch).unwrap().expect("a tip");
        assert_eq!(at_a.commit(), a);

        let b = seed(
            &repo,
            "inbox",
            &[
                (
                    "inbox/moves/moves.rec",
                    "format: weir-move/1\n\nformat: weir-move/1\n",
                ),
                ("inbox/items/x/item.rec", "format: weir-item/1\n"),
            ],
            "moved",
            "curation@two",
        );
        fetch(&branch);

        assert_eq!(
            at_a.file("inbox/moves/moves.rec").unwrap().as_deref(),
            Some("format: weir-move/1\n")
        );
        assert_eq!(at_a.file("inbox/items/x/item.rec").unwrap(), None);
        let under_inbox = at_a.files("inbox/").unwrap();
        assert_eq!(
            under_inbox.keys().collect::<Vec<_>>(),
            ["inbox/moves/moves.rec"]
        );
        assert_eq!(at_a.files("").unwrap().len(), 2);

        assert_eq!(read(&branch).unwrap().expect("a tip").commit(), b);
        assert_eq!(tip(&repo, "inbox"), Some(b));
        // The next kind of branch starts from none.
        git(&repo, &["update-ref", "-d", "refs/heads/inbox"]);
    }
}

#[test]
fn a_branch_that_does_not_exist() {
    let folder = tempfile::tempdir().unwrap();
    let repo = bare(folder.path(), "repo.git");
    seed(&repo, "other", &[("a", "a\n")], "start", "operator@one");
    let before = refs(&repo);
    for branch in both(folder.path(), &repo) {
        assert_eq!(read(&branch).unwrap(), None, "{branch:?}");
        assert_eq!(refs(&repo), before);
    }
    assert!(!folder.path().join("cache").exists(), "a copy was made");
}

#[test]
fn a_copy_behind_its_remote() {
    let stage = Stage::new();
    let a = seed(
        &stage.remote,
        "inbox",
        &[("a", "a\n")],
        "start",
        "operator@one",
    );
    let branch = stage.branch("copy");
    fetch(&branch);
    let b = seed(
        &stage.remote,
        "inbox",
        &[("b", "b\n")],
        "moved",
        "curation@two",
    );

    assert_eq!(read(&branch).unwrap().expect("a tip").commit(), a);
    fetch(&branch);
    assert_eq!(read(&branch).unwrap().expect("a tip").commit(), b);
}

#[test]
fn a_copy_that_no_fetch_has_made() {
    let stage = Stage::new();
    seed(
        &stage.remote,
        "inbox",
        &[("a", "a\n")],
        "start",
        "operator@one",
    );
    let remote = stage.counted("copy");

    assert_eq!(read(&remote.branch("inbox")).unwrap(), None);

    assert!(!remote.cache().join("HEAD").exists(), "a copy was made");
    assert_eq!(stage.calls(), Vec::<String>::new());
}

#[test]
fn a_file_that_is_not_utf8_is_named() {
    let folder = tempfile::tempdir().unwrap();
    let repo = bare(folder.path(), "repo.git");
    land_raw(
        &repo,
        "inbox",
        &[
            (b"inbox/latin1.txt", b"caf\xe9\n"),
            (b"inbox/ok.txt", b"ok\n"),
        ],
        "start",
        "operator@one",
    );
    for branch in both(folder.path(), &repo) {
        fetch(&branch);
        let at = read(&branch).unwrap().unwrap();
        let error = at.file("inbox/latin1.txt").unwrap_err();
        assert_eq!(error.path, "inbox/latin1.txt");
        assert!(error.reason.contains("not UTF-8"), "{error}");
        let error = at.files("inbox/").unwrap_err();
        assert_eq!(error.path, "inbox/latin1.txt");
        assert_eq!(at.file("inbox/ok.txt").unwrap().as_deref(), Some("ok\n"));
    }
}

#[test]
fn a_path_that_is_not_utf8_is_named() {
    let folder = tempfile::tempdir().unwrap();
    let repo = bare(folder.path(), "repo.git");
    land_raw(
        &repo,
        "inbox",
        &[(b"inbox/caf\xe9.txt", b"text\n")],
        "start",
        "operator@one",
    );
    let at = read(&Branch::local("inbox", &repo)).unwrap().unwrap();
    let error = at.files("").unwrap_err();
    assert!(error.path.starts_with("inbox/caf"), "{error}");
    assert!(error.reason.contains("not UTF-8"), "{error}");
}

#[test]
fn a_folder_is_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let repo = bare(folder.path(), "repo.git");
    seed(
        &repo,
        "inbox",
        &[("inbox/a/b", "b\n")],
        "start",
        "operator@one",
    );
    let at = read(&Branch::local("inbox", &repo)).unwrap().unwrap();
    let error = at.file("inbox/a").unwrap_err();
    assert!(error.reason.contains("folder"), "{error}");
    assert!(at.file("../x").is_err());
}

#[test]
fn a_repository_that_is_not_one_fails_the_read() {
    let folder = tempfile::tempdir().unwrap();
    let failure = read(&Branch::local("inbox", folder.path().join("none"))).unwrap_err();
    assert_eq!(failure.step, Step::Read);
    // A copy whose `HEAD` file is no repository's.
    let copy = folder.path().join("cache");
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::write(copy.join("HEAD"), "this is no repository\n").unwrap();
    let failure = read(&remote_branch(
        folder.path(),
        &folder.path().join("none.git"),
    ))
    .unwrap_err();
    assert_eq!(failure.step, Step::Read, "{failure}");
}

#[test]
fn a_writes_message_read_back() {
    let stage = Stage::new();
    let remote = stage.counted("copy");
    let branch = remote.branch("inbox");
    let written = write(&branch, &ask("add a record", "a test", &now), |_| {
        Ok(write_of(&[("inbox/a.txt", "a\n")]))
    })
    .unwrap();
    let Written::Landed(landed) = written else {
        panic!("not landed: {written:?}");
    };
    let calls = stage.calls();

    let at = read(&branch).unwrap().expect("a tip");
    assert_eq!(at.commit(), landed.commit);
    assert_eq!(at.message().unwrap(), "add a record\n\nAsked-by: a test\n");
    assert_eq!(stage.calls(), calls, "the read called the remote");
}

#[test]
fn a_writes_time_read_back() {
    let stage = Stage::new();
    let remote = stage.counted("copy");
    let branch = remote.branch("inbox");
    let clock = || at("2026-12-15T10:00:00Z");
    let written = write(&branch, &ask("add a record", "a test", &clock), |_| {
        Ok(write_of(&[("inbox/a.txt", "a\n")]))
    })
    .unwrap();
    let Written::Landed(landed) = written else {
        panic!("not landed: {written:?}");
    };
    let calls = stage.calls();

    let tip = read(&branch).unwrap().expect("a tip");
    assert_eq!(tip.commit(), landed.commit);
    assert_eq!(tip.time().unwrap(), at("2026-12-15T10:00:00Z"));
    assert_eq!(stage.calls(), calls, "the read called the remote");
}

#[test]
fn a_commit_made_at_another_offset() {
    let folder = tempfile::tempdir().unwrap();
    let repo = bare(folder.path(), "repo.git");
    let tree = git_with(&repo, &["mktree"], &[], Some(b""));
    let date = "2026-12-15T11:00:00+01:00";
    let commit = git_with(
        &repo,
        &[
            "commit-tree",
            "--no-gpg-sign",
            &tree,
            "-m",
            "made elsewhere",
        ],
        &[
            ("GIT_AUTHOR_NAME", "a test"),
            ("GIT_AUTHOR_EMAIL", ""),
            ("GIT_AUTHOR_DATE", date),
            ("GIT_COMMITTER_NAME", "a test"),
            ("GIT_COMMITTER_EMAIL", ""),
            ("GIT_COMMITTER_DATE", date),
        ],
        None,
    );
    git(&repo, &["update-ref", "refs/heads/inbox", &commit]);

    let tip = read(&Branch::local("inbox", &repo))
        .unwrap()
        .expect("a tip");
    let time = tip.time().unwrap();
    assert_eq!(time, at(date));
    assert_eq!(time.offset(), time::UtcOffset::from_hms(1, 0, 0).unwrap());
    assert_eq!(time, at("2026-12-15T10:00:00Z"));
}
