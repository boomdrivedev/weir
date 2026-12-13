//! A branch's history, read from its copy with no call to the remote, each
//! counted by the stage's counted remote
//! (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).

use super::common::{ask, now, seed, write_of, Stage};
use weir_branch::{history, write, Written};

#[test]
fn three_writes() {
    let stage = Stage::new();
    let remote = stage.counted("copy");
    let branch = remote.branch("inbox");
    let mut landed = Vec::new();
    for n in 1..=3 {
        let written = write(&branch, &ask(&format!("add {n}"), "a test", &now), |_| {
            Ok(write_of(&[("inbox/n.txt", &format!("{n}\n"))]))
        })
        .unwrap();
        let Written::Landed(write) = written else {
            panic!("not landed: {written:?}");
        };
        landed.push(write.commit);
    }
    let calls = stage.calls();

    let read = history(&branch).unwrap();

    assert_eq!(stage.calls(), calls, "the read called the remote");
    let commits: Vec<&str> = read.iter().map(|tip| tip.commit()).collect();
    let newest_first: Vec<&str> = landed.iter().rev().map(String::as_str).collect();
    assert_eq!(commits, newest_first);
    for (tip, n) in read.iter().zip([3, 2, 1]) {
        assert_eq!(
            tip.file("inbox/n.txt").unwrap(),
            Some(format!("{n}\n")),
            "{}",
            tip.commit()
        );
    }
}

#[test]
fn a_branch_that_does_not_exist() {
    let stage = Stage::new();
    seed(&stage.remote, "other", &[("a", "a\n")], "start", "a test");
    let remote = stage.counted("copy");
    assert!(history(&remote.branch("inbox")).unwrap().is_empty());
    assert_eq!(stage.calls(), Vec::<String>::new());

    remote.fetch(&["other"], &[]).unwrap();
    let calls = stage.calls();

    assert!(history(&remote.branch("inbox")).unwrap().is_empty());
    assert_eq!(stage.calls(), calls, "the read called the remote");
}
