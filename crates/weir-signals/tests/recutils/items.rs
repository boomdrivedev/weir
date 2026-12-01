//! Items, held to the scenarios of inbox-items: made by a join or from a
//! conclusion, named once, their signals and weight read from the standing
//! moves (an-items-signals-and-weight-are-read-from-standing-moves).

use weir_capture::rec;
use weir_signals::{InboxAt, Item, MadeBy, Weight};

use super::common::{after, empty, paths, recfix, recsel_value};

const AT: &str = "2026-10-25T09:00:00Z";

/// The `item.rec` of a join's item `name`, with `extra` fields after
/// `named_at`.
fn joins_item(name: &str, extra: &str) -> String {
    format!(
        "format: weir-item/1\nitem: {name}\nmade_by: join\nnamed_by: rule:point-releases\nnamed_at: {AT}\n{extra}"
    )
}

fn refused_item(text: &str) -> weir_signals::InboxError {
    recfix(text);
    InboxAt::read([("inbox/items/point-releases-20261112T103000Z/item.rec", text)]).unwrap_err()
}

#[test]
fn an_item_from_a_conclusion() {
    let inbox = empty();
    let write = inbox
        .propose_item("pin-mise", "inquiry/toolchain#3", "operator", AT)
        .unwrap();
    assert_eq!(paths(&write), ["inbox/items/pin-mise/item.rec"]);
    let text = &write.files["inbox/items/pin-mise/item.rec"];
    assert_eq!(
        text,
        "format: weir-item/1\n\
         item: pin-mise\n\
         made_by: conclusion\n\
         conclusion: inquiry/toolchain#3\n\
         named_by: operator\n\
         named_at: 2026-10-25T09:00:00Z\n"
    );
    recfix(text);
    assert_eq!(recsel_value(text, "conclusion"), "inquiry/toolchain#3");
    let inbox = after(&inbox, &write);
    let item = inbox.item("pin-mise").unwrap();
    assert_eq!(
        item.item,
        Item {
            item: "pin-mise".into(),
            made_by: MadeBy::Conclusion("inquiry/toolchain#3".into()),
            named_by: "operator".into(),
            named_at: AT.into(),
            rule: None,
            priority: None,
            closed_at: None,
        }
    );
    assert!(!item.is_sent());
    assert!(inbox.item_signals("pin-mise").is_empty());
    assert_eq!(
        inbox.weight("pin-mise"),
        Some(Weight {
            signals: 0,
            sources: Vec::new(),
            earliest: None,
            latest: None,
        })
    );
    assert_eq!(inbox.weight("no-such-item"), None);
}

#[test]
fn a_rules_item_with_a_rule_and_no_priority() {
    let name = "point-releases-20261112T103000Z";
    let error = refused_item(&joins_item(name, "rule: point-releases\n"));
    assert_eq!(error.path, format!("inbox/items/{name}/item.rec"));
    assert_eq!(error.field.as_deref(), Some("priority"));
    // Nor a priority with no rule, a rule not spelled as a rule's name, or
    // a priority not of the five.
    for (extra, field) in [
        ("priority: low\n", "priority"),
        ("rule: point_releases\npriority: low\n", "rule"),
        ("rule: point-releases\npriority: lowest\n", "priority"),
    ] {
        let error = refused_item(&joins_item(name, extra));
        assert_eq!(error.field.as_deref(), Some(field), "{extra}");
    }
    // Nor a rule on an item a conclusion made.
    let concluded = format!(
        "format: weir-item/1\nitem: {name}\nmade_by: conclusion\nconclusion: inquiry/x#1\nnamed_by: operator\nnamed_at: {AT}\nrule: point-releases\npriority: low\n"
    );
    assert_eq!(refused_item(&concluded).field.as_deref(), Some("rule"));
    // A rule's item reads back as written, and is its rule's current item
    // until it says its window closed.
    let text = joins_item(name, "rule: point-releases\npriority: low\n");
    recfix(&text);
    let inbox = InboxAt::read([(format!("inbox/items/{name}/item.rec"), text.clone())]).unwrap();
    let item = &inbox.item(name).unwrap().item;
    assert_eq!(item.rule.as_deref(), Some("point-releases"));
    assert_eq!(item.priority, Some(weir_policy::Priority::Low));
    assert_eq!(rec::write(&[item.to_record()]), text);
    assert_eq!(
        inbox
            .rule_item("point-releases")
            .map(|at| at.item.item.as_str()),
        Some(name)
    );
    assert!(inbox.rule_item("a-clients-ask").is_none());
    let closed = joins_item(
        name,
        "rule: point-releases\npriority: low\nclosed_at: 2026-11-12T10:30:00Z\n",
    );
    recfix(&closed);
    let inbox = InboxAt::read([(format!("inbox/items/{name}/item.rec"), closed)]).unwrap();
    assert!(inbox.rule_item("point-releases").is_none());
}
