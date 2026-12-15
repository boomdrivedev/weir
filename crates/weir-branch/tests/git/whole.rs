//! The whole write: one commit whose tree holds exactly the files its
//! caller gives, formed, checked and landed as every write is, for a
//! branch whose every commit is one whole artifact
//! (a-write-is-one-commit-pushed-with-its-expected-tip,
//! a-write-lands-only-on-the-tip-it-was-checked-on).

use std::cell::RefCell;

use super::common::{
    all_commits, ask, fetch, files, left_in, now, parents, seed, working, working_state, write_of,
    Stage,
};
use weir_branch::{write_whole, Branch, Files, Landed, Nothing, WriteError, Written};

fn landed(written: Written) -> Landed {
    match written {
        Written::Landed(landed) => landed,
        other => panic!("not landed: {other:?}"),
    }
}

#[test]
fn a_whole_write_holds_only_its_own_files() {
    let folder = tempfile::tempdir().unwrap();
    let git_dir = working(folder.path(), "tree", &[("README", "a working tree\n")]);
    let tree = folder.path().join("tree");
    let a = seed(
        &git_dir,
        "sets",
        &[
            ("sets/a.json", "{\"a\": 1}\n"),
            ("sets/old.json", "{}\n"),
            ("LICENSE", "a licence\n"),
        ],
        "start",
        "operator@one",
    );
    let before = working_state(&tree);

    let given = write_of(&[
        ("sets/a.json", "{\"a\": 2}\n"),
        ("sets/b.json", "{\"b\": 1}\n"),
    ]);
    let landed = landed(
        write_whole(
            &Branch::local("sets", &git_dir),
            &ask("publish a set", "operator@one", &now),
            |_| Ok(given.clone()),
        )
        .unwrap(),
    );

    assert_eq!(landed.on.as_deref(), Some(a.as_str()));
    assert_eq!(parents(&git_dir, &landed.commit), vec![a]);
    assert_eq!(files(&git_dir, &landed.commit), given);
    assert_eq!(working_state(&tree), before, "the working tree changed");
    assert!(
        left_in(&git_dir, "weir-index").is_empty(),
        "a temporary index was left"
    );
}

#[test]
fn a_whole_write_on_a_moved_branch() {
    let stage = Stage::new();
    let a = seed(
        &stage.remote,
        "inbox",
        &[("sets/a.json", "a\n")],
        "start",
        "operator@one",
    );
    let branch = stage.branch("cache");
    fetch(&branch);
    // Another machine's write lands after the copy's fetch.
    let b = seed(
        &stage.remote,
        "inbox",
        &[("sets/b.json", "b\n")],
        "moved",
        "curation@two",
    );

    let formed_on = RefCell::new(Vec::new());
    let landed = landed(
        write_whole(
            &branch,
            &ask("publish a set", "operator@one", &now),
            |tip| {
                let at = tip.expect("a tip").commit().to_string();
                formed_on.borrow_mut().push(at.clone());
                Ok(write_of(&[("sets/formed.json", &format!("{at}\n"))]))
            },
        )
        .unwrap(),
    );

    assert_eq!(*formed_on.borrow(), [a, b.clone()]);
    assert_eq!(landed.tries, 2);
    assert_eq!(landed.on.as_deref(), Some(b.as_str()));
    assert_eq!(parents(&stage.remote, &landed.commit), vec![b.clone()]);
    assert_eq!(
        files(&stage.remote, &landed.commit),
        write_of(&[("sets/formed.json", &format!("{b}\n"))])
    );
    assert_eq!(stage.tip(), Some(landed.commit));
}

#[test]
fn a_whole_write_whose_paths_collide() {
    let stage = Stage::new();
    let a = seed(
        &stage.remote,
        "inbox",
        &[("sets/old.json", "old\n")],
        "start",
        "operator@one",
    );
    let branch = stage.branch("cache");
    fetch(&branch);

    let refused = write_whole(&branch, &ask("publish a set", "operator@one", &now), |_| {
        Ok(write_of(&[("sets/a", "a\n"), ("sets/a/b.json", "b\n")]))
    })
    .unwrap_err();

    match &refused {
        WriteError::Path { at, path, .. } => {
            assert_eq!(at.as_deref(), Some(a.as_str()));
            assert_eq!(path, "sets/a");
        }
        other => panic!("not refused as a path: {other:?}"),
    }
    assert!(refused.to_string().contains("`sets/a`"), "{refused}");
    assert_eq!(stage.tip(), Some(a.clone()));
    assert_eq!(all_commits(&stage.remote), vec![a]);
}

#[test]
fn a_whole_write_with_nothing_to_write() {
    let stage = Stage::new();
    let a = seed(
        &stage.remote,
        "inbox",
        &[("sets/a.json", "a\n")],
        "start",
        "operator@one",
    );
    let branch = stage.branch("cache");
    fetch(&branch);

    let written = write_whole(
        &branch,
        &ask("publish a set", "operator@one", &now),
        |tip| {
            assert_eq!(tip.expect("a tip").commit(), a);
            Ok(Files::new())
        },
    )
    .unwrap();

    assert_eq!(
        written,
        Written::Nothing(Nothing {
            at: Some(a.clone()),
            tries: 1,
            broke: None,
        })
    );
    assert_eq!(stage.tip(), Some(a.clone()));
    assert_eq!(all_commits(&stage.cache("cache")), vec![a]);
}
