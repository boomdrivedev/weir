//! A tool's build at each opening of a store: its name, the builds that
//! weir refuses, and the table `build` whose default names it
//! (every-copy-of-a-stores-tables-names-the-build-that-filled-them,
//! a-copy-names-its-build-by-the-default-of-an-empty-build-table,
//! a-stores-build-is-a-digest-of-the-code-that-fills-its-tables,
//! a-rule-over-every-input-is-one-property-test).

use proptest::prelude::*;

use crate::store::{Build, OpenError};

#[test]
fn a_builds_name() {
    let build = Build::new(
        "47799db3",
        "rustc 1.91.0 (f8297e351 2025-10-28) for aarch64-apple-darwin",
    );
    assert_eq!(
        build.name(),
        "revision 47799db3, built by rustc 1.91.0 (f8297e351 2025-10-28) for aarch64-apple-darwin"
    );
    assert!(build.fits().is_ok(), "{:?}", build.fits());
}

/// A revision or a built by: an empty text, a text with a `'`, a text with
/// a control character, a text with neither, and any text at all.
fn part() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        "\\PC{0,12}'\\PC{0,12}",
        "\\PC{0,12}\\p{Cc}\\PC{0,12}",
        "\\PC{1,24}",
        any::<String>(),
    ]
}

/// Whether `text` is a part that names code: not empty, with no `'` and
/// no control character.
fn names_code(text: &str) -> bool {
    !text.is_empty() && !text.contains('\'') && !text.chars().any(char::is_control)
}

proptest! {
    #[test]
    fn every_revision_and_every_built_by(revision in part(), built_by in part()) {
        let build = Build::new(&revision, &built_by);
        let name = format!("revision {revision}, built by {built_by}");
        prop_assert_eq!(build.name(), name.clone());
        match build.fits() {
            Ok(()) => prop_assert!(names_code(&revision) && names_code(&built_by)),
            Err(OpenError::Build { name: refused, .. }) => {
                prop_assert!(!(names_code(&revision) && names_code(&built_by)));
                prop_assert_eq!(refused, name);
            }
            Err(other) => prop_assert!(false, "refused as another fault: {other}"),
        }
    }
}
