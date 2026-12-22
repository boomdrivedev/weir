//! The make of a host's drive: its id key kept and read back, and its
//! table added after the text of the host's own `host.toml`; a make that
//! cannot finish leaves no drive and no key
//! (a-drive-keeps-the-id-it-was-made-with-for-life,
//! host-toml-lists-every-drive-the-host-keeps).

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::drives::{account, drive, ids, written};
use super::id_key::random_id_key;
use super::MemoryIdKeys;
use crate::{
    make_drive, read_host_drives, read_own_drives, AttachmentError, IdKeyError, IdKeyName, OwnDrive,
};

/// The repositories of a drive the tests make.
fn notes() -> Vec<String> {
    vec!["example/notes".to_string()]
}

/// The name of the id key of `drive` in the host's own `host.toml` of
/// `folder`.
fn key_name(folder: &Path, drive: &str) -> IdKeyName {
    IdKeyName::of(&folder.join("host.toml"), drive).unwrap()
}

/// Every entry of `folder`, with the bytes of each file, in order.
fn held(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut entries: Vec<(PathBuf, Vec<u8>)> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let bytes = std::fs::read(&path).unwrap_or_default();
            (path, bytes)
        })
        .collect();
    entries.sort();
    entries
}

#[test]
fn make_a_drive_made_in_an_empty_folder() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryIdKeys::default();
    let made = make_drive(scratch.path(), "work", &notes(), &store).unwrap();
    let kept = store.kept(&key_name(scratch.path(), &made.id)).unwrap();
    assert_eq!(kept.id(), made.id);
    assert_eq!(
        made,
        OwnDrive {
            id: kept.id(),
            name: Some("work".into()),
            repositories: notes(),
        }
    );
    let text = std::fs::read_to_string(scratch.path().join("host.toml")).unwrap();
    assert_eq!(
        text,
        format!(
            "format = \"weir-host-drives/1\"\n\n[[drives]]\nid = \"{}\"\nname = \"work\"\nrepositories = [\"example/notes\"]\n",
            made.id
        )
    );
    let own = read_own_drives(&scratch.path().join("host.toml"))
        .unwrap()
        .unwrap();
    assert_eq!(own.drives, std::slice::from_ref(&made));
    assert_eq!(
        store.asks(),
        [format!("keep {}", made.id), format!("read {}", made.id)]
    );
}

#[test]
fn make_a_drive_made_beside_the_files_own_text() {
    let scratch = tempfile::tempdir().unwrap();
    let before = format!(
        "# The host's own drives, kept by hand.\n\
         format = \"weir-host-drives/1\"\n\
         default_drive = \"home\"\n\
         {}\n\
         [example]\n\
         colour = \"blue\"",
        drive(
            "home",
            "name = \"home\"\nrepositories = [\"example/home\"]\n"
        )
    );
    written(scratch.path(), "host.toml", &before);
    let store = MemoryIdKeys::default();
    let made = make_drive(scratch.path(), "work", &notes(), &store).unwrap();
    let after = std::fs::read_to_string(scratch.path().join("host.toml")).unwrap();
    assert!(after.starts_with(&before), "{after}");
    assert!(
        after[before.len()..].contains(&format!("[[drives]]\nid = \"{}\"\n", made.id)),
        "{after}"
    );
    let listed = read_host_drives(scratch.path()).unwrap();
    assert_eq!(ids(&listed), ["home", made.id.as_str()]);
    assert_eq!(listed.default_drive.as_deref(), Some("home"));
    let own = read_own_drives(&scratch.path().join("host.toml"))
        .unwrap()
        .unwrap();
    assert_eq!(
        own.tools
            .get("example")
            .and_then(|table| table.get("colour")),
        Some(&toml::Value::String("blue".into()))
    );
}

#[test]
fn make_makes_at_once() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryIdKeys::default();
    let made: Vec<OwnDrive> = std::thread::scope(|scope| {
        let makes: Vec<_> = (0..8)
            .map(|index| {
                let (folder, store) = (scratch.path(), &store);
                scope.spawn(move || {
                    make_drive(folder, &format!("drive-{index}"), &notes(), store).unwrap()
                })
            })
            .collect();
        makes.into_iter().map(|make| make.join().unwrap()).collect()
    });
    let own = read_own_drives(&scratch.path().join("host.toml"))
        .unwrap()
        .unwrap();
    assert_eq!(own.drives.len(), 8);
    for drive in &made {
        assert!(own.drives.contains(drive), "{drive:?} is not listed");
        let kept = store.kept(&key_name(scratch.path(), &drive.id)).unwrap();
        assert_eq!(kept.id(), drive.id);
    }
    assert_eq!(store.count(), 8);
}

#[test]
fn make_a_file_that_does_not_read() {
    let scratch = tempfile::tempdir().unwrap();
    let before = "format = \"weir-host-drives/2\"\n";
    let path = written(scratch.path(), "host.toml", before);
    let store = MemoryIdKeys::default();
    let error = make_drive(scratch.path(), "work", &notes(), &store).unwrap_err();
    assert!(
        matches!(&error, IdKeyError::File(AttachmentError::Refused { path: at, .. }) if *at == path),
        "{error:?}"
    );
    assert!(error.to_string().contains("format"), "{error}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    assert_eq!(store.asks(), Vec::<String>::new());
}

#[test]
fn make_a_name_that_a_listed_drive_has() {
    let scratch = tempfile::tempdir().unwrap();
    account(scratch.path(), "acct-1", &drive("d1", "name = \"work\"\n"));
    let store = MemoryIdKeys::default();
    let error = make_drive(scratch.path(), "work", &notes(), &store).unwrap_err();
    assert!(
        matches!(&error, IdKeyError::NameTaken { name, drive } if name == "work" && drive == "d1"),
        "{error:?}"
    );
    assert!(error.to_string().contains("work"), "{error}");
    assert!(!scratch.path().join("host.toml").exists());
    assert_eq!(store.asks(), Vec::<String>::new());
}

#[test]
fn make_a_store_that_does_not_give_the_key_back() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryIdKeys::giving_back(random_id_key());
    let error = make_drive(scratch.path(), "work", &notes(), &store).unwrap_err();
    let IdKeyError::NotGivenBack { drive } = &error else {
        panic!("{error:?}");
    };
    assert!(error.to_string().contains("credential store"), "{error}");
    assert!(!scratch.path().join("host.toml").exists());
    assert_eq!(store.kept(&key_name(scratch.path(), drive)), None);
    assert_eq!(
        store.asks(),
        [
            format!("keep {drive}"),
            format!("read {drive}"),
            format!("delete {drive}")
        ]
    );
}

#[test]
fn make_a_file_that_cannot_be_written() {
    let scratch = tempfile::tempdir().unwrap();
    let folder = scratch.path().join("config");
    let path = written(&folder, "host.toml", "format = \"weir-host-drives/1\"\n");
    let before = held(&folder);
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).unwrap();
    let store = MemoryIdKeys::default();
    let made = make_drive(&folder, "work", &notes(), &store);
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    let error = made.unwrap_err();
    assert!(
        matches!(&error, IdKeyError::File(AttachmentError::Io { path: at, .. }) if *at == path),
        "{error:?}"
    );
    assert!(
        error.to_string().contains(&path.display().to_string()),
        "{error}"
    );
    assert_eq!(held(&folder), before);
    assert_eq!(store.count(), 0);
    assert!(store.asks().last().unwrap().starts_with("delete "));
}
