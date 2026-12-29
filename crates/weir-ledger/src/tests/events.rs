//! The ledger's events are the published schema's: the Rust that weir's
//! generator writes from `stores/ledger` of the pinned copy, its one version,
//! committed in the crate (ledger-teams, "The ledger's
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

/// Each version that weir speaks is one that the pinned copy's
/// `marks.json` lists, beta or stable: until an account outside our own
/// holds data, `main` may pin a beta set
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@f1f4d796bb82).
/// Once such an account holds data, each version must be marked stable
/// again (each-tool-offers-only-schema-versions-the-cloud-speaks).
#[test]
fn each_spoken_version_is_published() {
    let schema = ledger_schema();
    let unlisted: Vec<u32> = events::VERSIONS
        .iter()
        .copied()
        .filter(|spoken| {
            !schema
                .versions
                .iter()
                .any(|version| version.number == *spoken && version.mark.is_some())
        })
        .collect();
    assert_eq!(
        unlisted,
        Vec::<u32>::new(),
        "weir speaks a version that the marks of the pinned copy's stores/ledger do not list"
    );
}
