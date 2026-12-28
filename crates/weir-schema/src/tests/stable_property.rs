//! The stable check over every pair of folders, one property test
//! (a-rule-over-every-input-is-one-property-test): over a stable release's
//! folder and a schema's folder generated from models of their events,
//! shared definitions and other files, each schema noted or not and each
//! event marked skippable or not, and edits that change a note or a mark
//! among others, it gives no difference exactly
//! where the oracle over the models says each carried version only grew,
//! and gives exactly the oracle's growths, in order
//! (a-released-schema-version-only-grows,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).

use proptest::prelude::*;

use super::grown::{carried, folders, grown, write};
use crate::stable::hold;
use crate::Tree;

proptest! {
    #[test]
    fn any_two_folders((release, now) in folders()) {
        let (only_grew, growths) = grown(&release, &now);
        let stable = hold(
            &write(Tree::new(), "", &now),
            &write(Tree::new(), "", &release),
            "v0.1.0",
        );
        prop_assert_eq!(stable.changes.is_empty(), only_grew, "{:#?}", stable.changes);
        prop_assert_eq!(stable.grown, growths);
        prop_assert_eq!(stable.versions, carried(&release));
    }
}
