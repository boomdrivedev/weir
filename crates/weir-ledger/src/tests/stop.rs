//! The read stops just before an event that weir's pinned definition
//! lacks, and answers as of the entry before it, marked stale (ledger-read,
//! "The read stops just before an event that its definition lacks";
//! each-event-is-critical-unless-its-schema-marks-it-skippable). The fake
//! cloud writes a `v9.NoteWritten`, a name that no published set of the
//! ledger holds, and the copy pulls it.

use serde_json::{json, Value};
use ssh_key::public::KeyData;

use super::log::{person, Log};
use super::{at, made, member, of_member, runtime, team};
use crate::{At, Principal, Stop};

/// The name of the event that no published set holds.
const NOTE_WRITTEN: &str = "v9.NoteWritten";

/// The arguments of a `v9.NoteWritten`.
fn note_written() -> Value {
    json!({"note": "n-1", "at": at("12:00")})
}

/// The stop at entry 3 of a `v9.NoteWritten`.
fn stop_at_three() -> Stop {
    Stop {
        number: 3,
        event: NOTE_WRITTEN.to_string(),
    }
}

#[test]
fn an_event_that_weirs_definition_lacks() {
    runtime().block_on(async {
        let (a, b) = (person(1), person(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        log.nothing();
        log.push(NOTE_WRITTEN, note_written());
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
            words.contains("entry 3") && words.contains(NOTE_WRITTEN),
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
        log.push(NOTE_WRITTEN, note_written());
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
