//! The ledger's events are the published schema's: the Rust that weir's
//! generator writes from `stores/ledger` of the pinned copy, every version
//! that it holds, committed in the crate (ledger-teams, "The ledger's
//! events are the published schema's"). The tests read the pinned copy,
//! and fail outside weir's shell.

use std::path::PathBuf;

use weir_schema::{Form, Mark, Outputs};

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
    assert_eq!(versions, vec![1, 2, 3, 4]);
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
    assert_eq!(events::VERSIONS, &[1, 2, 3, 4]);
    for name in third {
        let full = format!("v3.{name}");
        assert!(events::NAMES.contains(&full.as_str()), "{full}");
    }
}

#[test]
fn version_4s_events() {
    let schema = ledger_schema();
    let fourth = schema
        .versions
        .iter()
        .find(|version| version.number == 4)
        .expect("the pinned copy holds version 4");
    let named: Vec<&str> = fourth
        .events
        .iter()
        .map(|event| event.name.as_str())
        .collect();
    assert_eq!(
        named,
        [
            "FirstKeySigned",
            "LocalDomainMade",
            "LocalOwnerKeyRegistered",
            "LocalOwnerKeyRevoked",
            "MemberKeyRegistered",
            "MemberKeyRevoked",
            "PlainKeyPolicyChanged",
            "RoleGranted"
        ]
    );
    for name in named {
        let full = format!("v4.{name}");
        assert!(events::NAMES.contains(&full.as_str()), "{full}");
    }
}

/// Holds the pin to a set whose every version production speaks: it fails
/// while the pinned copy marks a version beta, as a bolt may pin it, and so
/// keeps that pin off `main`
/// (each-tool-offers-only-schema-versions-the-cloud-speaks).
#[test]
fn each_version_is_stable() {
    let unstable: Vec<String> = ledger_schema()
        .versions
        .iter()
        .filter(|version| version.mark != Some(Mark::Stable))
        .map(|version| format!("version {}, marked {:?}", version.number, version.mark))
        .collect();
    assert_eq!(
        unstable,
        Vec::<String>::new(),
        "the pinned copy's stores/ledger holds a version that is not marked stable: `main` takes the pin once production speaks the version"
    );
}
