//! The name of a drive's id key in the host's credential store: the
//! drive's id and the path of the host's own `host.toml`
//! (a-hosts-key-is-kept-under-the-path-of-its-host-toml,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive).

use std::path::Path;

use crate::{IdKeyError, IdKeyName};

/// The id of the drive of RFC 8032's first test key.
pub(crate) const FIRST_ID: &str = "18bff7b3-2316-55de-aade-38259fb31fd0";

/// The path of a host's own `host.toml` that the tests name.
pub(crate) const OWN_HOST_TOML: &str = "/Users/example/.config/attach/host.toml";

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
