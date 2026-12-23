//! The same declaration always reads the same, and reading it depends on
//! its text alone
//! (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).

use super::common::read;
use crate::{Deliverable, Kind};

/// Each stage of a kind by name, with its deliverable.
fn stages(kind: &Kind) -> Vec<(&str, Option<&Deliverable>)> {
    kind.stages
        .iter()
        .map(|s| (s.name.as_str(), s.deliverable.as_ref()))
        .collect()
}

#[test]
fn two_kinds_read_the_same_twice() {
    let first = read("fix-and-change.toml").unwrap();
    assert_eq!(first.kinds.keys().collect::<Vec<_>>(), ["change", "fix"]);

    let fix = &first.kinds["fix"];
    assert_eq!(fix.version, 1);
    assert!(fix.starts_unready);
    assert!(fix.lands);
    assert_eq!(stages(fix), [("code", Some(&Deliverable::Commits))]);

    let change = &first.kinds["change"];
    assert_eq!(change.version, 1);
    assert_eq!(
        stages(change),
        [
            ("construct", Some(&Deliverable::Change)),
            ("code", Some(&Deliverable::Tasks)),
            ("verify", Some(&Deliverable::Archived)),
        ]
    );

    assert_eq!(read("fix-and-change.toml").unwrap(), first);
}

#[test]
fn a_refusal_reads_the_same_twice() {
    let first = read("two-faults.toml").unwrap_err();
    assert_eq!(read("two-faults.toml").unwrap_err(), first);
}
