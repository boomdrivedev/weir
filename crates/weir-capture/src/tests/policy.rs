//! A take given a policy reads it in the capture's write: the rules' moves
//! land with the capture and its signals, and two hosts given the same
//! lines write the same records, through the fakes of a host's inbox and
//! bank (take-reads-the-policy-in-the-captures-write,
//! a-capture-its-own-signal-and-a-rules-move-land-in-one-write,
//! two-hosts-given-the-same-lines-write-the-same-records,
//! a-signals-excerpt-stands-verbatim-in-its-raw-material).

use crate::take::{take, OwnSignal, Take, Taken};
use crate::{CameIn, Nature, RuleMove, RuleOutcome, RuleWait, SignalId};
use jiff::tz::TimeZone;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_policy::{People, Policy, Priority};

use super::fakes::host;

const C9: &str = include_str!("../../../weir-policy/tests/c9.toml");

const TAKEN_AT: &str = "2026-11-12T10:05:00Z";

fn bare_take(came_in: CameIn) -> Take {
    bare_take_at(TAKEN_AT, came_in)
}

fn bare_take_at(taken_at: &str, came_in: CameIn) -> Take {
    let at = OffsetDateTime::parse(taken_at, &Rfc3339).unwrap();
    Take::new("deneb", at, 8192, came_in).unwrap()
}

/// A take on deneb at 10:05, given `settings`' policy and people list, read
/// in UTC.
fn take_with(settings: &str, came_in: CameIn) -> Take {
    take_at(TAKEN_AT, settings, came_in)
}

/// A take on deneb at `taken_at`, given `settings`' policy and people list,
/// read in UTC.
fn take_at(taken_at: &str, settings: &str, came_in: CameIn) -> Take {
    bare_take_at(taken_at, came_in).with_policy(
        Policy::read(settings).expect("a policy"),
        People::read(settings).expect("a people list"),
        TimeZone::UTC,
    )
}

fn signal(text: &str) -> SignalId {
    SignalId::parse(text).unwrap()
}

/// A policy whose one rule launches once production has run a release for
/// two days.
const AFTER_PRODUCTION: &str = r#"
[[rules]]
name = "after-production"
when = { installation = "production", soak_time = "2d" }
kind = "update"
repository = "acme/web"
priority = "low"
"#;

/// What one write hands the inbox of a take of `lines`.
fn written(lines: &[String], how: &Take) -> Vec<Taken> {
    let (mut inbox, mut bank, _) = host();
    let report = take(lines, None, how, &mut inbox, &mut bank);
    assert_eq!(report.refused, [], "{report:?}");
    inbox.written
}

/// A release's offer with an own excerpt, stating `level`.
fn release(key: &str, level: &str) -> String {
    release_stating(key, &format!(r#"{{"level": "{level}"}}"#))
}

/// A release's offer with an own excerpt, stating `facts`.
fn release_stating(key: &str, facts: &str) -> String {
    format!(
        r#"{{"capture": {{"key": "{key}", "source": "release", "event_at": "2026-11-12T09:58:00Z", "title": "{key}", "facts": {facts}, "excerpt": {{"text": "{key} is out.", "kind": "ask", "asserted_by": "acme/web-app", "assertion": "{key} is released", "subjects": [], "argues_with": [], "position": "release notes"}}}}}}"#
    )
}

/// A meeting's offer titled `title`, with no excerpt, stating `facts`.
fn meeting(key: &str, title: &str, facts: &str) -> String {
    format!(
        r#"{{"capture": {{"key": "{key}", "source": "meeting", "event_at": "2026-11-12T09:00:00Z", "title": "{title}", "facts": {facts}}}}}"#
    )
}

fn stand_up() -> String {
    meeting(
        "meeting/file/standup",
        "Daily stand-up",
        r#"{"length": 900, "attendee": ["dana@acme.com", "kim@globex.com", "lee@acme.com"]}"#,
    )
}

#[test]
fn a_patch_release_joins_its_rules_item() {
    let written = written(
        &[release("release/web-app/1.2.1", "patch")],
        &take_with(C9, CameIn::Run("releases".into())),
    );
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    assert!(!taken.capture.unread);
    let own = taken.own_signal.as_ref().expect("its own signal");
    assert_eq!(own.signal, "release/web-app/1.2.1#1");
    assert_eq!(own.kind, Some(Nature::Ask));
    assert_eq!(
        taken.rule_move,
        Some(RuleMove {
            rule: "point-releases".into(),
            signal: signal("release/web-app/1.2.1#1"),
            outcome: RuleOutcome::Join {
                priority: Priority::Low,
                item: "point-releases-20261112T103000Z".into(),
            },
        })
    );
}

#[test]
fn a_signal_no_rule_matches_stays_unmoved() {
    let written = written(
        &[release("release/web-app/2.0.0", "major")],
        &take_with(C9, CameIn::Run("releases".into())),
    );
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    assert!(!taken.capture.unread);
    assert_eq!(
        taken.own_signal.as_ref().map(|own| own.kind),
        Some(Some(Nature::Ask))
    );
    assert_eq!(taken.rule_move, None);
    assert_eq!(taken.rule_wait, None);
}

#[test]
fn a_release_whose_soak_has_not_passed_waits() {
    let line = r#"{"capture": {"key": "release/x/1.4.1", "source": "release", "event_at": "2026-12-14T09:00:00Z", "title": "x 1.4.1", "soaks": {"production": "2026-12-15T09:00:00Z"}, "excerpt": {"text": "x 1.4.1 is out.", "kind": "ask", "asserted_by": "acme/x", "assertion": "x 1.4.1 is released", "subjects": [], "argues_with": [], "position": "release notes"}}}"#;
    let written = written(
        &[line.to_string()],
        &take_at(
            "2026-12-16T09:00:00Z",
            AFTER_PRODUCTION,
            CameIn::Run("releases".into()),
        ),
    );
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    assert!(!taken.capture.unread);
    let own = taken.own_signal.as_ref().expect("its own signal");
    assert_eq!(own.signal, "release/x/1.4.1#1");
    assert_eq!(own.kind, Some(Nature::Ask));
    assert_eq!(taken.rule_move, None);
    assert_eq!(
        taken.rule_wait,
        Some(RuleWait {
            rule: "after-production".into(),
            signal: signal("release/x/1.4.1#1"),
            until: "2026-12-17T09:00:00Z".into(),
        })
    );
}

#[test]
fn a_capture_a_rule_waits_on_as_it_lands() {
    let line = r#"{"capture": {"key": "release/x/1.4.1", "source": "release", "event_at": "2026-12-14T09:00:00Z", "title": "x 1.4.1", "soaks": {"production": "2026-12-15T09:00:00Z"}}}"#;
    let written = written(
        &[line.to_string()],
        &take_at(
            "2026-12-16T09:00:00Z",
            AFTER_PRODUCTION,
            CameIn::Run("releases".into()),
        ),
    );
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    assert!(!taken.capture.unread);
    assert_eq!(
        taken.own_signal,
        Some(OwnSignal {
            signal: "release/x/1.4.1#1".into(),
            kind: None,
            asserted_by: "release".into(),
            assertion: "x 1.4.1".into(),
            subjects: vec![],
            argues_with: vec![],
            position: "title".into(),
            excerpt: "x 1.4.1".into(),
            cut: None,
        })
    );
    assert_eq!(taken.rule_move, None);
    assert_eq!(
        taken.rule_wait,
        Some(RuleWait {
            rule: "after-production".into(),
            signal: signal("release/x/1.4.1#1"),
            until: "2026-12-17T09:00:00Z".into(),
        })
    );
}

#[test]
fn a_take_given_no_policy() {
    let written = written(&[stand_up()], &bare_take(CameIn::Run("meetings".into())));
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    assert!(taken.capture.unread);
    assert_eq!(taken.own_signal, None);
    assert_eq!(taken.rule_move, None);
}

#[test]
fn a_stand_up_dropped_as_it_lands() {
    let written = written(
        &[stand_up()],
        &take_with(C9, CameIn::Run("meetings".into())),
    );
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    assert!(!taken.capture.unread);
    assert_eq!(
        taken.own_signal,
        Some(OwnSignal {
            signal: "meeting/file/standup#1".into(),
            kind: None,
            asserted_by: "meeting".into(),
            assertion: "Daily stand-up".into(),
            subjects: vec![],
            argues_with: vec![],
            position: "title".into(),
            excerpt: "Daily stand-up".into(),
            cut: None,
        })
    );
    assert_eq!(
        taken.rule_move,
        Some(RuleMove {
            rule: "stand-ups".into(),
            signal: signal("meeting/file/standup#1"),
            outcome: RuleOutcome::Drop {
                reason: "a stand-up".into(),
            },
        })
    );
}

#[test]
fn a_capture_with_no_title_is_its_own_signal_by_its_key() {
    let settings = r#"
[[rules]]
name = "deploys"
when = { fact = "source", is = "deploy" }
drop = "a deploy"
"#;
    let line = r#"{"capture": {"key": "deploy/web/42", "source": "deploy", "event_at": "2026-11-12T10:00:00Z"}}"#;
    let written = written(&[line.to_string()], &take_with(settings, CameIn::Intake));
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    let own = taken.own_signal.as_ref().expect("its own signal");
    assert_eq!(own.excerpt, "deploy/web/42");
    assert_eq!(own.assertion, "deploy/web/42");
    assert_eq!(own.asserted_by, "deploy");
    assert_eq!(own.kind, None);
    assert!(!taken.capture.unread);
}

#[test]
fn a_rule_on_a_read_fact_charges_a_reader() {
    let settings = r#"
[[rules]]
name = "requests"
when = { fact = "says", is = "request" }
person = "a request"
priority = "normal"
"#;
    let written = written(
        &[stand_up()],
        &take_with(settings, CameIn::Run("meetings".into())),
    );
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    assert!(taken.capture.unread);
    assert_eq!(taken.own_signal, None);
    assert_eq!(taken.rule_move, None);
}

#[test]
fn two_hosts_one_policy() {
    let lines = [
        stand_up(),
        release("release/web-app/1.2.1", "patch"),
        release("release/web-app/1.2.2", "patch"),
    ];
    let how = || take_with(C9, CameIn::Run("feeds".into()));
    let one = written(&lines, &how());
    let other = written(&lines, &how());
    assert_eq!(one.len(), 3);
    assert_eq!(one, other);
    let records = |written: &[Taken]| -> Vec<String> {
        written.iter().map(|taken| taken.capture.to_rec()).collect()
    };
    assert_eq!(records(&one), records(&other));
    let moves: Vec<&str> = one
        .iter()
        .map(|taken| {
            taken
                .rule_move
                .as_ref()
                .expect("a rule's move")
                .rule
                .as_str()
        })
        .collect();
    assert_eq!(moves, ["stand-ups", "point-releases", "point-releases"]);
}

/// A policy whose first rule drops every release, and whose second
/// launches one once production has run it for two days.
const THE_REST_THEN_AFTER_PRODUCTION: &str = r#"
[[rules]]
name = "the-rest"
when = { all = [] }
drop = "every other release"

[[rules]]
name = "after-production"
when = { installation = "production", soak_time = "2d" }
kind = "update"
repository = "acme/web"
priority = "low"
"#;

/// An offer under `key` that answers the wait of `release/x/1.4.1#1` on
/// `rule`, stating `soaks`.
fn answers_a_wait(key: &str, rule: &str, soaks: &str) -> String {
    format!(
        r#"{{"capture": {{"key": "{key}", "source": "release", "event_at": "2026-12-14T09:00:00Z", "title": "x 1.4.1", "soaks": {soaks}, "wait": {{"rule": "{rule}", "signal": "release/x/1.4.1#1"}}}}}}"#
    )
}

/// What a take at 09:05 on 2026-12-17, given the policy that drops the
/// rest before it launches after production, hands the inbox for `line`.
fn the_one_write_at_the_wait(line: String) -> Taken {
    the_one_write(
        line,
        &take_at(
            "2026-12-17T09:05:00Z",
            THE_REST_THEN_AFTER_PRODUCTION,
            CameIn::Run("releases".into()),
        ),
    )
}

#[test]
fn the_soak_a_signal_waited_on_has_passed() {
    let taken = the_one_write_at_the_wait(answers_a_wait(
        "release/x/1.4.1/again",
        "after-production",
        r#"{"production": "2026-12-15T09:00:00Z"}"#,
    ));
    assert!(!taken.capture.unread);
    assert_eq!(taken.own_signal, None);
    let record = taken.capture.to_rec();
    assert!(
        record.contains("wait_rule: after-production\nwait_signal: release/x/1.4.1#1\n"),
        "{record}"
    );
    assert_eq!(
        taken.rule_move,
        Some(RuleMove {
            rule: "after-production".into(),
            signal: signal("release/x/1.4.1#1"),
            outcome: RuleOutcome::Join {
                priority: Priority::Low,
                item: "after-production-20261217T090500Z".into(),
            },
        })
    );
    assert_eq!(taken.rule_wait, None);
}

#[test]
fn a_new_soak_has_not_passed() {
    let taken = the_one_write_at_the_wait(answers_a_wait(
        "release/x/1.4.1/again",
        "after-production",
        r#"{"production": "2026-12-16T12:00:00Z"}"#,
    ));
    assert!(!taken.capture.unread);
    assert_eq!(taken.own_signal, None);
    assert_eq!(taken.rule_move, None);
    assert_eq!(
        taken.rule_wait,
        Some(RuleWait {
            rule: "after-production".into(),
            signal: signal("release/x/1.4.1#1"),
            until: "2026-12-18T12:00:00Z".into(),
        })
    );
}

#[test]
fn the_soak_a_signal_waited_on_ended() {
    let taken = the_one_write_at_the_wait(answers_a_wait(
        "release/x/1.4.1/again",
        "after-production",
        "{}",
    ));
    assert!(!taken.capture.unread);
    assert_eq!(taken.own_signal, None);
    assert_eq!(
        taken.rule_move,
        Some(RuleMove {
            rule: "after-production".into(),
            signal: signal("release/x/1.4.1#1"),
            outcome: RuleOutcome::Drop {
                reason: "the wait ended: `after-production` no longer holds on \
                         `release/x/1.4.1/again`"
                    .into(),
            },
        })
    );
    assert_eq!(taken.rule_wait, None);
}

#[test]
fn a_wait_on_a_rule_the_policy_no_longer_holds() {
    let taken = the_one_write_at_the_wait(answers_a_wait(
        "release/x/1.4.1/again",
        "gone",
        r#"{"production": "2026-12-15T09:00:00Z"}"#,
    ));
    assert!(!taken.capture.unread);
    assert_eq!(taken.own_signal, None);
    assert_eq!(taken.rule_move, None);
    assert_eq!(taken.rule_wait, None);
}

/// A policy whose one rule launches `update` for each patch and minor, in
/// each repository the release is offered to
/// (a-releases-work-runs-in-each-repository-that-takes-it).
const UPDATES: &str = r#"
[[rules]]
name = "updates"
when = { fact = "level", in = ["patch", "minor"] }
kind = "update"
priority = "low"
"#;

/// A policy whose one rule launches `update` once production has run a
/// release for two days, in each repository the release is offered to.
const AFTER_PRODUCTION_WHERE_OFFERED: &str = r#"
[[rules]]
name = "after-production"
when = { installation = "production", soak_time = "2d" }
kind = "update"
priority = "low"
"#;

/// The one write a take of `line` hands the inbox, given `how`.
fn the_one_write(line: String, how: &Take) -> Taken {
    let written = written(&[line], how);
    let [taken] = written.as_slice() else {
        panic!("one write: {written:?}");
    };
    taken.clone()
}

#[test]
fn a_release_offered_to_no_repository_as_it_lands() {
    let taken = the_one_write(
        release("release/web-app/1.2.1", "patch"),
        &take_with(UPDATES, CameIn::Run("releases".into())),
    );
    assert!(!taken.capture.unread);
    let own = taken.own_signal.as_ref().expect("its own signal");
    assert_eq!(own.signal, "release/web-app/1.2.1#1");
    assert_eq!(own.kind, Some(Nature::Ask));
    assert_eq!(taken.rule_move, None);
    assert_eq!(taken.rule_wait, None);
}

#[test]
fn a_capture_with_no_excerpt_offered_to_no_repository() {
    let line = r#"{"capture": {"key": "release/x/1.4.1", "source": "release", "event_at": "2026-11-12T09:58:00Z", "title": "x 1.4.1", "facts": {"level": "patch"}}}"#;
    let taken = the_one_write(
        line.to_string(),
        &take_with(UPDATES, CameIn::Run("releases".into())),
    );
    assert!(!taken.capture.unread);
    assert_eq!(
        taken.own_signal,
        Some(OwnSignal {
            signal: "release/x/1.4.1#1".into(),
            kind: None,
            asserted_by: "release".into(),
            assertion: "x 1.4.1".into(),
            subjects: vec![],
            argues_with: vec![],
            position: "title".into(),
            excerpt: "x 1.4.1".into(),
            cut: None,
        })
    );
    assert_eq!(taken.rule_move, None);
    assert_eq!(taken.rule_wait, None);
}

#[test]
fn a_release_offered_to_repositories_joins_its_rules_item() {
    let taken = the_one_write(
        release_stating(
            "release/web-app/1.2.1",
            r#"{"level": "patch", "offered_to": ["acme/web-app", "acme/infra"]}"#,
        ),
        &take_with(UPDATES, CameIn::Run("releases".into())),
    );
    assert!(!taken.capture.unread);
    let own = taken.own_signal.as_ref().expect("its own signal");
    assert_eq!(own.signal, "release/web-app/1.2.1#1");
    assert_eq!(
        taken.rule_move,
        Some(RuleMove {
            rule: "updates".into(),
            signal: signal("release/web-app/1.2.1#1"),
            outcome: RuleOutcome::Join {
                priority: Priority::Low,
                item: "updates-20261112T100500Z".into(),
            },
        })
    );
    assert_eq!(taken.rule_wait, None);
}

#[test]
fn a_rule_that_names_no_repository_waits() {
    let line = r#"{"capture": {"key": "release/x/1.4.1", "source": "release", "event_at": "2026-12-14T09:00:00Z", "title": "x 1.4.1", "soaks": {"production": "2026-12-15T09:00:00Z"}, "excerpt": {"text": "x 1.4.1 is out.", "kind": "ask", "asserted_by": "acme/x", "assertion": "x 1.4.1 is released", "subjects": [], "argues_with": [], "position": "release notes"}}}"#;
    let taken = the_one_write(
        line.to_string(),
        &take_at(
            "2026-12-16T09:00:00Z",
            AFTER_PRODUCTION_WHERE_OFFERED,
            CameIn::Run("releases".into()),
        ),
    );
    assert!(!taken.capture.unread);
    let own = taken.own_signal.as_ref().expect("its own signal");
    assert_eq!(own.signal, "release/x/1.4.1#1");
    assert_eq!(own.kind, Some(Nature::Ask));
    assert_eq!(taken.rule_move, None);
    assert_eq!(
        taken.rule_wait,
        Some(RuleWait {
            rule: "after-production".into(),
            signal: signal("release/x/1.4.1#1"),
            until: "2026-12-17T09:00:00Z".into(),
        })
    );
}

#[test]
fn a_wait_answered_for_a_release_offered_to_no_repository() {
    let taken = the_one_write(
        answers_a_wait(
            "release/x/1.4.1/again",
            "after-production",
            r#"{"production": "2026-12-15T09:00:00Z"}"#,
        ),
        &take_at(
            "2026-12-17T09:05:00Z",
            AFTER_PRODUCTION_WHERE_OFFERED,
            CameIn::Run("releases".into()),
        ),
    );
    assert!(!taken.capture.unread);
    assert_eq!(taken.own_signal, None);
    assert_eq!(taken.rule_move, None);
    assert_eq!(taken.rule_wait, None);
}
