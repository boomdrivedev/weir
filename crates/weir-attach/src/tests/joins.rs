//! Each drive's join at the host's attach, signed by its id key, and the
//! delete of a joined drive's key
//! (a-drive-keeps-the-id-it-was-made-with-for-life,
//! the-first-run-offers-to-join-each-drive-the-machine-keeps).

use std::path::Path;

use weir_drive_id::check_join;

use super::drives::{account, drive, written};
use super::id_key::random_id_key;
use super::MemoryIdKeys;
use crate::{
    forget_joined_id_keys, join_proofs, make_drive, AttachmentError, CannotJoin, IdKeyError,
    IdKeyName, IdKeyStore, OwnDrive,
};

/// Makes the drive `name` in `folder`, keeping its key in `store`.
fn made(folder: &Path, name: &str, store: &MemoryIdKeys) -> OwnDrive {
    make_drive(folder, name, &["example/notes".to_string()], store).unwrap()
}

/// The asks of `store` after the first `from`.
fn asks_after(store: &MemoryIdKeys, from: usize) -> Vec<String> {
    store.asks()[from..].to_vec()
}

#[test]
fn proofs_two_drives_of_the_host() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryIdKeys::default();
    let (work, home) = (
        made(scratch.path(), "work", &store),
        made(scratch.path(), "home", &store),
    );
    let joins = join_proofs(scratch.path(), "acct-1", &store).unwrap();
    let listed: Vec<(&str, Option<&str>)> = joins
        .iter()
        .map(|join| (join.drive.as_str(), join.name.as_deref()))
        .collect();
    assert_eq!(
        listed,
        [
            (work.id.as_str(), Some("work")),
            (home.id.as_str(), Some("home"))
        ]
    );
    for join in &joins {
        let proof = join.join.as_ref().unwrap();
        assert_eq!(proof.drive, join.drive);
        assert_eq!(
            check_join(&join.drive, "acct-1", &proof.key, &proof.proof),
            Ok(())
        );
    }
}

#[test]
fn proofs_drives_that_cannot_join() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryIdKeys::default();
    let work = made(scratch.path(), "work", &store);
    let text = std::fs::read_to_string(scratch.path().join("host.toml")).unwrap();
    let not_kept = "85cbd269-53b8-5d8a-a396-f3bf006cc1db";
    written(
        scratch.path(),
        "host.toml",
        &format!("{text}{}{}", drive("0193-c2", ""), drive(not_kept, "")),
    );
    let joins = join_proofs(scratch.path(), "acct-1", &store).unwrap();
    let found: Vec<(&str, Result<&str, &CannotJoin>)> = joins
        .iter()
        .map(|join| {
            let proof = join.join.as_ref().map(|proof| proof.drive.as_str());
            (join.drive.as_str(), proof)
        })
        .collect();
    assert_eq!(
        found,
        [
            (work.id.as_str(), Ok(work.id.as_str())),
            ("0193-c2", Err(&CannotJoin::NoHostDrive)),
            (not_kept, Err(&CannotJoin::NoKeyKept)),
        ]
    );
    // A key kept under the drive's name that gives another id.
    let another = random_id_key();
    let name = IdKeyName::of(&scratch.path().join("host.toml"), not_kept).unwrap();
    store.keep_id_key(&name, &another).unwrap();
    let joins = join_proofs(scratch.path(), "acct-1", &store).unwrap();
    assert_eq!(
        joins[2].join,
        Err(CannotJoin::AnotherKey {
            gives: another.id()
        })
    );
}

#[test]
fn proofs_a_drive_that_an_account_holds() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryIdKeys::default();
    let work = made(scratch.path(), "work", &store);
    account(scratch.path(), "acct-1", &drive(&work.id, ""));
    let from = store.asks().len();
    let joins = join_proofs(scratch.path(), "acct-1", &store).unwrap();
    assert_eq!(joins, []);
    assert_eq!(asks_after(&store, from), Vec::<String>::new());
}

#[test]
fn proofs_asks_that_are_refused() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryIdKeys::default();
    made(scratch.path(), "work", &store);
    let from = store.asks().len();
    let error = join_proofs(scratch.path(), "", &store).unwrap_err();
    assert!(
        matches!(error, IdKeyError::NoAct(weir_drive_id::NoAct::Empty)),
        "{error:?}"
    );
    assert!(error.to_string().contains("Account's id \"\""), "{error}");
    let other = tempfile::tempdir().unwrap();
    let path = written(
        other.path(),
        "host.toml",
        "format = \"weir-host-drives/2\"\n",
    );
    let error = join_proofs(other.path(), "acct-1", &store).unwrap_err();
    assert!(
        matches!(&error, IdKeyError::File(AttachmentError::Refused { path: at, .. }) if *at == path),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(words.contains(&path.display().to_string()), "{words}");
    assert!(words.contains("format"), "{words}");
    assert_eq!(asks_after(&store, from), Vec::<String>::new());
}

/// The name of the id key of `drive` in the host's own `host.toml` of
/// `folder`.
fn key_name(folder: &Path, drive: &str) -> IdKeyName {
    IdKeyName::of(&folder.join("host.toml"), drive).unwrap()
}

#[test]
fn forget_a_joined_drive() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryIdKeys::default();
    let (d1, d2) = (
        made(scratch.path(), "d1", &store),
        made(scratch.path(), "d2", &store),
    );
    account(scratch.path(), "acct-1", &drive(&d1.id, ""));
    let forgotten = forget_joined_id_keys(scratch.path(), &store).unwrap();
    assert_eq!(forgotten, std::slice::from_ref(&d1.id));
    assert_eq!(store.kept(&key_name(scratch.path(), &d1.id)), None);
    assert!(store.kept(&key_name(scratch.path(), &d2.id)).is_some());
}

#[test]
fn forget_a_drive_that_the_cloud_made() {
    let scratch = tempfile::tempdir().unwrap();
    account(
        scratch.path(),
        "acct-1",
        &drive("0193c2a0-7b4c-8d1e-9f2a-3b4c5d6e7f80", ""),
    );
    let store = MemoryIdKeys::default();
    let forgotten = forget_joined_id_keys(scratch.path(), &store).unwrap();
    assert_eq!(forgotten, Vec::<String>::new());
    assert_eq!(store.asks(), Vec::<String>::new());
}

#[test]
fn forget_a_second_delete() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryIdKeys::default();
    let d1 = made(scratch.path(), "d1", &store);
    account(scratch.path(), "acct-1", &drive(&d1.id, ""));
    assert_eq!(
        forget_joined_id_keys(scratch.path(), &store).unwrap(),
        std::slice::from_ref(&d1.id)
    );
    assert_eq!(
        forget_joined_id_keys(scratch.path(), &store).unwrap(),
        Vec::<String>::new()
    );
}
