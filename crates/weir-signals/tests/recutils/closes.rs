//! A rule's item closed at its window, with its brief of its signals'
//! excerpts as they stand
//! (an-items-signals-and-weight-are-read-from-standing-moves,
//! closing-a-rules-item-writes-its-item-record-again-with-its-close).

use weir_capture::{Capture, Nature, OwnSignal, RuleMove, RuleOutcome, SignalId, Taken};
use weir_policy::Priority;
use weir_signals::InboxAt;

use super::common::{after, capture, empty, paths, recfix};

const FIRST: &str = "point-releases-20261112T103000Z";
const CLOSED_AT: &str = "2026-11-12T10:30:04Z";

/// A release under `key`, released at `event_at`, its own excerpt
/// `excerpt`, joined by `point-releases` into `item` where it has no
/// current item.
fn release(key: &str, event_at: &str, excerpt: &str, item: &str) -> Taken {
    Taken {
        capture: Capture {
            unread: false,
            event_at: event_at.into(),
            taken_at: "2026-11-12T10:05:00Z".into(),
            ..capture(key)
        },
        own_signal: Some(OwnSignal {
            signal: format!("{key}#1"),
            kind: Some(Nature::Ask),
            asserted_by: "acme/web-app".into(),
            assertion: format!("{key} is released"),
            subjects: vec![],
            argues_with: vec![],
            position: "release notes".into(),
            excerpt: excerpt.into(),
            cut: None,
        }),
        rule_move: Some(RuleMove {
            rule: "point-releases".into(),
            signal: SignalId::parse(&format!("{key}#1")).unwrap(),
            outcome: RuleOutcome::Join {
                priority: Priority::Low,
                item: item.into(),
            },
        }),
        rule_wait: None,
    }
}

fn took(inbox: &InboxAt, taken: &Taken) -> InboxAt {
    after(
        inbox,
        &inbox
            .take(taken)
            .unwrap_or_else(|refused| panic!("{refused}")),
    )
}

/// Two patch releases in the rule's item, the later-released taken first.
fn two_releases() -> InboxAt {
    let inbox = took(
        &empty(),
        &release(
            "release/mise/2026.11.2",
            "2026-11-12T09:00:00Z",
            "mise 2026.11.2\n\n- fixes the shim\n",
            FIRST,
        ),
    );
    took(
        &inbox,
        &release(
            "release/mise/2026.11.1",
            "2026-11-11T09:00:00Z",
            "mise 2026.11.1",
            FIRST,
        ),
    )
}

#[test]
fn a_rules_item_closes_with_its_brief() {
    let inbox = two_releases();
    let write = inbox.close_rule_item(FIRST, CLOSED_AT).unwrap();
    assert_eq!(
        paths(&write),
        [
            format!("inbox/items/{FIRST}/brief.md"),
            format!("inbox/items/{FIRST}/item.rec"),
        ]
    );
    let record = &write.files[&format!("inbox/items/{FIRST}/item.rec")];
    recfix(record);
    assert!(record.ends_with(&format!("closed_at: {CLOSED_AT}\n")));
    assert_eq!(
        write.files[&format!("inbox/items/{FIRST}/brief.md")],
        "<!-- format: weir-brief/1 -->\nmise 2026.11.1\n\nmise 2026.11.2\n\n- fixes the shim\n"
    );
    let closed = after(&inbox, &write);
    let item = closed.item(FIRST).unwrap();
    assert_eq!(item.item.closed_at.as_deref(), Some(CLOSED_AT));
    assert_eq!(
        item.brief.as_deref(),
        Some("mise 2026.11.1\n\nmise 2026.11.2\n\n- fixes the shim\n")
    );
    assert!(closed.rule_item("point-releases").is_none());
    assert_eq!(closed.item_signals(FIRST).len(), 2);
}
