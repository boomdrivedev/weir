//! The host's own `host.toml` and the list of every drive that the host
//! keeps, each read from a scratch folder
//! (host-toml-lists-every-drive-the-host-keeps,
//! weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive).

use proptest::prelude::*;

use crate::is_drive_id;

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
}
