//! The teams that stand at a moment, found by their names, their members,
//! and the refusal of a copy whose team events do not fold, each over
//! entries built in the test (ledger-teams).

use std::collections::BTreeSet;

use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_instance::Refused;

use super::{at, made, member, of_member, removed, renamed, team};
use crate::{Fault, Members, Teams, Unread};

/// The entries of `events`, each `(name, args)`, numbered from 1 in their
/// order.
fn entries(events: Vec<(&str, Value)>) -> Vec<(i64, String, Value)> {
    events
        .into_iter()
        .zip(1..)
        .map(|((name, args), number)| (number, name.to_string(), args))
        .collect()
}

/// The teams of `events`, which fold.
fn fold(events: Vec<(&str, Value)>) -> Teams {
    Teams::fold(entries(events)).expect("the team events fold")
}

/// The refusal of `events`, which do not fold.
fn refusal(events: Vec<(&str, Value)>) -> Unread {
    Teams::fold(entries(events)).expect_err("the copy is refused")
}

/// The moment `hh:mm` on the tests' day.
fn moment(hhmm: &str) -> OffsetDateTime {
    OffsetDateTime::parse(&at(hhmm), &Rfc3339).unwrap()
}

/// The set of `members`.
fn set(members: &[&str]) -> BTreeSet<String> {
    members.iter().map(ToString::to_string).collect()
}

/// A `v3.TeamMade` of the team `n` named `name` at `hhmm`.
fn make(n: u32, name: &str, hhmm: &str) -> (&'static str, Value) {
    ("v3.TeamMade", made(&team(n), name, &at(hhmm)))
}

/// A `v3.TeamMemberAdded` of `member` to the team `n` at `hhmm`.
fn add(n: u32, member: &str, hhmm: &str) -> (&'static str, Value) {
    ("v3.TeamMemberAdded", of_member(&team(n), member, &at(hhmm)))
}

/// A `v3.TeamMemberRemoved` of `member` from the team `n` at `hhmm`.
fn take(n: u32, member: &str, hhmm: &str) -> (&'static str, Value) {
    (
        "v3.TeamMemberRemoved",
        of_member(&team(n), member, &at(hhmm)),
    )
}

/// A `v3.TeamRenamed` of the team `n` to `name` at `hhmm`.
fn rename(n: u32, name: &str, hhmm: &str) -> (&'static str, Value) {
    ("v3.TeamRenamed", renamed(&team(n), name, &at(hhmm)))
}

/// A `v3.TeamRemoved` of the team `n` at `hhmm`.
fn remove(n: u32, hhmm: &str) -> (&'static str, Value) {
    ("v3.TeamRemoved", removed(&team(n), &at(hhmm)))
}

/// Asserts that `refusal` names the entry `number`, the event `event`, and
/// `why`, and that its text names each of `named`.
fn assert_refused(refusal: &Unread, number: i64, event: &str, why: &Fault, named: &[&str]) {
    assert_eq!(
        refusal,
        &Unread::Entry {
            number,
            event: event.to_string(),
            why: why.clone(),
        }
    );
    let words = refusal.to_string();
    for named in [format!("`{number}`"), format!("`{event}`")]
        .iter()
        .map(String::as_str)
        .chain(named.iter().copied())
    {
        assert!(words.contains(named), "{named} in {words}");
    }
}

#[test]
fn a_member_added_after_the_moment() {
    let (m1, m2) = (member(1), member(2));
    let teams = fold(vec![
        make(1, "release", "09:00"),
        add(1, &m1, "10:00"),
        add(1, &m2, "11:00"),
    ]);
    assert_eq!(
        teams.at(moment("10:30")).members("release"),
        Members::Members(set(&[&m1]))
    );
    for standing in [teams.at(moment("11:00")), teams.now()] {
        assert_eq!(
            standing.members("release"),
            Members::Members(set(&[&m1, &m2]))
        );
    }
}

#[test]
fn a_member_removed_after_the_moment() {
    let m1 = member(1);
    let teams = fold(vec![
        make(1, "release", "09:00"),
        add(1, &m1, "10:00"),
        take(1, &m1, "12:00"),
    ]);
    assert_eq!(
        teams.at(moment("11:00")).members("release"),
        Members::Members(set(&[&m1]))
    );
    assert_eq!(
        teams.at(moment("12:00")).members("release"),
        Members::NoMember {
            id: team(1),
            name: "release".to_string()
        }
    );
}

#[test]
fn a_team_made_after_the_moment() {
    let teams = fold(vec![make(1, "release", "09:00")]);
    assert_eq!(teams.at(moment("08:00")).teams().count(), 0);
}

#[test]
fn a_renamed_team() {
    let m1 = member(1);
    let teams = fold(vec![
        make(1, "release", "09:00"),
        add(1, &m1, "10:00"),
        rename(1, "shipping", "11:00"),
    ]);
    let before = teams.at(moment("10:30"));
    let found = before.named("release").expect("release finds the team");
    assert_eq!(found.id, team(1));
    let after = teams.at(moment("11:00"));
    let renamed = after.named("shipping").expect("shipping finds the team");
    assert_eq!(renamed.id, team(1));
    assert_eq!(renamed.members, set(&[&m1]));
    assert_eq!(after.named("release"), None);
}

#[test]
fn a_removed_team_and_a_new_team_of_its_name() {
    let m1 = member(1);
    let teams = fold(vec![
        make(1, "release", "09:00"),
        add(1, &m1, "10:00"),
        remove(1, "12:00"),
        make(2, "release", "13:00"),
    ]);
    assert_eq!(teams.at(moment("12:30")).named("release"), None);
    let later = teams.at(moment("13:00"));
    let new = later.named("release").expect("release finds the new team");
    assert_eq!(new.id, team(2));
    assert!(new.members.is_empty());
}

#[test]
fn a_team_with_members() {
    let (m1, m2) = (member(1), member(2));
    let teams = fold(vec![
        make(1, "release", "09:00"),
        add(1, &m1, "10:00"),
        add(1, &m2, "10:00"),
    ]);
    assert_eq!(
        teams.now().members("release"),
        Members::Members(set(&[&m1, &m2]))
    );
}

#[test]
fn a_team_that_holds_no_member() {
    let teams = fold(vec![make(1, "release", "09:00")]);
    assert_eq!(
        teams.now().members("release"),
        Members::NoMember {
            id: team(1),
            name: "release".to_string()
        }
    );
}

#[test]
fn a_name_that_no_team_holds() {
    let teams = fold(vec![make(1, "release", "09:00")]);
    assert_eq!(
        teams.now().members("design"),
        Members::NoTeam {
            name: "design".to_string()
        }
    );
}

#[test]
fn an_event_that_fails_its_check() {
    let mut bad = made(&team(1), "release", &at("09:00"));
    bad["team"] = "team-XYZ".into();
    let refusal = refusal(vec![("v3.TeamMade", bad)]);
    let Unread::Entry {
        number,
        event,
        why: Fault::Refused(Refused::Failed { name, failures }),
    } = &refusal
    else {
        panic!("{refusal:?}");
    };
    assert_eq!(
        (*number, event.as_str(), name.as_str()),
        (1, "v3.TeamMade", "v3.TeamMade")
    );
    assert!(
        failures.iter().any(|failure| failure.at == "/team"),
        "{failures:?}"
    );
    let words = refusal.to_string();
    assert!(
        words.contains("`1`") && words.contains("`v3.TeamMade`"),
        "{words}"
    );
}

#[test]
fn an_event_of_a_team_never_made() {
    let refusal = refusal(vec![
        make(1, "release", "09:00"),
        add(2, &member(1), "10:00"),
    ]);
    assert_refused(
        &refusal,
        2,
        "v3.TeamMemberAdded",
        &Fault::NeverMade { team: team(2) },
        &["never made"],
    );
}

#[test]
fn a_team_made_twice() {
    let refusal = refusal(vec![
        make(1, "release", "09:00"),
        make(1, "shipping", "10:00"),
    ]);
    assert_refused(
        &refusal,
        2,
        "v3.TeamMade",
        &Fault::MadeAlready { team: team(1) },
        &["made already"],
    );
}

#[test]
fn a_name_that_another_team_holds() {
    let held = Fault::NameHeld {
        name: "release".to_string(),
        holder: team(1),
    };
    let made_again = refusal(vec![
        make(1, "release", "09:00"),
        make(2, "release", "10:00"),
    ]);
    assert_refused(&made_again, 2, "v3.TeamMade", &held, &["`release`"]);
    let renamed_to = refusal(vec![
        make(1, "release", "09:00"),
        make(2, "shipping", "10:00"),
        rename(2, "release", "11:00"),
    ]);
    assert_refused(&renamed_to, 3, "v3.TeamRenamed", &held, &["`release`"]);
}

#[test]
fn an_event_of_a_removed_team() {
    let refusal = refusal(vec![
        make(1, "release", "09:00"),
        remove(1, "10:00"),
        add(1, &member(1), "11:00"),
    ]);
    assert_refused(
        &refusal,
        3,
        "v3.TeamMemberAdded",
        &Fault::Removed { team: team(1) },
        &["removed"],
    );
}

#[test]
fn a_member_added_twice() {
    let m1 = member(1);
    let refusal = refusal(vec![
        make(1, "release", "09:00"),
        add(1, &m1, "10:00"),
        add(1, &m1, "11:00"),
    ]);
    assert_refused(
        &refusal,
        3,
        "v3.TeamMemberAdded",
        &Fault::OnTeam { member: m1.clone() },
        &[&m1],
    );
}

#[test]
fn a_member_removed_who_is_not_on_the_team() {
    let m1 = member(1);
    let refusal = refusal(vec![make(1, "release", "09:00"), take(1, &m1, "10:00")]);
    assert_refused(
        &refusal,
        2,
        "v3.TeamMemberRemoved",
        &Fault::NotOnTeam { member: m1.clone() },
        &[&m1],
    );
}
