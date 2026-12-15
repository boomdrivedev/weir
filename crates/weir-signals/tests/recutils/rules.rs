//! A rule's move, and the item it makes, written in its capture's write
//! (a-capture-its-own-signal-and-a-rules-move-land-in-one-write,
//! a-signal-has-at-most-one-standing-move,
//! a-batch-is-written-whole-and-an-unmoved-signal-is-never-deleted,
//! an-items-signals-and-weight-are-read-from-standing-moves,
//! a-write-lands-only-on-the-tip-it-was-checked-on,
//! take-reads-the-policy-in-the-captures-write).

use weir_capture::rec;
use weir_capture::{Capture, Nature, OwnSignal, RuleMove, RuleOutcome, Taken};
use weir_policy::Priority;
use weir_signals::{InboxAt, Item, MadeBy, Word};

use super::common::{after, capture, empty, recfix, signal};

const TAKEN_AT: &str = "2026-11-12T10:05:00Z";
const FIRST: &str = "point-releases-20261112T103000Z";

/// The capture `key`, taken at 10:05 and not unread.
fn taken_capture(key: &str) -> Capture {
    Capture {
        unread: false,
        taken_at: TAKEN_AT.into(),
        ..capture(key)
    }
}

/// A release under `key` with its own excerpt's signal, of nature `ask`,
/// and `rule_move`.
fn release(key: &str, rule_move: Option<RuleMove>) -> Taken {
    Taken {
        capture: taken_capture(key),
        own_signal: Some(OwnSignal {
            signal: format!("{key}#1"),
            kind: Some(Nature::Ask),
            asserted_by: "acme/web-app".into(),
            assertion: format!("{key} is released"),
            subjects: vec![],
            argues_with: vec![],
            position: "release notes".into(),
            excerpt: format!("{key} is out."),
            cut: None,
        }),
        rule_move,
        rule_wait: None,
    }
}

/// `point-releases`' join of `key`'s own signal into `item`.
fn join(key: &str, item: &str) -> Option<RuleMove> {
    Some(RuleMove {
        rule: "point-releases".into(),
        signal: signal(&format!("{key}#1")),
        outcome: RuleOutcome::Join {
            priority: Priority::Low,
            item: item.into(),
        },
    })
}

/// The inbox after `taken` is taken on `inbox`.
fn took(inbox: &InboxAt, taken: &Taken) -> InboxAt {
    after(
        inbox,
        &inbox
            .take(taken)
            .unwrap_or_else(|refused| panic!("{refused}")),
    )
}

#[test]
fn a_rules_item_record() {
    let inbox = empty();
    let write = inbox
        .take(&release(
            "release/web-app/1.2.1",
            join("release/web-app/1.2.1", FIRST),
        ))
        .unwrap();
    let text = &write.files[&format!("inbox/items/{FIRST}/item.rec")];
    assert_eq!(
        text,
        &format!(
            "format: weir-item/1\n\
             item: {FIRST}\n\
             made_by: join\n\
             named_by: rule:point-releases\n\
             named_at: {TAKEN_AT}\n\
             rule: point-releases\n\
             priority: low\n"
        )
    );
    recfix(text);
    let inbox = after(&inbox, &write);
    let item = &inbox.item(FIRST).unwrap().item;
    assert_eq!(
        item,
        &Item {
            item: FIRST.into(),
            made_by: MadeBy::Join,
            named_by: "rule:point-releases".into(),
            named_at: TAKEN_AT.into(),
            rule: Some("point-releases".into()),
            priority: Some(Priority::Low),
            closed_at: None,
        }
    );
    assert_eq!(&rec::write(&[item.to_record()]), text);
}

#[test]
fn a_rules_move_names_its_rule() {
    let inbox = took(
        &empty(),
        &release("release/x/1.2.1", join("release/x/1.2.1", FIRST)),
    );
    let (number, standing) = inbox
        .standing(&signal("release/x/1.2.1#1"))
        .expect("a standing move");
    assert_eq!(number, 1);
    assert_eq!(standing.word, Word::Join);
    assert_eq!(standing.target, FIRST);
    assert_eq!(standing.by, "rule:point-releases");
    assert_eq!(standing.at, TAKEN_AT);
    assert_eq!(standing.batch, None);
    let moves = &inbox.files()["inbox/moves/moves.rec"];
    assert!(moves.contains("by: rule:point-releases\n"), "{moves}");
    assert!(!moves.contains("batch:"), "{moves}");
    recfix(moves);
}
