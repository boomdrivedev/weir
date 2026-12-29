//! The ledger's events are the published schema's: the Rust that weir's
//! generator writes from `stores/ledger` of the pinned copy, its one version,
//! committed in the crate (ledger-teams, "The ledger's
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
fn the_ledgers_one_version() {
    let schema = ledger_schema();
    let versions: Vec<u32> = schema
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(versions, events::VERSIONS);
    assert_eq!(events::VERSIONS, &[1]);
}

/// The ledger holds each event once.
#[test]
fn the_ledgers_events() {
    assert_eq!(
        events::NAMES,
        &[
            "v1.DriveAccessGranted",
            "v1.DriveAccessRemoved",
            "v1.DriveRetired",
            "v1.DriveRetirementAsked",
            "v1.DriveStarted",
            "v1.FirstKeyRegistered",
            "v1.HeadWritten",
            "v1.HostKeyRegistered",
            "v1.HostKeyRevoked",
            "v1.LocalDomainJoined",
            "v1.LocalDomainMade",
            "v1.LocalOwnerKeyRegistered",
            "v1.LocalOwnerKeyRevoked",
            "v1.MachineKeyRegistered",
            "v1.MachineKeyRevoked",
            "v1.MemberKeyRegistered",
            "v1.MemberKeyRevoked",
            "v1.PlainKeyPolicyChanged",
            "v1.RoleGranted",
            "v1.RoleRemoved",
            "v1.TeamMade",
            "v1.TeamMemberAdded",
            "v1.TeamMemberRemoved",
            "v1.TeamRemoved",
            "v1.TeamRenamed",
        ]
    );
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
