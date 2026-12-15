//! The calls a write makes to its remote, each counted by the stage's
//! counted remote: the push, and a fetch only after a refused push
//! (sluice-host-alone-fetches-and-only-when-an-act-asks,
//! a-write-lands-only-on-the-tip-it-was-checked-on).

use super::common::{ask, now, parents, seed, write_of, Stage};
use weir_branch::{write, Landed, Written};

fn landed(written: Written) -> Landed {
    match written {
        Written::Landed(landed) => landed,
        other => panic!("not landed: {other:?}"),
    }
}

#[test]
fn a_write_on_a_copy_at_the_remotes_tip() {
    let stage = Stage::new();
    let a = seed(
        &stage.remote,
        "inbox",
        &[("a", "a\n")],
        "start",
        "operator@one",
    );
    let remote = stage.counted("copy");
    remote.fetch(&["inbox"], &[]).unwrap();
    assert_eq!(stage.calls(), ["upload-pack"]);

    let landed = landed(
        write(
            &remote.branch("inbox"),
            &ask("add b", "operator@one", &now),
            |_| Ok(write_of(&[("b", "b\n")])),
        )
        .unwrap(),
    );

    assert_eq!(landed.on.as_deref(), Some(a.as_str()));
    assert_eq!(landed.tries, 1);
    assert_eq!(stage.tip(), Some(landed.commit));
    assert_eq!(stage.calls()[1..], ["receive-pack"]);
}

#[test]
fn a_write_on_a_copy_behind_its_remote() {
    let stage = Stage::new();
    let a = seed(
        &stage.remote,
        "inbox",
        &[("a", "a\n")],
        "start",
        "operator@one",
    );
    let remote = stage.counted("copy");
    remote.fetch(&["inbox"], &[]).unwrap();
    assert_eq!(stage.calls(), ["upload-pack"]);
    let b = seed(
        &stage.remote,
        "inbox",
        &[("b", "b\n")],
        "moved",
        "curation@two",
    );

    let mut formed_on = Vec::new();
    let landed = landed(
        write(
            &remote.branch("inbox"),
            &ask("add c", "operator@one", &now),
            |tip| {
                formed_on.push(tip.map(|tip| tip.commit().to_string()));
                Ok(write_of(&[("c", "c\n")]))
            },
        )
        .unwrap(),
    );

    assert_eq!(formed_on, [Some(a), Some(b.clone())]);
    assert_eq!(landed.tries, 2);
    assert_eq!(landed.on.as_deref(), Some(b.as_str()));
    assert_eq!(parents(&stage.remote, &landed.commit), [b]);
    // After the fetch before the write: the refused push, the one fetch
    // and the push that lands.
    assert_eq!(
        stage.calls()[1..],
        ["receive-pack", "upload-pack", "receive-pack"]
    );
}

#[test]
fn a_first_write_on_a_copy_that_no_fetch_has_made() {
    let stage = Stage::new();
    let remote = stage.counted("copy");
    assert!(
        !remote.cache().join("HEAD").exists(),
        "a fetch made the copy"
    );

    let landed = landed(
        write(
            &remote.branch("inbox"),
            &ask("add a", "operator@one", &now),
            |tip| {
                assert!(tip.is_none(), "a tip on a copy no fetch has made");
                Ok(write_of(&[("a", "a\n")]))
            },
        )
        .unwrap(),
    );

    assert!(remote.cache().join("HEAD").is_file(), "no copy made");
    assert_eq!(landed.on, None);
    assert_eq!(landed.tries, 1);
    assert!(parents(&stage.remote, &landed.commit).is_empty());
    assert_eq!(stage.tip(), Some(landed.commit));
    assert_eq!(stage.calls(), ["receive-pack"]);
}

#[test]
fn two_writes_in_turn_from_one_copy() {
    let stage = Stage::new();
    seed(
        &stage.remote,
        "inbox",
        &[("a", "a\n")],
        "start",
        "operator@one",
    );
    let remote = stage.counted("copy");
    remote.fetch(&["inbox"], &[]).unwrap();
    assert_eq!(stage.calls(), ["upload-pack"]);
    let branch = remote.branch("inbox");

    let first = landed(
        write(&branch, &ask("add b", "operator@one", &now), |_| {
            Ok(write_of(&[("b", "b\n")]))
        })
        .unwrap(),
    );
    let second = landed(
        write(&branch, &ask("add c", "operator@one", &now), |_| {
            Ok(write_of(&[("c", "c\n")]))
        })
        .unwrap(),
    );

    assert_eq!(second.on.as_deref(), Some(first.commit.as_str()));
    assert_eq!((first.tries, second.tries), (1, 1));
    assert_eq!(stage.tip(), Some(second.commit));
    assert_eq!(stage.calls()[1..], ["receive-pack", "receive-pack"]);
}
