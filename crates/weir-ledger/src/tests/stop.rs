//! The read stops just before an event that weir's pinned definition
//! lacks, and answers as of the entry before it, marked stale (ledger-read,
//! "The read stops just before an event that its definition lacks";
//! each-event-is-critical-unless-its-schema-marks-it-skippable). The fake
//! cloud writes a `v3.DriveRetired`, an event of the cloud's that the
//! pinned set lacks, and the copy pulls it.

use serde_json::{json, Value};
use ssh_key::public::KeyData;

use super::log::{person, Log};
use super::{at, made, member, of_member, runtime, team};
use crate::{At, Principal, Stop};

/// The name of the event that the pinned set lacks.
const RETIRED: &str = "v3.DriveRetired";

/// The arguments of a `v3.DriveRetired`, as the cloud writes it.
fn retired() -> Value {
    json!({"drive": "0bc8f58a-dcdf-80a9-974d-71196d4a35ed", "at": at("12:00")})
}

/// The stop at entry 3 of a `v3.DriveRetired`.
fn stop_at_three() -> Stop {
    Stop {
        number: 3,
        event: RETIRED.to_string(),
    }
}

#[test]
fn an_event_that_weirs_definition_lacks() {
    runtime().block_on(async {
        let (a, b) = (person(1), person(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.nothing();
        log.push(RETIRED, retired());
        assert_eq!(log.member_key(&member(1), &b, &a), 4);
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let m1 = Principal::Member(member(1));
        let only_a = |keys: &[crate::StandingKey]| -> Vec<KeyData> {
            keys.iter().map(|key| key.key.key_data().clone()).collect()
        };
        let a_data = vec![a.public_key().key_data().clone()];
        let early = ledger.keys(&m1, At::Entry(2)).unwrap();
        assert_eq!(only_a(&early.value), a_data);
        assert_eq!(early.stale, None);
        let head = ledger.keys(&m1, At::Head).unwrap();
        assert_eq!(only_a(&head.value), a_data);
        assert_eq!(head.stale, Some(stop_at_three()));
        assert_eq!(ledger.stop(), Some(&stop_at_three()));
        let words = stop_at_three().to_string();
        assert!(
            words.contains("entry 3") && words.contains(RETIRED),
            "{words}"
        );
        scene.end().await;
    });
}

#[test]
fn teams_past_the_stop() {
    runtime().block_on(async {
        let mut log = Log::new();
        log.nothing();
        log.push("v3.TeamMade", made(&team(1), "release", &at("09:00")));
        log.push(RETIRED, retired());
        log.push(
            "v3.TeamMemberAdded",
            of_member(&team(1), &member(1), &at("10:00")),
        );
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let now = ledger.teams().now();
        let standing: Vec<(&str, usize)> = now
            .teams()
            .map(|team| (team.name.as_str(), team.members.len()))
            .collect();
        assert_eq!(standing, vec![("release", 0)]);
        assert_eq!(ledger.stop(), Some(&stop_at_three()));
        assert_eq!(ledger.head().size, 4);
        scene.end().await;
    });
}
