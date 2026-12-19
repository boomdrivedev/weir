//! The one form of a drive's id, which the host's `host.toml` files and a
//! store's opening take, and its refusal in weir's words
//! (a-rule-two-tools-apply-has-one-owner,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive).

use proptest::prelude::*;

use super::first_key;
use crate::{is_drive_id, DriveId, NotADriveId};

/// The words in which weir refuses `drive` as a drive's id.
fn words(drive: &str) -> String {
    format!("the drive `{drive}` is not a drive's id: letters, digits, `-` and `_`, and not empty")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1024))]

    /// A drive's id is not empty, and each of its characters is an ASCII
    /// letter, a digit, `-` or `_`
    /// (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn drive_ids_are_letters_digits_dashes_and_underscores(
        text in prop_oneof![any::<String>(), "[A-Za-z0-9_-]{0,12}", "[A-Za-z0-9_ ./é-]{0,12}"]
    ) {
        let expected = !text.is_empty()
            && text
                .chars()
                .all(|c| matches!(c, 'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_'));
        prop_assert_eq!(is_drive_id(&text), expected, "{:?}", text);
    }

    /// A drive's id takes each text of the form and gives it back whole,
    /// and refuses every other text, naming it in weir's words
    /// (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn form_every_text_taken_or_refused_by_name(
        text in prop_oneof![any::<String>(), "[A-Za-z0-9_-]{0,12}", "[A-Za-z0-9_ ./é-]{0,12}"]
    ) {
        match DriveId::new(&text) {
            Ok(drive) => {
                prop_assert!(is_drive_id(&text), "{:?}", text);
                prop_assert_eq!(drive.as_str(), text.as_str());
            }
            Err(refusal) => {
                prop_assert!(!is_drive_id(&text), "{:?}", text);
                prop_assert_eq!(&refusal, &NotADriveId { drive: text.clone() });
                prop_assert_eq!(refusal.to_string(), words(&text));
            }
        }
    }
}

#[test]
fn form_the_ids_a_store_opens_for() {
    let host = first_key().id();
    for drive in ["local", "d1", "0193-c2", "acct_1", host.as_str()] {
        assert_eq!(DriveId::new(drive).unwrap().as_str(), drive);
    }
}

#[test]
fn form_texts_that_are_no_drives_id() {
    for drive in ["", "a/b", "a b", "a.b"] {
        let refusal = DriveId::new(drive).expect_err(drive);
        assert_eq!(refusal.drive, drive);
        assert_eq!(refusal.to_string(), words(drive));
    }
    assert_eq!(
        DriveId::new("a/b").unwrap_err().to_string(),
        "the drive `a/b` is not a drive's id: letters, digits, `-` and `_`, and not empty"
    );
}
