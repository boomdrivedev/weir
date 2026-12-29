//! The teams that stand at a moment, found by their names, their members,
//! and the refusal of a copy whose team events do not fold, each over
//! entries built in the test (ledger-teams).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};

use livestore_schema::Event as Defined;
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_instance::{Checker, Refused};
use weir_resident::check::HeldCheckers;

use super::{at, ledger_schema, made, member, of_member, removed, renamed, team};
use crate::events::{self, v3};
use crate::teams::{of_class, team_events, Class, EVENTS};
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
    (
        <v3::TeamMade as Defined>::NAME,
        made(&team(n), name, &at(hhmm)),
    )
}

/// A `v3.TeamMemberAdded` of `member` to the team `n` at `hhmm`.
fn add(n: u32, member: &str, hhmm: &str) -> (&'static str, Value) {
    (
        <v3::TeamMemberAdded as Defined>::NAME,
        of_member(&team(n), member, &at(hhmm)),
    )
}

/// A `v3.TeamMemberRemoved` of `member` from the team `n` at `hhmm`.
fn take(n: u32, member: &str, hhmm: &str) -> (&'static str, Value) {
    (
        <v3::TeamMemberRemoved as Defined>::NAME,
        of_member(&team(n), member, &at(hhmm)),
    )
}

/// A `v3.TeamRenamed` of the team `n` to `name` at `hhmm`.
fn rename(n: u32, name: &str, hhmm: &str) -> (&'static str, Value) {
    (
        <v3::TeamRenamed as Defined>::NAME,
        renamed(&team(n), name, &at(hhmm)),
    )
}

/// A `v3.TeamRemoved` of the team `n` at `hhmm`.
fn remove(n: u32, hhmm: &str) -> (&'static str, Value) {
    (
        <v3::TeamRemoved as Defined>::NAME,
        removed(&team(n), &at(hhmm)),
    )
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
fn the_readers_classes_of_events() {
    let classed: Vec<&str> = EVENTS.iter().map(|(name, _)| *name).collect();
    assert_eq!(classed, events::NAMES);
    let schema = ledger_schema();
    let third = schema
        .versions
        .iter()
        .find(|version| version.number == 3)
        .expect("the pinned copy holds version 3");
    let named: Vec<String> = third
        .events
        .iter()
        .map(|event| format!("v{}.{}", third.number, event.name))
        .collect();
    let team = [
        "v3.TeamMade",
        "v3.TeamMemberAdded",
        "v3.TeamMemberRemoved",
        "v3.TeamRemoved",
        "v3.TeamRenamed",
    ];
    assert_eq!(team_events(), team);
    for name in &team {
        assert!(
            named.iter().any(|named| named == name),
            "{name} is not of version 3"
        );
    }
    assert_eq!(
        of_class(Class::Key),
        [
            "v1.FirstKeyRegistered",
            "v1.HostKeyRegistered",
            "v1.HostKeyRevoked",
            "v1.MemberKeyRegistered",
            "v1.MemberKeyRevoked",
            "v2.MachineKeyRegistered",
            "v2.MachineKeyRevoked",
            "v3.HostKeyRegistered",
            "v4.FirstKeySigned",
            "v4.MemberKeyRegistered",
            "v4.MemberKeyRevoked",
            "v4.PlainKeyPolicyChanged",
        ]
    );
    assert_eq!(
        of_class(Class::Head),
        ["v1.HeadWritten", "v1.HourlyHeadWritten"]
    );
    assert_eq!(
        of_class(Class::Domain),
        [
            "v2.LocalDomainMade",
            "v2.LocalOwnerKeyRegistered",
            "v2.LocalOwnerKeyRevoked",
            "v4.LocalDomainMade",
            "v4.LocalOwnerKeyRegistered",
            "v4.LocalOwnerKeyRevoked",
        ]
    );
    for nothing in [
        "v3.DriveRetired",
        "v3.DriveRetirementAsked",
        "v4.RoleGranted",
    ] {
        assert!(
            of_class(Class::Nothing).contains(&nothing),
            "{nothing} is not of the events that carry nothing"
        );
    }
    let classes = [
        Class::Team,
        Class::Key,
        Class::Domain,
        Class::Head,
        Class::Nothing,
    ];
    let mut in_classes: Vec<&str> = classes.iter().flat_map(|class| of_class(*class)).collect();
    in_classes.sort_unstable();
    let mut names = events::NAMES.to_vec();
    names.sort_unstable();
    assert_eq!(in_classes, names, "a name is in no class or in two");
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
    let refusal = refusal(vec![(<v3::TeamMade as Defined>::NAME, bad)]);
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
        (
            1,
            <v3::TeamMade as Defined>::NAME,
            <v3::TeamMade as Defined>::NAME
        )
    );
    assert!(
        failures.iter().any(|failure| failure.at == "/team"),
        "{failures:?}"
    );
    let words = refusal.to_string();
    let event = format!("`{}`", <v3::TeamMade as Defined>::NAME);
    assert!(words.contains("`1`") && words.contains(&event), "{words}");
}

#[test]
fn a_fold_names_the_refused_entry() {
    let (name, mut bad) = add(1, &member(3), "11:00");
    bad["member"] = "mbr-XYZ".into();
    let why = Fault::Refused(events::check(name, &bad).unwrap_err());
    let refusal = refusal(vec![
        make(1, "release", "09:00"),
        add(1, &member(2), "10:00"),
        (name, bad),
        add(1, &member(4), "12:00"),
    ]);
    assert_refused(&refusal, 3, name, &why, &[&why.to_string()]);
}

#[test]
fn a_fold_of_many_entries_builds_two_checkers() {
    static BUILT: AtomicUsize = AtomicUsize::new(0);
    fn counted(name: &str) -> Result<Checker, Refused> {
        BUILT.fetch_add(1, Ordering::SeqCst);
        events::checker(name)
    }
    let members: Vec<String> = (1..40).map(member).collect();
    let mut events = vec![make(1, "release", "09:00")];
    events.extend(members.iter().map(|member| add(1, member, "10:00")));
    let teams = Teams::fold_by(entries(events), &HeldCheckers::new(counted)).unwrap();
    assert_eq!(BUILT.load(Ordering::SeqCst), 2);
    assert_eq!(
        teams.now().members("release"),
        Members::Members(members.into_iter().collect())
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
        <v3::TeamMemberAdded as Defined>::NAME,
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
        <v3::TeamMade as Defined>::NAME,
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
    assert_refused(
        &made_again,
        2,
        <v3::TeamMade as Defined>::NAME,
        &held,
        &["`release`"],
    );
    let renamed_to = refusal(vec![
        make(1, "release", "09:00"),
        make(2, "shipping", "10:00"),
        rename(2, "release", "11:00"),
    ]);
    assert_refused(
        &renamed_to,
        3,
        <v3::TeamRenamed as Defined>::NAME,
        &held,
        &["`release`"],
    );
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
        <v3::TeamMemberAdded as Defined>::NAME,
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
        <v3::TeamMemberAdded as Defined>::NAME,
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
        <v3::TeamMemberRemoved as Defined>::NAME,
        &Fault::NotOnTeam { member: m1.clone() },
        &[&m1],
    );
}

/// What a step of a generated sequence asks: its kind, of five, its team,
/// its member and its name, each an index into the few the test holds,
/// and the minutes after the step before.
type Asked = (u8, usize, usize, usize, i64);

/// The names the generated teams take.
const NAMES: [&str; 4] = ["release", "shipping", "design", "ops"];

/// The time `minutes` after 09:00 on the tests' day, in RFC 3339.
fn minutes_in(minutes: i64) -> String {
    let minutes = 9 * 60 + minutes;
    at(&format!("{:02}:{:02}", minutes / 60, minutes % 60))
}

/// A sequence of team events that the fold takes, built from `asked`: each
/// step that would come in its team's order, at rising times, with each
/// step that would not passed over. It gives the entries and each team
/// event's time in minutes after 09:00.
fn sequence(asked: &[Asked]) -> (Vec<(&'static str, Value)>, Vec<i64>) {
    let mut made = BTreeSet::new();
    let mut standing: BTreeMap<usize, (usize, BTreeSet<usize>)> = BTreeMap::new();
    let (mut events, mut times) = (Vec::new(), Vec::new());
    let mut minutes = 0;
    for &(kind, t, m, n, after) in asked {
        let name_free =
            |standing: &BTreeMap<usize, (usize, BTreeSet<usize>)>, t: usize, n: usize| {
                standing
                    .iter()
                    .all(|(&other, (name, _))| other == t || *name != n)
            };
        let at = minutes_in(minutes + after);
        let event = match kind {
            0 if !made.contains(&t) && name_free(&standing, t, n) => {
                made.insert(t);
                standing.insert(t, (n, BTreeSet::new()));
                (<v3::TeamMade as Defined>::NAME, made_of(t, n, &at))
            }
            1 if standing.contains_key(&t) && name_free(&standing, t, n) => {
                standing.get_mut(&t).unwrap().0 = n;
                (
                    <v3::TeamRenamed as Defined>::NAME,
                    renamed(&team(t as u32), NAMES[n], &at),
                )
            }
            2 if standing.get(&t).is_some_and(|(_, on)| !on.contains(&m)) => {
                standing.get_mut(&t).unwrap().1.insert(m);
                (
                    <v3::TeamMemberAdded as Defined>::NAME,
                    of_member(&team(t as u32), &member(m as u32), &at),
                )
            }
            3 if standing.get(&t).is_some_and(|(_, on)| on.contains(&m)) => {
                standing.get_mut(&t).unwrap().1.remove(&m);
                (
                    <v3::TeamMemberRemoved as Defined>::NAME,
                    of_member(&team(t as u32), &member(m as u32), &at),
                )
            }
            4 if standing.contains_key(&t) => {
                standing.remove(&t);
                (
                    <v3::TeamRemoved as Defined>::NAME,
                    removed(&team(t as u32), &at),
                )
            }
            _ => continue,
        };
        minutes += after;
        events.push(event);
        times.push(minutes);
    }
    (events, times)
}

/// The arguments of a `v3.TeamMade` of the team `t` named `NAMES[n]` at
/// `at`.
fn made_of(t: usize, n: usize, at: &str) -> Value {
    made(&team(t as u32), NAMES[n], at)
}

/// The teams that stand after `events`, each by its id with the members
/// whose last addition or removal on it is an addition: the rule, folded
/// apart from the reader.
fn by_the_rule(events: &[(&str, Value)]) -> BTreeMap<String, BTreeSet<String>> {
    let mut teams: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut last: BTreeMap<(String, String), bool> = BTreeMap::new();
    let text = |args: &Value, field: &str| args[field].as_str().unwrap().to_string();
    for (name, args) in events {
        let id = text(args, "team");
        match *name {
            <v3::TeamMade as Defined>::NAME => {
                teams.insert(id, BTreeSet::new());
            }
            <v3::TeamRemoved as Defined>::NAME => {
                teams.remove(&id);
            }
            <v3::TeamMemberAdded as Defined>::NAME => {
                last.insert((id, text(args, "member")), true);
            }
            <v3::TeamMemberRemoved as Defined>::NAME => {
                last.insert((id, text(args, "member")), false);
            }
            _ => {}
        }
    }
    for ((id, member), added) in last {
        if let (Some(members), true) = (teams.get_mut(&id), added) {
            members.insert(member);
        }
    }
    teams
}

proptest::proptest! {
    #[test]
    fn any_sequence_of_team_events(
        asked in proptest::collection::vec(
            (0u8..5, 0usize..3, 0usize..4, 0usize..4, 0i64..3),
            0..40,
        ),
        moments in proptest::collection::vec(-3i64..90, 1..6),
    ) {
        let (events, times) = sequence(&asked);
        let teams = Teams::fold(entries(events.clone())).expect("the team events fold");
        for minutes in moments {
            let up_to = times.iter().take_while(|&&time| time <= minutes).count();
            let standing = teams.at(
                OffsetDateTime::parse(&minutes_in(minutes), &Rfc3339).unwrap(),
            );
            let read: BTreeMap<String, BTreeSet<String>> = standing
                .teams()
                .map(|team| (team.id.clone(), team.members.clone()))
                .collect();
            proptest::prop_assert_eq!(read, by_the_rule(&events[..up_to]));
        }
        let now: BTreeMap<String, BTreeSet<String>> = teams
            .now()
            .teams()
            .map(|team| (team.id.clone(), team.members.clone()))
            .collect();
        proptest::prop_assert_eq!(now, by_the_rule(&events));
    }
}
