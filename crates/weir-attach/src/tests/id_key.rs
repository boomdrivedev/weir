//! The name of a drive's id key in the host's credential store: the
//! drive's id and the path of the host's own `host.toml`
//! (a-hosts-key-is-kept-under-the-path-of-its-host-toml,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive).

use std::path::Path;

use weir_drive_id::DriveIdKey;

use super::key::RFC_8032_SECRET;
use crate::{id_key_store_for, IdKeyError, IdKeyName, KeyError};

/// The id of the drive of RFC 8032's first test key.
pub(crate) const FIRST_ID: &str = "18bff7b3-2316-55de-aade-38259fb31fd0";

/// The path of a host's own `host.toml` that the tests name.
pub(crate) const OWN_HOST_TOML: &str = "/Users/example/.config/attach/host.toml";

/// RFC 8032's first test key, as a drive's id key.
pub(crate) fn rfc_8032_id_key() -> DriveIdKey {
    DriveIdKey::from_seed(&RFC_8032_SECRET)
}

/// A drive's id key made from 32 bytes of the operating system's random
/// source.
pub(crate) fn random_id_key() -> DriveIdKey {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).unwrap();
    DriveIdKey::from_seed(&seed)
}

#[test]
fn name_the_names_of_an_id_key() {
    let name = IdKeyName::of(Path::new(OWN_HOST_TOML), FIRST_ID).unwrap();
    assert_eq!(
        name.service(),
        "weir-drive-key.18bff7b3-2316-55de-aade-38259fb31fd0"
    );
    assert_eq!(name.credential(), name.service());
    assert_eq!(
        name.account(),
        "453ff9fd258fac04eb4e39410d954cb68ffc7ad7b168eb9f941e2a32aacdb405"
    );
    assert_eq!(name.path(), Path::new(OWN_HOST_TOML));
    assert_eq!(name.drive(), FIRST_ID);
}

#[test]
fn name_names_that_are_refused() {
    let error = IdKeyName::of(Path::new("host.toml"), FIRST_ID).unwrap_err();
    assert!(
        matches!(&error, IdKeyError::RelativePath(path) if path == Path::new("host.toml")),
        "{error:?}"
    );
    assert!(error.to_string().starts_with("host.toml "), "{error}");
    let error = IdKeyName::of(Path::new(OWN_HOST_TOML), "0193-c2").unwrap_err();
    assert!(
        matches!(&error, IdKeyError::NoHostDrive(drive) if drive == "0193-c2"),
        "{error:?}"
    );
    assert!(error.to_string().starts_with("0193-c2 "), "{error}");
}

#[test]
fn store_another_operating_system() {
    let scratch = tempfile::tempdir().unwrap();
    let Err(error) = id_key_store_for("freebsd") else {
        panic!("a store of id keys on freebsd");
    };
    assert_eq!(error, KeyError::NoStore("freebsd".into()));
    let words = error.to_string();
    for part in ["freebsd", "the macOS keychain", "systemd-creds"] {
        assert!(words.contains(part), "{words} names no {part}");
    }
    assert_eq!(std::fs::read_dir(scratch.path()).unwrap().count(), 0);
}
