//! The end of a member's role in a ledger that the cloud's reader reads too
//! (ledger-teams, "The end of a member's role takes them off each team"):
//! `role_end.json` holds its entries, and what stands from each on. The test
//! signs each role event and each grant of a drive and names each `previous`,
//! which the file gives as the number of an entry. weir checks no signature of
//! a team's event or a drive's start, so those hold the schema's example, and
//! it answers no drive's grants, so the file's `grants` are the cloud's test's
//! to hold, and this one holds that no grant is passed over.

use std::collections::BTreeSet;

use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use super::log::{person, Log};
use super::{runtime, team, SIGNATURE};
use crate::{Members, Standing};

/// The ledger's entries, as the cloud's test takes them.
const SHARED: &str = include_str!("role_end.json");

/// The team's name in the file.
const TEAM: &str = "release";

/// The text of `value`'s field `field`.
fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("no text {field} in {value}"))
}

/// Writes `entry` of the file after those that `log` holds, each signature
/// by the owner's one key.
fn write(log: &mut Log, entry: &Value) {
    let owner = person(1);
    let mut args = entry["args"].clone();
    let previous = entry["after"].as_u64().map(|after| log.digest(after));
    let number = match text(entry, "event") {
        "v1.FirstKeyRegistered" => {
            let vouched_by = json!({"is": "sign_in", "signedIn": entry["at"]});
            let mut args = Log::first_key_args(text(&args, "member"), &owner, vouched_by);
            args["at"] = entry["at"].clone();
            log.push("v1.FirstKeyRegistered", args)
        }
        "v1.RoleGranted" => {
            let (member, role) = (text(&args, "member"), text(&args, "role"));
            let given_by = match text(&args["givenBy"], "is") {
                "membership" => json!({"is": "membership", "signedIn": entry["at"]}),
                "member" => {
                    let by = text(&args["givenBy"], "member");
                    log.member_gives(member, role, previous.as_deref(), by, &owner)
                }
                other => panic!("no giver {other}"),
            };
            args["givenBy"] = given_by;
            args["at"] = entry["at"].clone();
            log.push("v1.RoleGranted", args)
        }
        "v1.RoleRemoved" => {
            let previous = previous.expect("the member's last role event");
            let (member, role) = (text(&args, "member"), text(&args, "role"));
            let mut args = log.remove_role_args(member, role, &previous, text(&args, "by"), &owner);
            args["at"] = entry["at"].clone();
            log.push("v1.RoleRemoved", args)
        }
        name => {
            let name = [
                "v1.DriveStarted",
                "v1.TeamMade",
                "v1.TeamMemberAdded",
                "v1.DriveAccessGranted",
            ]
            .into_iter()
            .find(|known| *known == name)
            .unwrap_or_else(|| panic!("the test writes no {name}"));
            if let Some(previous) = previous {
                args["previous"] = json!(previous);
            }
            args["at"] = entry["at"].clone();
            args["signature"] = match name {
                "v1.DriveAccessGranted" => json!(log.access_signed(&args, &owner)),
                _ => json!(SIGNATURE),
            };
            log.push(name, args)
        }
    };
    assert_eq!(Some(number), entry["entry"].as_u64());
}

/// Asserts that `standing` holds what `entry` says stands from it on.
fn assert_stands(standing: &Standing, entry: &Value) {
    let expected = match entry["then"]["team"].as_array() {
        None => Members::NoTeam {
            name: TEAM.to_string(),
        },
        Some(members) if members.is_empty() => Members::NoMember {
            id: team(1),
            name: TEAM.to_string(),
        },
        Some(members) => Members::Members(
            members
                .iter()
                .map(|member| member.as_str().expect("a member's id").to_string())
                .collect::<BTreeSet<_>>(),
        ),
    };
    assert_eq!(
        standing.members(TEAM),
        expected,
        "from entry {}",
        entry["entry"]
    );
}

#[test]
fn a_member_whose_role_ended_and_who_has_a_role_again() {
    runtime().block_on(async {
        let shared: Value = serde_json::from_str(SHARED).expect("a JSON file");
        let entries = shared["entries"].as_array().expect("the entries");
        let mut log = Log::new();
        for entry in entries {
            write(&mut log, entry);
        }
        let scene = log.taken().await;
        let ledger = scene.ledger();
        // The whole ledger reads.
        assert_eq!((ledger.head().size, ledger.stop()), (log.len(), None));
        assert_eq!(ledger.passed_over(), []);
        for entry in entries {
            let moment = OffsetDateTime::parse(text(entry, "at"), &Rfc3339).unwrap();
            assert_stands(&ledger.teams().at(moment), entry);
        }
        let last = entries.last().expect("an entry");
        assert_stands(&ledger.teams().now(), last);
        scene.end().await;
    });
}
