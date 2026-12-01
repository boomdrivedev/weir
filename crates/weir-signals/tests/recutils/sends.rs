//! Briefs and sends, held to the scenarios of inbox-items: a brief is the
//! text handed, rewritten in place; a send keeps the brief as handed; what
//! became of a send is added beside it
//! (an-items-signals-and-weight-are-read-from-standing-moves,
//! a-capture-a-signal-and-a-move-never-change).

use weir_signals::{InboxAt, Outcome, SendRecord};

use super::common::{a_move, after, empty, moved, paths, recfix, recsel_value, with_signals};

const AT: &str = "2026-10-25T09:00:00Z";
const SENT_AT: &str = "2026-10-25T14:00:00+02:00";
const TARGET: &str = "boomdrivedev/weir fix";

const BRIEF: &str =
    "# The shim times out\n\nPin mise to 2026.9.18 until upstream\nreleases the fix.\n";

/// An inbox holding the proposed items `shim-timeout` and `pin-mise`.
fn two_items() -> InboxAt {
    let inbox = with_signals(&empty(), "release/x", 1);
    let inbox = moved(
        &inbox,
        &a_move("release/x#1", "join", "shim-timeout", "curation", AT),
    );
    after(
        &inbox,
        &inbox
            .propose_item("pin-mise", "inquiry/toolchain#3", "operator", AT)
            .unwrap(),
    )
}

/// `inbox` with `text` written as `item`'s brief.
fn briefed(inbox: &InboxAt, item: &str, text: &str) -> InboxAt {
    after(inbox, &inbox.write_brief(item, text).unwrap())
}

/// `two_items()` with `shim-timeout` briefed and sent.
fn sent() -> InboxAt {
    let inbox = briefed(&two_items(), "shim-timeout", BRIEF);
    after(
        &inbox,
        &inbox.send(&["shim-timeout"], TARGET, SENT_AT).unwrap(),
    )
}

#[test]
fn the_first_send() {
    let inbox = briefed(&two_items(), "shim-timeout", BRIEF);
    assert!(!inbox.item("shim-timeout").unwrap().is_sent());
    let write = inbox.send(&["shim-timeout"], TARGET, SENT_AT).unwrap();
    assert_eq!(paths(&write), ["inbox/items/shim-timeout/sends.rec"]);
    let sends = &write.files["inbox/items/shim-timeout/sends.rec"];
    assert!(
        sends.starts_with(
            "format: weir-send/1\n\
             item: shim-timeout\n\
             target: boomdrivedev/weir fix\n\
             brief: # The shim times out\n"
        ),
        "{sends}"
    );
    recfix(sends);
    assert_eq!(recsel_value(sends, "brief"), BRIEF);
    assert_eq!(recsel_value(sends, "outcome"), "open");
    let inbox = after(&inbox, &write);
    let item = inbox.item("shim-timeout").unwrap();
    assert!(item.is_sent());
    assert_eq!(
        item.sends,
        [SendRecord {
            item: "shim-timeout".into(),
            target: TARGET.into(),
            brief: Some(BRIEF.into()),
            sent_at: SENT_AT.into(),
            outcome: Outcome::Open,
        }]
    );
}

#[test]
fn a_send_that_landed() {
    let inbox = sent();
    let before = inbox.files()["inbox/items/shim-timeout/sends.rec"].clone();
    let landing = Outcome::Landing("boomdrivedev/weir 1a2b3c4".into());
    let write = inbox
        .settle_send("shim-timeout", TARGET, SENT_AT, &landing)
        .unwrap();
    let sends = &write.files["inbox/items/shim-timeout/sends.rec"];
    assert!(sends.starts_with(&before), "{sends}");
    assert_eq!(
        &sends[before.len()..],
        "\nformat: weir-send/1\n\
         item: shim-timeout\n\
         target: boomdrivedev/weir fix\n\
         sent_at: 2026-10-25T14:00:00+02:00\n\
         outcome: landing boomdrivedev/weir 1a2b3c4\n"
    );
    recfix(sends);
    let inbox = after(&inbox, &write);
    let item = inbox.item("shim-timeout").unwrap();
    assert_eq!(item.sends.len(), 2);
    assert_eq!(item.sends[0].outcome, Outcome::Open);
    assert_eq!(item.sends[0].brief.as_deref(), Some(BRIEF));
    assert_eq!(item.sends[1].outcome, landing);
    assert_eq!(item.sends[1].brief, None);
}
