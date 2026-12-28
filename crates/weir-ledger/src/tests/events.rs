//! The ledger's events are the published schema's: the Rust that weir's
//! generator writes from `stores/ledger` of the pinned copy, every version
//! that it holds, committed in the crate (ledger-teams, "The ledger's
//! events are the published schema's"). The tests read the pinned copy,
//! and fail outside weir's shell.

use std::path::PathBuf;

use weir_schema::{Form, Outputs};

use super::{ledger_folder, ledger_schema};
use crate::events;

#[test]
fn the_committed_rust() {
    let rust = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/events");
    let outputs = Outputs {
        form: Form::Store,
        rust: Some(&rust),
        typescript: None,
    };
    let differences = weir_schema::check(&ledger_folder(), &outputs).unwrap();
    let named: Vec<String> = differences.iter().map(ToString::to_string).collect();
    assert_eq!(
        named,
        Vec::<String>::new(),
        "`weir schema gen \"$WEIR_PUBLISHED_SCHEMAS/stores/ledger\" --rust crates/weir-ledger/src/events` writes it again"
    );
}

#[test]
fn the_team_events() {
    let schema = ledger_schema();
    let versions: Vec<u32> = schema
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(versions, vec![1, 2, 3]);
    let third: Vec<&str> = schema.versions[2]
        .events
        .iter()
        .map(|event| event.name.as_str())
        .collect();
    assert_eq!(
        third,
        vec![
            "DriveAccessGranted",
            "DriveAccessRemoved",
            "DriveRetired",
            "DriveRetirementAsked",
            "HostKeyRegistered",
            "LocalDomainJoined",
            "TeamMade",
            "TeamMemberAdded",
            "TeamMemberRemoved",
            "TeamRemoved",
            "TeamRenamed"
        ]
    );
    assert_eq!(events::VERSIONS, &[1, 2, 3]);
    for name in third {
        let full = format!("v3.{name}");
        assert!(events::NAMES.contains(&full.as_str()), "{full}");
    }
}
