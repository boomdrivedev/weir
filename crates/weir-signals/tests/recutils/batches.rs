//! Batches, held to the scenarios of inbox-signals: proposed whole, their
//! moves not standing until the batch stands whole, or refused whole
//! (a-batch-is-written-whole-and-an-unmoved-signal-is-never-deleted).

use weir_signals::{Decision, InboxAt, NewMove, Word};

use super::common::{a_move, after, empty, paths, recsel_value, signal, with_signals};

const PROPOSED_AT: &str = "2026-10-25T09:00:00Z";
const DECIDED_AT: &str = "2026-10-25T12:30:00+02:00";

/// An inbox holding `release/x` read into four signals.
fn four() -> InboxAt {
    with_signals(&empty(), "release/x", 4)
}

/// Four moves, one for each of `release/x`'s signals.
fn four_moves() -> Vec<NewMove> {
    vec![
        a_move("release/x#1", "drop", "noise", "curation", PROPOSED_AT),
        a_move(
            "release/x#2",
            "join",
            "shim-timeout",
            "curation",
            PROPOSED_AT,
        ),
        a_move(
            "release/x#3",
            "join",
            "shim-timeout",
            "curation",
            PROPOSED_AT,
        ),
        a_move(
            "release/x#4",
            "route",
            "an ask upstream",
            "curation",
            PROPOSED_AT,
        ),
    ]
}

/// `four()` with batch `2026-10-25-a` of `four_moves()` proposed.
fn proposed() -> InboxAt {
    let inbox = four();
    let write = inbox
        .propose_batch("2026-10-25-a", "curation", PROPOSED_AT, &four_moves())
        .unwrap();
    after(&inbox, &write)
}

#[test]
fn a_batch_stands() {
    let inbox = proposed();
    let write = inbox
        .decide_batch("2026-10-25-a", true, "operator", DECIDED_AT)
        .unwrap();
    assert_eq!(
        paths(&write),
        [
            "inbox/items/shim-timeout/item.rec",
            "inbox/moves/batches/2026-10-25-a.rec",
            "inbox/moves/moves.rec",
        ]
    );
    let file = &write.files["inbox/moves/batches/2026-10-25-a.rec"];
    let before = &inbox.files()["inbox/moves/batches/2026-10-25-a.rec"];
    assert!(file.starts_with(before.as_str()));
    assert_eq!(
        &file[before.len()..],
        "\nformat: weir-batch/1\n\
         batch: 2026-10-25-a\n\
         stands: yes\n\
         decided_by: operator\n\
         decided_at: 2026-10-25T12:30:00+02:00\n"
    );
    let inbox = after(&inbox, &write);
    assert_eq!(inbox.moves().len(), 4);
    for (n, word) in (1..).zip([Word::Drop, Word::Join, Word::Join, Word::Route]) {
        let (_, standing) = inbox.standing(&signal(&format!("release/x#{n}"))).unwrap();
        assert_eq!(standing.word, word);
        assert_eq!(standing.batch.as_deref(), Some("2026-10-25-a"));
    }
    let batch = inbox.batch("2026-10-25-a").unwrap();
    assert_eq!(batch.stands(), Some(true));
    assert_eq!(
        batch.decision,
        Some(Decision {
            batch: "2026-10-25-a".into(),
            stands: true,
            decided_by: "operator".into(),
            decided_at: DECIDED_AT.into(),
        })
    );
    // The batch's two joins make one item, named by the first join's maker.
    let item = inbox.item("shim-timeout").unwrap();
    assert_eq!(item.item.named_by, "curation");
    assert_eq!(
        recsel_value(&write.files["inbox/items/shim-timeout/item.rec"], "made_by"),
        "join"
    );
}
