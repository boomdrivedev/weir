//! A policy is read whole and refused naming the field
//! (a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome,
//! weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).

use std::time::Duration;

use crate::{Match, Outcome, Policy, Priority, Test, Value};
use weir_cadence::Schedule;

const C9: &str = include_str!("../../tests/c9.toml");

/// The field a policy is refused naming.
fn refused(settings: &str) -> String {
    match Policy::read(settings) {
        Ok(read) => panic!("{settings} was read: {read:?}"),
        Err(error) => error.field.expect("a field"),
    }
}

fn text(text: &str) -> Value {
    Value::Text(text.to_string())
}

fn fact(name: &str, test: Test) -> Match {
    Match::Fact {
        name: name.to_string(),
        test,
    }
}

const LAUNCH: &str = r#"
[[rules]]
name = "point-releases"
when = { fact = "level", in = ["patch", "minor"] }
kind = "update"
repository = "~/Code/acme/web-app"
priority = "low"
"#;

#[test]
fn the_example_policy_is_read() {
    let policy = Policy::read(C9).expect("C.9's policy");
    let names: Vec<&str> = policy
        .rules()
        .iter()
        .map(|rule| rule.name.as_str())
        .collect();
    assert_eq!(names, ["stand-ups", "point-releases", "a-clients-ask"]);

    let [stand_ups, point_releases, a_clients_ask] = policy.rules() else {
        panic!("three rules");
    };
    assert_eq!(
        stand_ups.when,
        Match::All(vec![
            fact("source", Test::Is(text("meeting"))),
            fact("title", Test::Contains("stand-up".into())),
        ])
    );
    assert_eq!(stand_ups.outcome, Outcome::Drop("a stand-up".into()));
    assert_eq!(stand_ups.priority, None);
    assert_eq!(stand_ups.window, None);

    assert_eq!(
        point_releases.when,
        fact("level", Test::In(vec![text("patch"), text("minor")]))
    );
    assert_eq!(
        point_releases.outcome,
        Outcome::Launch {
            kind: "update".into(),
            repository: Some("~/Code/acme/web-app".into()),
        }
    );
    assert_eq!(point_releases.priority, Some(Priority::Low));
    assert_eq!(
        point_releases.window,
        Some(Schedule::parse("*/30 * * * *").expect("a schedule"))
    );

    assert_eq!(
        a_clients_ask.outcome,
        Outcome::Person("a client's ask".into())
    );
    assert_eq!(a_clients_ask.priority, Some(Priority::Urgent));
    assert_eq!(a_clients_ask.window, None);
    assert_eq!(
        a_clients_ask.when,
        Match::All(vec![
            fact("says", Test::Is(text("request"))),
            fact("attendee.client", Test::Is(Value::Bool(true))),
            Match::Any(vec![
                fact("speaker.role", Test::Is(text("executive"))),
                fact("speaker.client", Test::Is(Value::Bool(true))),
            ]),
        ])
    );

    // A document with no rules is a policy of none.
    let none = Policy::read("[host]\nbranch = \"inbox\"\n").expect("a policy of none");
    assert!(none.rules().is_empty());
}

#[test]
fn a_rule_with_two_outcomes() {
    assert_eq!(
        refused(&format!("{LAUNCH}drop = \"not wanted\"\n")),
        "rules[0].drop"
    );
    assert_eq!(
        refused("[[rules]]\nname = \"r\"\nwhen = { all = [] }\n"),
        "rules[0]"
    );
}

#[test]
fn a_rule_named_twice() {
    assert_eq!(refused(&format!("{LAUNCH}{LAUNCH}")), "rules[1].name");
}

#[test]
fn a_rule_name_with_an_underscore() {
    assert_eq!(
        refused(&LAUNCH.replace("point-releases", "point_releases")),
        "rules[0].name"
    );
    assert_eq!(
        refused(&LAUNCH.replace("point-releases", "Point-releases")),
        "rules[0].name"
    );
}

#[test]
fn a_drop_with_a_priority() {
    assert_eq!(
        refused(
            "[[rules]]\nname = \"stand-ups\"\nwhen = { all = [] }\ndrop = \"a stand-up\"\npriority = \"low\"\n"
        ),
        "rules[0].priority"
    );
    assert_eq!(
        refused(
            "[[rules]]\nname = \"stand-ups\"\nwhen = { all = [] }\ndrop = \"a stand-up\"\nwindow = \"0 9 * * *\"\n"
        ),
        "rules[0].window"
    );
}

#[test]
fn a_launch_with_no_repository() {
    let policy = Policy::read(&LAUNCH.replace("repository = \"~/Code/acme/web-app\"\n", ""))
        .expect("a policy");
    let [rule] = policy.rules() else {
        panic!("one rule");
    };
    assert_eq!(
        rule.outcome,
        Outcome::Launch {
            kind: "update".into(),
            repository: None,
        }
    );
    assert_eq!(rule.priority, Some(Priority::Low));
}

#[test]
fn a_repository_out_of_its_place() {
    for settings in [
        LAUNCH.replace("\"~/Code/acme/web-app\"", "\"\""),
        "[[rules]]\nname = \"r\"\nwhen = { all = [] }\nperson = \"a look\"\nrepository = \"acme/web-app\"\npriority = \"low\"\n".into(),
    ] {
        assert_eq!(refused(&settings), "rules[0].repository", "{settings}");
    }
}

#[test]
fn a_launch_with_no_priority() {
    assert_eq!(
        refused(&LAUNCH.replace("priority = \"low\"\n", "")),
        "rules[0].priority"
    );
    assert_eq!(
        refused(&LAUNCH.replace("\"low\"", "\"lowest\"")),
        "rules[0].priority"
    );
}

#[test]
fn a_window_that_is_not_five_field_cron() {
    assert_eq!(
        refused(&format!("{LAUNCH}window = \"@hourly\"\n")),
        "rules[0].window"
    );
}

#[test]
fn a_field_the_profile_does_not_name() {
    for (field, name) in [
        ("level = \"patch\"", "rules[0].level"),
        ("repositories = \"pinning\"", "rules[0].repositories"),
        ("to = \"project.managers\"", "rules[0].to"),
    ] {
        assert_eq!(refused(&format!("{LAUNCH}{field}\n")), name, "{field}");
    }
}

#[test]
fn a_match_on_a_projects_managers() {
    assert_eq!(
        refused(&launch_when(
            r#"{ fact = "project.managers", exists = true }"#
        )),
        "rules[0].when.fact"
    );
}

#[test]
fn a_match_of_no_known_form_is_refused() {
    let with_when = |when: &str| {
        LAUNCH.replace(
            "when = { fact = \"level\", in = [\"patch\", \"minor\"] }",
            &format!("when = {when}"),
        )
    };
    assert_eq!(
        refused(&with_when("{ fact = \"level\", above = 3 }")),
        "rules[0].when"
    );
    for (when, field) in [
        ("{ fact = \"level\", is = 1, in = [1] }", "rules[0].when"),
        ("{ all = [], any = [] }", "rules[0].when"),
        ("{ is = 1 }", "rules[0].when"),
        ("\"level\"", "rules[0].when"),
        (
            "{ all = [{ all = [] }, { fact = \"Level\", is = 1 }] }",
            "rules[0].when.all[1].fact",
        ),
        ("{ not = { older = \"2x\" } }", "rules[0].when.not.older"),
        ("{ fact = \"level\", in = \"patch\" }", "rules[0].when.in"),
        (
            "{ fact = \"level\", exists = \"yes\" }",
            "rules[0].when.exists",
        ),
        (
            "{ any = [{ fact = \"level\", contains = 1 }] }",
            "rules[0].when.any[0].contains",
        ),
    ] {
        assert_eq!(refused(&with_when(when)), field, "{when}");
    }
}

/// `LAUNCH` with its `when` spelled `when`.
fn launch_when(when: &str) -> String {
    LAUNCH.replace(
        "when = { fact = \"level\", in = [\"patch\", \"minor\"] }",
        &format!("when = {when}"),
    )
}

#[test]
fn a_soak_read() {
    let policy = Policy::read(&launch_when(
        r#"{ installation = "production", soak_time = "2d" }"#,
    ))
    .expect("a policy");
    assert_eq!(
        policy.rules()[0].when,
        Match::Soak {
            installation: "production".into(),
            soak_time: Duration::from_secs(48 * 60 * 60),
        }
    );
}

#[test]
fn each_unit_in_a_match() {
    let times = [
        ("90s", 90),
        ("30m", 1_800),
        ("48h", 172_800),
        ("2d", 172_800),
        ("1w", 604_800),
    ];
    // Every rule of one policy, each `when` of one of the times.
    let read = |when: &dyn Fn(&str) -> String| -> Vec<Match> {
        let rules: String = times
            .iter()
            .map(|(text, _)| {
                let when = when(text);
                format!("[[rules]]\nname = \"r-{text}\"\nwhen = {when}\ndrop = \"a reason\"\n")
            })
            .collect();
        let policy = Policy::read(&rules).unwrap_or_else(|error| panic!("{rules}: {error}"));
        policy
            .rules()
            .iter()
            .map(|rule| rule.when.clone())
            .collect()
    };
    let expected = times.map(|(_, seconds)| Duration::from_secs(seconds));
    assert_eq!(
        read(&|text| format!("{{ older = \"{text}\" }}")),
        expected.map(Match::Older)
    );
    assert_eq!(
        read(&|text| format!("{{ installation = \"production\", soak_time = \"{text}\" }}")),
        expected.map(|soak_time| Match::Soak {
            installation: "production".into(),
            soak_time,
        })
    );
}

#[test]
fn a_length_of_time_in_another_form() {
    for (when, field, reason) in [
        (
            r#"{ older = "1h30m" }"#,
            "rules[0].when.older",
            "is refused: `1h30m` has more than one part: write `90m`",
        ),
        (
            r#"{ installation = "production", soak_time = 48 }"#,
            "rules[0].when.soak_time",
            "is refused: `48` has no unit: write `48s`, `48m`, `48h`, `48d` or `48w`, in quotes",
        ),
        (
            "{ older = true }",
            "rules[0].when.older",
            "is not a length of time written as a string, such as \"90m\"",
        ),
    ] {
        let error = Policy::read(&launch_when(when)).expect_err(when);
        assert_eq!(error.field.as_deref(), Some(field), "{when}");
        assert_eq!(error.reason, reason, "{when}");
    }
}

#[test]
fn a_soak_out_of_its_form() {
    for (when, field) in [
        (
            r#"{ installation = "production", soak_time = "2x" }"#,
            "rules[0].when.soak_time",
        ),
        (
            r#"{ installation = "production", soak_time = 48 }"#,
            "rules[0].when.soak_time",
        ),
        (
            r#"{ installation = "", soak_time = "1d" }"#,
            "rules[0].when.installation",
        ),
        (
            r#"{ installation = 3, soak_time = "1d" }"#,
            "rules[0].when.installation",
        ),
        (r#"{ installation = "production" }"#, "rules[0].when"),
        (
            r#"{ installation = "production", soak_time = "1d", fact = "level" }"#,
            "rules[0].when",
        ),
        // Under `any`.
        (
            r#"{ any = [{ installation = "production", soak_time = "1x" }] }"#,
            "rules[0].when.any[0].soak_time",
        ),
    ] {
        assert_eq!(refused(&launch_when(when)), field, "{when}");
    }
    let error =
        Policy::read(&launch_when(r#"{ installation = "production" }"#)).expect_err("half a soak");
    assert!(
        error.reason.contains("`installation` and `soak_time`"),
        "{}",
        error.reason
    );
}

#[test]
fn a_value_spelled_as_a_toml_date() {
    let settings = LAUNCH.replace(
        "when = { fact = \"level\", in = [\"patch\", \"minor\"] }",
        "when = { fact = \"due\", is = 2026-11-14 }",
    );
    assert_eq!(refused(&settings), "rules[0].when.is");
    // Spelled in a string, as an offer spells it, it is a date.
    let settings = LAUNCH.replace(
        "when = { fact = \"level\", in = [\"patch\", \"minor\"] }",
        "when = { fact = \"due\", is = \"2026-11-14\" }",
    );
    let policy = Policy::read(&settings).expect("a policy");
    assert_eq!(
        policy.rules()[0].when,
        fact("due", Test::Is(Value::from_text("2026-11-14")))
    );
    assert!(matches!(Value::from_text("2026-11-14"), Value::Date(_)));
}
